# 2048 Terminal Game

A terminal implementation of the 2048 puzzle game, written in Rust with
[ratatui](https://crates.io/crates/ratatui) 0.30.2 and crossterm.

## Features

- Classic 4x4 2048 gameplay: slide and merge tiles, 90% / 10% spawn chance for 2 and 4.
- Score and best-score tracking. The best score, current board, and current score persist between sessions.
- Undo (`U`) restores the previous board and score.
- Pause / resume, restart, win screen with continue, and game-over detection.
- Colored tile palette based on the original 2048 design, with rounded borders.
- Terminal is restored on normal exit and on errors (raw mode and alternate screen).

## Requirements

- Rust stable toolchain (`cargo` and `rustc`).
- A terminal with Unicode support for rounded borders.

## Installation and run

```bash
git clone <repository-url>
cd 2048-rust
cargo run --release
```

For development:

```bash
cargo build
cargo run
```

## Controls

| Key | Action |
|---|---|
| Arrow keys or W / A / S / D | Move tiles |
| R | Restart game |
| U | Undo last move |
| P | Pause / resume |
| Q or Esc | Quit |
| Enter | Continue after reaching 2048 |

## Save data

The game saves its state as JSON:

- Windows: `%APPDATA%\game_2048\save.json`
- Linux / macOS: `$XDG_DATA_HOME/game_2048/save.json` or `~/.local/share/game_2048/save.json`

Delete this file to start with a fresh best score.

## Architecture

```text
2048-rust/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs              Entry point; creates App with default persistence
│   ├── lib.rs               Library root exposing the modules
│   ├── app.rs               App state, game loop, terminal guard (RAII)
│   ├── game/
│   │   ├── mod.rs           Module exports
│   │   ├── board.rs         Board (4x4 grid), tile spawning, win check
│   │   ├── logic.rs         Slide and merge for all four directions
│   │   ├── scoring.rs       Current and best score
│   │   └── state.rs         Direction and GameStatus enums
│   ├── ui/
│   │   ├── mod.rs           UI exports
│   │   ├── layout.rs        Header / board / footer layout and sizing
│   │   ├── board.rs         Board and tile rendering
│   │   ├── widgets.rs       Header and footer rendering
│   │   └── theme.rs         Tile color palette and text styles
│   ├── input/
│   │   ├── mod.rs           Input exports
│   │   └── handler.rs       Action enum and KeyEvent mapping
│   └── storage/
│       ├── mod.rs           Storage exports
│       └── persistence.rs   JSON save/load of best score and game state
└── tests/
    ├── board_tests.rs       Board, spawn, win, and full-board tests
    ├── game_logic.rs        Movement, merge, and score tests
    └── app_tests.rs         Undo, restart, pause, and persistence tests
```

The game engine in `src/game` has no dependency on ratatui or crossterm.
`src/ui` only reads the board through `Board::get`. `src/app` connects the
engine, input mapping, UI, and storage.

## Testing and checks

```bash
cargo check
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
```
