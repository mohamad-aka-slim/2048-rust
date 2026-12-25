use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use super::theme;

pub fn render_header(frame: &mut Frame, area: Rect, score: u64, best: u64) {
    let title = Line::from(vec![
        Span::styled("  2048  ", theme::title_style()),
        Span::styled("  Join the tiles, get to 2048!", theme::header_style()),
    ]);

    let score_text = score.to_string();
    let best_text = best.to_string();
    let scores = Line::from(vec![
        Span::styled("  Score: ", theme::score_label_style()),
        Span::styled(score_text.as_str(), theme::score_value_style()),
        Span::styled("    Best: ", theme::score_label_style()),
        Span::styled(best_text.as_str(), theme::score_value_style()),
    ]);

    let block = Block::default()
        .borders(Borders::NONE)
        .style(Style::default().bg(theme::board_bg_color()));

    let paragraph = Paragraph::new(vec![title, Line::from(""), scores])
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

pub fn render_footer(frame: &mut Frame, area: Rect, status_text: &str) {
    let controls = "  [WASD/Arrows] Move  [R] Restart  [U] Undo  [P] Pause  [Q/Esc] Quit";
    let lines = vec![
        Line::from(Span::styled(controls, theme::footer_style())),
        Line::from(vec![
            Span::styled("  ", theme::footer_style()),
            Span::styled(
                status_text,
                theme::footer_style().add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let block = Block::default()
        .borders(Borders::NONE)
        .style(Style::default().bg(theme::board_bg_color()));

    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}
