# 2048 Terminal Game

A fast, polished 2048 puzzle game that runs in the terminal. Built in Rust
with [Ratatui](https://ratatui.rs/) and Crossterm, it combines the classic
4x4 sliding-tile rules with persistent scores, undo support, pause and resume,
and a responsive terminal interface.

## Features

- Classic 2048 movement and merge rules on a 4x4 board
- 90% chance to spawn a `2` and 10% chance to spawn a `4`
- Current score and all-time best-score tracking
- Automatic saving and restoration of the board, current score, and best score
- Undo for the previous move
- Pause and resume, restart, win, continue, and game-over states
- Ratatui rendering with a colored tile palette and Unicode border support
- Safe terminal cleanup that restores raw mode and alternate-screen state

## Requirements

- Rust stable toolchain
- A terminal that supports ANSI colors and Unicode

## Run

Clone the repository and start the game from its root directory:

```bash
git clone https://github.com/mohamad-aka-slim/2048-rust.git
cd 2048-rust
cargo run --release
```

For a development build:

```bash
cargo run
```

## Controls

| Key | Action |
| --- | --- |
| Arrow keys or `W`, `A`, `S`, `D` | Move tiles |
| `U` | Undo the last valid move |
| `P` | Pause or resume |
| `R` | Restart |
| `Q` or `Esc` | Quit |
| `Enter` | Continue after reaching 2048 |

## Saved data

The game stores a JSON save file under the platform's standard data directory:

| Platform | Location |
| --- | --- |
| Windows | `%APPDATA%\game_2048\save.json` |
| Linux | `$XDG_DATA_HOME/game_2048/save.json`, or `~/.local/share/game_2048/save.json` |
| macOS | `~/.local/share/game_2048/save.json` |

Remove `save.json` to clear the saved board, score, and best score.

## Project structure

```text
src/
├── main.rs                 Application entry point
├── lib.rs                  Public module exports
├── app.rs                  Game loop, application state, and terminal lifecycle
├── game/
│   ├── board.rs            4x4 board and tile spawning
│   ├── logic.rs            Movement and merge rules
│   ├── scoring.rs          Current and best scores
│   └── state.rs            Game directions and statuses
├── input/
│   └── handler.rs          Keyboard event-to-action mapping
├── storage/
│   └── persistence.rs      JSON save and load handling
└── ui/
    ├── layout.rs           Terminal layout
    ├── board.rs            Board rendering
    ├── widgets.rs          Header and footer rendering
    └── theme.rs            Tile and text styles

tests/
├── app_tests.rs            Application behavior and persistence
├── board_tests.rs          Board spawning and state
└── game_logic.rs           Movement and scoring behavior
```

The game engine in `src/game` is independent of Ratatui and Crossterm. The UI
renders `Board` data, while `src/app.rs` coordinates input, state, rendering,
and persistence.

## Development

Run the complete Rust validation suite:

```bash
cargo fmt --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
