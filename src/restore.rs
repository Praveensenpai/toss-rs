pub mod conflict;

pub use conflict::{
    has_conflict, prompt_conflict_in_tui, restore_with_action, ConflictAction, RestoreOutcome,
};

use crate::trash::{self, TrashEntry};
use crate::ui;
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use humansize::{format_size, BINARY};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, Row, Table, TableState},
    Terminal,
};
use std::collections::HashSet;
use std::io;

pub fn run(overwrite: bool) -> Result<()> {
    let entries = trash::list_entries()?;

    if entries.is_empty() {
        println!("Trash is empty");
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let selected_indices = run_restore_tui(&mut terminal, &entries)?;
    let mut ordered: Vec<usize> = selected_indices.into_iter().collect();
    ordered.sort_unstable();
    let decisions = collect_decisions(&mut terminal, &entries, &ordered, overwrite)?;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if ordered.is_empty() {
        println!("No files selected for restoration.");
        return Ok(());
    }

    for (idx, action) in decisions {
        let entry = &entries[idx];
        match restore_with_action(entry, action)? {
            RestoreOutcome::Restored(p) => println!("Restored: {}", p.display()),
            RestoreOutcome::KeptBoth(p) => println!("Kept both (restored as): {}", p.display()),
            RestoreOutcome::Skipped(p) => println!("Skipped (already exists): {}", p.display()),
        }
    }

    Ok(())
}

fn collect_decisions(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    entries: &[TrashEntry],
    ordered: &[usize],
    overwrite: bool,
) -> Result<Vec<(usize, ConflictAction)>> {
    let mut decisions = Vec::with_capacity(ordered.len());
    for &idx in ordered {
        let target = &entries[idx].original_path;
        let action = if overwrite {
            ConflictAction::Replace
        } else if has_conflict(target) {
            prompt_conflict_in_tui(terminal, target)?
        } else {
            ConflictAction::Skip
        };
        decisions.push((idx, action));
    }
    Ok(decisions)
}

fn build_restore_row(idx: usize, e: &TrashEntry, selected: &HashSet<usize>) -> Row<'static> {
    let mark = if selected.contains(&idx) {
        "[✓]"
    } else {
        "[ ]"
    };
    Row::new(vec![
        mark.to_string(),
        e.deleted_at.format("%Y-%m-%d %H:%M:%S").to_string(),
        format_size(e.size, BINARY),
        e.original_path.to_string_lossy().to_string(),
    ])
}

fn draw_restore_ui(
    f: &mut ratatui::Frame,
    entries: &[TrashEntry],
    selected: &HashSet<usize>,
    state: &mut TableState,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(f.area());
    let header_text = format!(
        " RESTORE — Select items to restore ({}/{} selected)",
        selected.len(),
        entries.len()
    );
    f.render_widget(
        Paragraph::new(header_text)
            .style(ui::style_header())
            .block(Block::default().borders(Borders::ALL)),
        chunks[0],
    );
    let rows: Vec<Row> = entries
        .iter()
        .enumerate()
        .map(|(idx, e)| build_restore_row(idx, e, selected))
        .collect();
    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Min(30),
        ],
    )
    .header(
        Row::new(vec!["Sel", "Date Trashed", "Size", "Original Path"]).style(ui::style_header()),
    )
    .block(Block::default().borders(Borders::ALL))
    .row_highlight_style(ui::style_selected());
    f.render_stateful_widget(table, chunks[1], state);
    let footer =
        Paragraph::new(" [Space] Toggle | [a] Select All | [Enter] Restore Selected | [q] Cancel ")
            .style(ui::style_dimmed())
            .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, chunks[2]);
}

fn step_selection(state: &mut TableState, len: usize, down: bool) {
    let next = match state.selected() {
        None => 0,
        Some(_) if len == 0 => 0,
        Some(i) if down => (i + 1) % len,
        Some(0) => len - 1,
        Some(i) => i - 1,
    };
    state.select(Some(next));
}

fn toggle_selected_row(selected: &mut HashSet<usize>, idx: Option<usize>) {
    let Some(i) = idx else { return };
    if !selected.remove(&i) {
        selected.insert(i);
    }
}

fn run_restore_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    entries: &[TrashEntry],
) -> Result<HashSet<usize>> {
    let mut state = TableState::default();
    if !entries.is_empty() {
        state.select(Some(0));
    }
    let mut selected: HashSet<usize> = HashSet::new();
    loop {
        terminal.draw(|f| draw_restore_ui(f, entries, &selected, &mut state))?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(HashSet::new()),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(HashSet::new());
            }
            KeyCode::Enter => return Ok(selected),
            KeyCode::Char(' ') => toggle_selected_row(&mut selected, state.selected()),
            KeyCode::Char('a') => {
                selected = if selected.len() == entries.len() {
                    HashSet::new()
                } else {
                    (0..entries.len()).collect()
                };
            }
            KeyCode::Down | KeyCode::Char('j') => step_selection(&mut state, entries.len(), true),
            KeyCode::Up | KeyCode::Char('k') => step_selection(&mut state, entries.len(), false),
            _ => {}
        }
    }
}
