use ratatui::style::{Color, Modifier, Style};

const EMPTY_BG: Color = Color::Rgb(60, 58, 51);
const EMPTY_FG: Color = Color::Rgb(60, 58, 51);
const DARK_TEXT: Color = Color::Rgb(119, 110, 101);
const LIGHT_TEXT: Color = Color::Rgb(249, 246, 242);
const LABEL_TEXT: Color = Color::Rgb(238, 228, 218);
const GOLD: Color = Color::Rgb(237, 194, 46);
const BOARD_BG: Color = Color::Rgb(187, 173, 160);

/// Returns (background, foreground) colors for a tile value.
pub fn tile_colors(value: Option<u32>) -> (Color, Color) {
    match value {
        None => (EMPTY_BG, EMPTY_FG),
        Some(2) => (Color::Rgb(238, 228, 218), DARK_TEXT),
        Some(4) => (Color::Rgb(237, 224, 200), DARK_TEXT),
        Some(8) => (Color::Rgb(242, 177, 121), LIGHT_TEXT),
        Some(16) => (Color::Rgb(245, 149, 99), LIGHT_TEXT),
        Some(32) => (Color::Rgb(246, 124, 95), LIGHT_TEXT),
        Some(64) => (Color::Rgb(246, 94, 59), LIGHT_TEXT),
        Some(128) => (Color::Rgb(237, 207, 114), LIGHT_TEXT),
        Some(256) => (Color::Rgb(237, 204, 97), LIGHT_TEXT),
        Some(512) => (Color::Rgb(237, 200, 80), LIGHT_TEXT),
        Some(1024) => (Color::Rgb(237, 197, 63), LIGHT_TEXT),
        Some(2048) => (Color::Rgb(237, 194, 46), LIGHT_TEXT),
        Some(_) => (Color::Rgb(60, 58, 51), LIGHT_TEXT),
    }
}

pub fn tile_style(value: Option<u32>) -> Style {
    let (bg, fg) = tile_colors(value);
    Style::default().bg(bg).fg(fg)
}

pub fn header_style() -> Style {
    Style::default().fg(DARK_TEXT)
}

pub fn title_style() -> Style {
    Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
}

pub fn score_label_style() -> Style {
    Style::default().fg(LABEL_TEXT)
}

pub fn score_value_style() -> Style {
    Style::default().fg(LIGHT_TEXT).add_modifier(Modifier::BOLD)
}

pub fn footer_style() -> Style {
    Style::default().fg(DARK_TEXT)
}

pub fn board_bg_color() -> Color {
    BOARD_BG
}
