use crate::trash::TrashEntry;
use crate::ui::{self, FeedbackKind};
use humansize::{format_size, BINARY};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Row, Table, TableState},
    Frame,
};
use std::collections::HashSet;
use std::time::Instant;

pub(super) struct ListViewData<'a> {
    pub entries: &'a [TrashEntry],
    pub filtered: &'a [usize],
    pub selected: &'a HashSet<usize>,
    pub visual_anchor: Option<usize>,
    pub searching: bool,
    pub filter: &'a str,
    pub feedback: Option<&'a (String, FeedbackKind, Instant)>,
}

fn build_header(data: &ListViewData<'_>) -> Paragraph<'static> {
    let total_size: u64 = data
        .filtered
        .iter()
        .map(|&idx| data.entries[idx].size)
        .sum();
    let mut spans = vec![Span::styled(
        format!(
            " TOSS — Trashed Items ({}) | Selected: {} | Total Size: {}",
            data.filtered.len(),
            data.selected.len(),
            format_size(total_size, BINARY)
        ),
        ui::style_header(),
    )];
    if data.visual_anchor.is_some() {
        spans.push(Span::raw("   "));
        spans.push(Span::styled(" [VISUAL RANGE] ", ui::style_selected()));
    }
    Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL))
}

fn build_row(
    data: &ListViewData<'_>,
    list_pos: usize,
    real_idx: usize,
    cur_sel: usize,
) -> Row<'static> {
    let e = &data.entries[real_idx];
    let in_visual = data
        .visual_anchor
        .is_some_and(|anchor| list_pos >= anchor.min(cur_sel) && list_pos <= anchor.max(cur_sel));
    let mark = if data.selected.contains(&real_idx) || in_visual {
        "[✓]"
    } else {
        "[ ]"
    };
    let mut row = Row::new(vec![
        mark.to_string(),
        e.deleted_at.format("%Y-%m-%d %H:%M:%S").to_string(),
        format_size(e.size, BINARY),
        e.original_path.to_string_lossy().to_string(),
    ]);
    if in_visual {
        row = row.style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    }
    row
}

fn build_footer(data: &ListViewData<'_>) -> Paragraph<'static> {
    if data.searching {
        let count = data.filtered.len();
        let plural = if count == 1 { "" } else { "es" };
        let label = if data.filter.is_empty() {
            "type to filter...".to_string()
        } else {
            data.filter.to_string()
        };
        let spans = vec![
            Span::styled(" Search: ", ui::style_header()),
            Span::styled(label, ui::style_warn()),
            Span::styled(format!(" ({count} match{plural}) "), ui::style_dimmed()),
            Span::styled("[Enter] Done | [Esc] Clear", ui::style_dimmed()),
        ];
        return Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL));
    }
    if data.visual_anchor.is_some() {
        let spans = vec![
            Span::styled(" [VISUAL] ", ui::style_selected()),
            Span::styled(
                " [j/k] Select Range | [v/Esc] Exit Visual | [r] Restore | [d] Delete | [q] Quit",
                ui::style_dimmed(),
            ),
        ];
        return Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL));
    }
    Paragraph::new(
        " [Space/Enter] Toggle | [v] Visual | [r] Restore | [d] Delete | [/] Filter | [a] All | [q] Quit",
    )
    .style(ui::style_dimmed())
    .block(Block::default().borders(Borders::ALL))
}

fn draw_toast(f: &mut Frame, header_area: Rect, msg: &str, kind: &FeedbackKind) {
    let (border_color, text_style) = match kind {
        FeedbackKind::Success => (ui::COLOR_SUCCESS, ui::style_success()),
        FeedbackKind::Warn => (ui::COLOR_WARN, ui::style_warn()),
        FeedbackKind::Alert => (ui::COLOR_ALERT, ui::style_alert()),
        FeedbackKind::Info => (ui::COLOR_ACCENT, ui::style_header()),
    };
    let toast_width = (msg.chars().count() as u16 + 4)
        .max(24)
        .min(f.area().width.saturating_sub(4));
    let toast_x = f.area().width.saturating_sub(toast_width + 2);
    let toast_y = header_area.y + header_area.height;
    let area = Rect::new(toast_x, toast_y, toast_width, 3);
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));
    f.render_widget(
        Paragraph::new(format!(" {msg}"))
            .style(text_style)
            .block(block),
        area,
    );
}

pub(super) fn draw_list_ui(f: &mut Frame, data: &ListViewData<'_>, state: &mut TableState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(f.area());
    f.render_widget(build_header(data), chunks[0]);
    let cur_sel = state.selected().unwrap_or(0);
    let rows: Vec<Row<'static>> = data
        .filtered
        .iter()
        .enumerate()
        .map(|(pos, &idx)| build_row(data, pos, idx, cur_sel))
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
    f.render_widget(build_footer(data), chunks[2]);
    if let Some((msg, kind, _)) = data.feedback {
        draw_toast(f, chunks[0], msg, kind);
    }
}
