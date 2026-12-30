use super::AppState;
use crate::restore::{
    has_conflict, prompt_conflict_in_tui, restore_with_action, ConflictAction, RestoreOutcome,
};
use crate::trash::TrashEntry;
use crate::ui::FeedbackKind;
use anyhow::Result;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::fs;
use std::io;

pub(super) fn apply_batch_restore(
    app: &mut AppState,
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    filtered: &[usize],
) -> Result<bool> {
    let mut targets = app.target_indices(filtered);
    targets.sort_unstable();
    let mut ok_names = Vec::new();
    let mut skipped = 0usize;
    let mut errors = Vec::new();
    for idx in targets {
        let entry = app.entries[idx].clone();
        let action = if has_conflict(&entry.original_path) {
            prompt_conflict_in_tui(terminal, &entry.original_path)?
        } else {
            ConflictAction::Skip
        };
        match apply_one_restore(app, &entry, action) {
            Ok((_, true)) => skipped += 1,
            Ok((name, false)) => ok_names.push(name),
            Err(e) => errors.push(format!("{e}")),
        }
    }
    report_restore_batch(app, &ok_names, skipped, &errors);
    app.reload_entries()
}

pub(super) fn apply_batch_delete(app: &mut AppState, filtered: &[usize]) -> Result<bool> {
    let targets = app.target_indices(filtered);
    let mut ok_names = Vec::new();
    let mut errors = Vec::new();
    for idx in targets {
        let entry = app.entries[idx].clone();
        let name = entry_name(&entry);
        match delete_entry(&entry) {
            Ok(()) => {
                app.deleted_count += 1;
                ok_names.push(name);
            }
            Err(e) => errors.push(format!("{e}")),
        }
    }
    report_batch(app, &ok_names, &errors, false);
    app.reload_entries()
}

fn entry_name(entry: &TrashEntry) -> String {
    entry
        .original_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| entry.original_path.to_string_lossy().into_owned())
}

fn apply_one_restore(
    app: &mut AppState,
    entry: &TrashEntry,
    action: ConflictAction,
) -> Result<(String, bool)> {
    let name = entry_name(entry);
    match restore_with_action(entry, action)? {
        RestoreOutcome::Restored(_) => {
            app.restored_count += 1;
            Ok((name, false))
        }
        RestoreOutcome::KeptBoth(dest) => {
            app.restored_count += 1;
            let alt = dest
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or(name);
            Ok((alt, false))
        }
        RestoreOutcome::Skipped(_) => {
            app.skipped_count += 1;
            Ok((name, true))
        }
    }
}

fn report_restore_batch(
    app: &mut AppState,
    ok_names: &[String],
    skipped: usize,
    errors: &[String],
) {
    if ok_names.is_empty() && skipped > 0 && errors.is_empty() {
        app.set_feedback(
            format!("Skipped {skipped} conflicting item(s)"),
            FeedbackKind::Info,
        );
        return;
    }
    report_batch(app, ok_names, errors, true);
}

fn report_batch(app: &mut AppState, ok_names: &[String], errors: &[String], is_restore: bool) {
    if ok_names.is_empty() {
        if let Some(first_err) = errors.first() {
            app.set_feedback(format!("Failed: {first_err}"), FeedbackKind::Alert);
        }
        return;
    }
    let (msg, kind) = if is_restore {
        let label = if ok_names.len() == 1 {
            format!("✔ Restored '{}'", ok_names[0])
        } else {
            format!("✔ Restored {} items", ok_names.len())
        };
        (label, FeedbackKind::Success)
    } else {
        let label = if ok_names.len() == 1 {
            format!("Deleted '{}'", ok_names[0])
        } else {
            format!("Permanently deleted {} items", ok_names.len())
        };
        (label, FeedbackKind::Warn)
    };
    app.set_feedback(msg, kind);
}

fn delete_entry(entry: &TrashEntry) -> Result<()> {
    if entry.trash_path.exists() {
        let _ = if entry.trash_path.is_dir() {
            fs::remove_dir_all(&entry.trash_path)
        } else {
            fs::remove_file(&entry.trash_path)
        };
    }
    let _ = fs::remove_file(&entry.info_path);
    Ok(())
}
