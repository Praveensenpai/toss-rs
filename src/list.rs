mod batch;
mod view;

use crate::trash::{self, TrashEntry};
use crate::ui::FeedbackKind;
use anyhow::Result;
use batch::{apply_batch_delete, apply_batch_restore};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, widgets::TableState, Terminal};
use std::collections::HashSet;
use std::io;
use std::time::{Duration, Instant};
use view::{draw_list_ui, ListViewData};

pub(super) struct AppState {
    pub(super) entries: Vec<TrashEntry>,
    table: TableState,
    filter: String,
    searching: bool,
    selected: HashSet<usize>,
    feedback: Option<(String, FeedbackKind, Instant)>,
    visual_anchor: Option<(usize, HashSet<usize>)>,
    pub(super) restored_count: usize,
    pub(super) skipped_count: usize,
    pub(super) deleted_count: usize,
}

impl AppState {
    fn new(entries: Vec<TrashEntry>) -> Self {
        let mut table = TableState::default();
        if !entries.is_empty() {
            table.select(Some(0));
        }
        Self {
            entries,
            table,
            filter: String::new(),
            searching: false,
            selected: HashSet::new(),
            feedback: None,
            visual_anchor: None,
            restored_count: 0,
            skipped_count: 0,
            deleted_count: 0,
        }
    }

    pub(super) fn set_feedback(&mut self, msg: String, kind: FeedbackKind) {
        self.feedback = Some((msg, kind, Instant::now()));
    }

    fn filtered_indices(&self) -> Vec<usize> {
        let needle = self.filter.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(idx, e)| {
                let hay = e.original_path.to_string_lossy().to_lowercase();
                (needle.is_empty() || hay.contains(&needle)).then_some(idx)
            })
            .collect()
    }

    pub(super) fn target_indices(&self, filtered: &[usize]) -> Vec<usize> {
        if !self.selected.is_empty() {
            return self.selected.iter().copied().collect();
        }
        self.table
            .selected()
            .and_then(|i| filtered.get(i).copied())
            .into_iter()
            .collect()
    }

    pub(super) fn reload_entries(&mut self) -> Result<bool> {
        self.entries = trash::list_entries()?;
        self.selected.clear();
        self.visual_anchor = None;
        if self.entries.is_empty() {
            return Ok(true);
        }
        if let Some(i) = self.table.selected() {
            self.table.select(Some(i.min(self.entries.len() - 1)));
        }
        Ok(false)
    }

    fn handle_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.filter.clear();
                self.searching = false;
            }
            KeyCode::Enter => self.searching = false,
            KeyCode::Backspace => {
                self.filter.pop();
            }
            KeyCode::Char(c) => self.filter.push(c),
            _ => {}
        }
    }

    fn toggle_visual(&mut self, filtered: &[usize]) {
        if self.visual_anchor.is_some() {
            self.visual_anchor = None;
            let count = self.selected.len();
            self.set_feedback(format!("Selected {count} item(s)"), FeedbackKind::Info);
            return;
        }
        let Some(i) = self.table.selected().filter(|&i| i < filtered.len()) else {
            return;
        };
        self.visual_anchor = Some((i, self.selected.clone()));
        self.selected.insert(filtered[i]);
        self.set_feedback(
            "VISUAL MODE: Move with j/k to select range, v/Esc to exit".to_string(),
            FeedbackKind::Info,
        );
    }

    fn toggle_current(&mut self, filtered: &[usize]) {
        let Some(i) = self.table.selected().filter(|&i| i < filtered.len()) else {
            return;
        };
        let real_idx = filtered[i];
        if !self.selected.remove(&real_idx) {
            self.selected.insert(real_idx);
        }
    }

    fn toggle_all(&mut self, filtered: &[usize]) {
        if self.selected.len() == filtered.len() {
            self.selected.clear();
            self.set_feedback("Deselected all items".to_string(), FeedbackKind::Info);
        } else {
            self.selected = filtered.iter().copied().collect();
            let count = self.selected.len();
            self.set_feedback(format!("Selected all {count} item(s)"), FeedbackKind::Info);
        }
    }

    fn move_selection(&mut self, filtered: &[usize], down: bool) {
        let len = filtered.len();
        let next = match self.table.selected() {
            None => 0,
            Some(_) if len == 0 => 0,
            Some(i) if down => (i + 1) % len,
            Some(0) => len - 1,
            Some(i) => i - 1,
        };
        self.table.select(Some(next));
        let Some((anchor, ref base)) = self.visual_anchor else {
            return;
        };
        let mut updated = base.clone();
        for &idx in filtered
            .iter()
            .take(anchor.max(next) + 1)
            .skip(anchor.min(next))
        {
            updated.insert(idx);
        }
        self.selected = updated;
    }

    fn handle_key(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        key: KeyEvent,
        filtered: &[usize],
    ) -> Result<bool> {
        if self.searching {
            self.handle_search_key(key);
            return Ok(false);
        }
        match key.code {
            KeyCode::Esc if self.visual_anchor.is_some() => {
                self.visual_anchor = None;
                let count = self.selected.len();
                self.set_feedback(
                    format!("Exited visual mode ({count} selected)"),
                    FeedbackKind::Info,
                );
            }
            KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(true),
            KeyCode::Char('/') => {
                self.searching = true;
                self.visual_anchor = None;
                self.feedback = None;
            }
            KeyCode::Char('v') => self.toggle_visual(filtered),
            KeyCode::Char(' ') | KeyCode::Enter => self.toggle_current(filtered),
            KeyCode::Char('a') => self.toggle_all(filtered),
            KeyCode::Char('r') => return apply_batch_restore(self, terminal, filtered),
            KeyCode::Char('d') | KeyCode::Delete => return apply_batch_delete(self, filtered),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(filtered, true),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(filtered, false),
            _ => {}
        }
        Ok(false)
    }
}

pub fn run() -> Result<()> {
    let entries = trash::list_entries()?;
    if entries.is_empty() {
        println!("Trash is empty");
        return Ok(());
    }
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    let mut app = AppState::new(entries);
    let res = run_app(&mut terminal, &mut app);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    if app.restored_count > 0 {
        println!("✔ Restored {} item(s)", app.restored_count);
    }
    if app.skipped_count > 0 {
        println!("Skipped {} conflicting item(s)", app.skipped_count);
    }
    if app.deleted_count > 0 {
        println!("Permanently deleted {} item(s)", app.deleted_count);
    }
    res
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut AppState,
) -> Result<()> {
    loop {
        if app
            .feedback
            .as_ref()
            .is_some_and(|(_, _, t)| t.elapsed() >= Duration::from_secs(3))
        {
            app.feedback = None;
        }
        let filtered = app.filtered_indices();
        terminal.draw(|f| {
            let data = ListViewData {
                entries: &app.entries,
                filtered: &filtered,
                selected: &app.selected,
                visual_anchor: app.visual_anchor.as_ref().map(|(a, _)| *a),
                searching: app.searching,
                filter: &app.filter,
                feedback: app.feedback.as_ref(),
            };
            draw_list_ui(f, &data, &mut app.table);
        })?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if app.handle_key(terminal, key, &filtered)? {
            return Ok(());
        }
    }
}
