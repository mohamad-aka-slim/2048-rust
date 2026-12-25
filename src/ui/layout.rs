use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub const CELL_WIDTH: u16 = 8;
pub const CELL_HEIGHT: u16 = 3;
pub const BOARD_PADDING: u16 = 1;
pub const GRID_SIZE: u16 = 4;
const BORDER_WIDTH: u16 = 2;
const HEADER_HEIGHT: u16 = 4;
const FOOTER_HEIGHT: u16 = 3;

pub fn board_area_width() -> u16 {
    GRID_SIZE * CELL_WIDTH + (GRID_SIZE + 1) * BOARD_PADDING + BORDER_WIDTH
}

pub fn board_area_height() -> u16 {
    GRID_SIZE * CELL_HEIGHT + (GRID_SIZE + 1) * BOARD_PADDING + BORDER_WIDTH
}

pub fn app_layout(area: Rect) -> [Rect; 3] {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(HEADER_HEIGHT),
            Constraint::Min(board_area_height()),
            Constraint::Length(FOOTER_HEIGHT),
        ])
        .split(area);
    [chunks[0], chunks[1], chunks[2]]
}

pub fn center_board(area: Rect) -> Rect {
    let w = board_area_width();
    let h = board_area_height();
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w.min(area.width), h.min(area.height))
}
