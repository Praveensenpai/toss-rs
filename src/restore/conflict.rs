use crate::trash::TrashEntry;
use crate::ui;
use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame, Terminal,
};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ConflictAction {
    #[default]
    Skip,
    KeepBoth,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreOutcome {
    Restored(PathBuf),
    KeptBoth(PathBuf),
    Skipped(PathBuf),
}

/// Detects any existing entry at `target`, including dangling symlinks.
pub fn has_conflict(target: &Path) -> bool {
    fs::symlink_metadata(target).is_ok()
}

/// Computes a non-colliding sibling path like `notes (1).txt` or `.env (1)`.
pub fn unique_restore_path(target: &Path) -> PathBuf {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "restored".to_string());

    let (stem, ext) = split_stem_ext(&file_name);
    let mut counter = 1usize;
    loop {
        let candidate_name = if ext.is_empty() {
            format!("{stem} ({counter})")
        } else {
            format!("{stem} ({counter}).{ext}")
        };
        let candidate = parent.join(candidate_name);
        if !has_conflict(&candidate) {
            return candidate;
        }
        counter += 1;
    }
}

fn split_stem_ext(file_name: &str) -> (&str, &str) {
    if let Some(dot) = file_name.rfind('.') {
        if dot > 0 {
            return (&file_name[..dot], &file_name[dot + 1..]);
        }
    }
    (file_name, "")
}

/// Restores `entry` using the chosen conflict policy.
pub fn restore_with_action(entry: &TrashEntry, action: ConflictAction) -> Result<RestoreOutcome> {
    let target = &entry.original_path;
    let conflict = has_conflict(target);
    let destination = match (conflict, action) {
        (true, ConflictAction::Skip) => return Ok(RestoreOutcome::Skipped(target.clone())),
        (true, ConflictAction::KeepBoth) => unique_restore_path(target),
        _ => target.clone(),
    };
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&entry.trash_path, &destination)
        .with_context(|| format!("Failed to restore to {}", destination.display()))?;
    let _ = fs::remove_file(&entry.info_path);
    if conflict && action == ConflictAction::KeepBoth {
        Ok(RestoreOutcome::KeptBoth(destination))
    } else {
        Ok(RestoreOutcome::Restored(destination))
    }
}

/// Maps a key event inside the conflict modal to a decision (defaulting to Skip).
pub fn conflict_key_action(key: KeyEvent) -> Option<ConflictAction> {
    match key.code {
        KeyCode::Char('s') | KeyCode::Enter | KeyCode::Esc | KeyCode::Char('q') => {
            Some(ConflictAction::Skip)
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(ConflictAction::Skip)
        }
        KeyCode::Char('k') => Some(ConflictAction::KeepBoth),
        KeyCode::Char('r') => Some(ConflictAction::Replace),
        _ => None,
    }
}

/// Displays a conflict resolution modal over the current TUI and waits for a choice.
pub fn prompt_conflict_in_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    target: &Path,
) -> Result<ConflictAction> {
    let alt = unique_restore_path(target);
    loop {
        terminal.draw(|f| draw_conflict_modal(f, target, &alt))?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if let Some(action) = conflict_key_action(key) {
            return Ok(action);
        }
    }
}

fn centered_rect(area: Rect, width_pct: u16, height: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(height.min(area.height)),
            Constraint::Min(0),
        ])
        .split(area);
    let side = (100 - width_pct.min(100)) / 2;
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(side),
            Constraint::Percentage(width_pct.min(100)),
            Constraint::Percentage(side),
        ])
        .split(vertical[1])[1]
}

fn draw_conflict_modal(f: &mut Frame, target: &Path, alt: &Path) {
    let popup = centered_rect(f.area(), 76, 9);
    f.render_widget(Clear, popup);
    let alt_name = alt
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| alt.to_string_lossy().into_owned());
    let lines = vec![
        Line::from(Span::styled(
            "Destination already exists:",
            ui::style_warn(),
        )),
        Line::from(format!("  {}", target.display())),
        Line::from(""),
        Line::from(format!("Keep Both saves as: {alt_name}")),
        Line::from(""),
        Line::from(vec![
            Span::styled("[s/Enter/Esc] Skip (default)", ui::style_header()),
            Span::raw("   "),
            Span::styled("[k] Keep Both", ui::style_success()),
            Span::raw("   "),
            Span::styled("[r] Replace", ui::style_alert()),
        ]),
    ];
    let modal = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .title(" Restore Conflict ")
            .borders(Borders::ALL)
            .border_style(ui::style_warn()),
    );
    f.render_widget(modal, popup);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Local;

    fn mk_temp_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "toss_conflict_{label}_{}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn mk_entry(root: &Path, target: PathBuf, content: &[u8]) -> TrashEntry {
        let trash_dir = root.join("trash");
        let info_dir = root.join("info");
        fs::create_dir_all(&trash_dir).expect("trash dir");
        fs::create_dir_all(&info_dir).expect("info dir");
        let trash_path = trash_dir.join("item");
        let info_path = info_dir.join("item.trashinfo");
        fs::write(&trash_path, content).expect("write trash");
        fs::write(&info_path, "[Trash Info]\n").expect("write info");
        TrashEntry {
            name: "item".to_string(),
            trash_path,
            info_path,
            original_path: target,
            deleted_at: Local::now(),
            size: content.len() as u64,
        }
    }

    #[test]
    fn detects_regular_and_dangling_symlink_conflicts() {
        let root = mk_temp_dir("symlink");
        let file = root.join("notes.txt");
        assert!(!has_conflict(&file));
        fs::write(&file, b"ok").expect("write file");
        assert!(has_conflict(&file));
        #[cfg(unix)]
        {
            let link = root.join("broken_link");
            std::os::unix::fs::symlink(root.join("missing"), &link).expect("create symlink");
            assert!(has_conflict(&link), "dangling symlink must conflict");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unique_restore_path_handles_extensions_dotfiles_and_collisions() {
        let root = mk_temp_dir("unique");
        let notes = root.join("notes.txt");
        fs::write(&notes, b"orig").expect("orig");
        assert_eq!(unique_restore_path(&notes), root.join("notes (1).txt"));
        fs::write(root.join("notes (1).txt"), b"1").expect("1");
        assert_eq!(unique_restore_path(&notes), root.join("notes (2).txt"));

        let env_file = root.join(".env");
        fs::write(&env_file, b"A=1").expect("env");
        assert_eq!(unique_restore_path(&env_file), root.join(".env (1)"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skip_keep_both_and_replace_behave_safely() {
        let root = mk_temp_dir("actions");
        let target = root.join("notes.txt");
        fs::write(&target, b"KEEP_ME").expect("target");

        let e_skip = mk_entry(&root, target.clone(), b"TRASHED");
        let out_skip = restore_with_action(&e_skip, ConflictAction::Skip).expect("skip");
        assert_eq!(out_skip, RestoreOutcome::Skipped(target.clone()));
        assert_eq!(fs::read(&target).expect("read"), b"KEEP_ME");
        assert!(e_skip.trash_path.exists());

        let out_both = restore_with_action(&e_skip, ConflictAction::KeepBoth).expect("keep both");
        assert_eq!(
            out_both,
            RestoreOutcome::KeptBoth(root.join("notes (1).txt"))
        );
        assert_eq!(fs::read(&target).expect("orig kept"), b"KEEP_ME");
        assert_eq!(
            fs::read(root.join("notes (1).txt")).expect("copy"),
            b"TRASHED"
        );

        let e_rep = mk_entry(&root, target.clone(), b"REPLACED");
        let out_rep = restore_with_action(&e_rep, ConflictAction::Replace).expect("replace");
        assert_eq!(out_rep, RestoreOutcome::Restored(target.clone()));
        assert_eq!(fs::read(&target).expect("replaced"), b"REPLACED");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn default_conflict_key_is_skip() {
        assert_eq!(ConflictAction::default(), ConflictAction::Skip);
        assert_eq!(
            conflict_key_action(KeyEvent::from(KeyCode::Enter)),
            Some(ConflictAction::Skip)
        );
        assert_eq!(
            conflict_key_action(KeyEvent::from(KeyCode::Esc)),
            Some(ConflictAction::Skip)
        );
        assert_eq!(
            conflict_key_action(KeyEvent::from(KeyCode::Char('s'))),
            Some(ConflictAction::Skip)
        );
        assert_eq!(
            conflict_key_action(KeyEvent::from(KeyCode::Char('k'))),
            Some(ConflictAction::KeepBoth)
        );
        assert_eq!(
            conflict_key_action(KeyEvent::from(KeyCode::Char('r'))),
            Some(ConflictAction::Replace)
        );
    }
}
