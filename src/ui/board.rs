use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

use crate::game::board::Board;

use super::layout::{center_board, CELL_HEIGHT, CELL_WIDTH, GRID_SIZE};
use super::theme;

pub fn render_board(frame: &mut Frame, area: Rect, board: &Board) {
    let board_rect = center_board(area);

    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::board_bg_color()))
        .style(Style::default().bg(theme::board_bg_color()));
    let inner = outer_block.inner(board_rect);
    frame.render_widget(outer_block, board_rect);

    for row in 0..GRID_SIZE as usize {
        for col in 0..GRID_SIZE as usize {
            let value = board.get(row, col);
            let cell_rect = cell_area(inner, row, col);
            render_cell(frame, cell_rect, value);
        }
    }
}

fn cell_area(parent: Rect, row: usize, col: usize) -> Rect {
    let x = parent.x + (col as u16) * (CELL_WIDTH + 1) + 1;
    let y = parent.y + (row as u16) * (CELL_HEIGHT + 1) + 1;
    let w = CELL_WIDTH.min(parent.width.saturating_sub(x - parent.x));
    let h = CELL_HEIGHT.min(parent.height.saturating_sub(y - parent.y));
    Rect::new(x, y, w, h)
}

fn render_cell(frame: &mut Frame, area: Rect, value: Option<u32>) {
    let style = theme::tile_style(value);
    let (bg, _) = theme::tile_colors(value);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(bg))
        .style(style);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let Some(value) = value else {
        return;
    };

    let text = value.to_string();
    let padded = pad_center(&text, inner.width as usize);
    let line = Line::from(Span::styled(padded, style));

    let vertical_offset = inner.height.saturating_sub(1) / 2;
    let text_area = Rect::new(
        inner.x,
        inner.y + vertical_offset,
        inner.width,
        1.min(inner.height),
    );

    let paragraph = Paragraph::new(line).style(style);
    frame.render_widget(paragraph, text_area);
}

fn pad_center(text: &str, width: usize) -> String {
    if text.len() >= width {
        return text[..width].to_string();
    }
    let total_pad = width - text.len();
    let left_pad = total_pad / 2;
    let right_pad = total_pad - left_pad;
    format!("{}{}{}", " ".repeat(left_pad), text, " ".repeat(right_pad))
}
