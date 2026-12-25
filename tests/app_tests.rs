use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use game_2048::app::App;
use game_2048::game::{Board, Direction, GameStatus, BOARD_SIZE};
use game_2048::input::Action;
use game_2048::storage::{Persistence, SaveData};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempSave {
    persistence: Persistence,
    path: PathBuf,
}

impl TempSave {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("game_2048_test_{}_{}.json", std::process::id(), n));
        let _ = fs::remove_file(&path);
        Self {
            persistence: Persistence::with_path(&path),
            path,
        }
    }
}

impl Drop for TempSave {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn tile_count(board: &Board) -> usize {
    let mut count = 0;
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            if board.get(r, c).is_some() {
                count += 1;
            }
        }
    }
    count
}

fn play_until_score(app: &mut App, max_moves: usize) {
    let directions = [
        Direction::Left,
        Direction::Down,
        Direction::Right,
        Direction::Up,
    ];
    for step in 0..max_moves {
        if app.score().current() > 0 {
            return;
        }
        app.handle_action(Action::Move(directions[step % directions.len()]))
            .expect("move should not fail");
    }
}

#[test]
fn test_new_game_has_two_tiles() {
    let save = TempSave::new();
    let app = App::new(save.persistence.clone()).expect("app should start");
    assert_eq!(tile_count(app.board()), 2);
    assert_eq!(app.score().current(), 0);
    assert_eq!(app.status(), GameStatus::Playing);
}

#[test]
fn test_undo_restores_board_and_score() {
    let save = TempSave::new();
    let mut app = App::new(save.persistence.clone()).expect("app should start");

    let mut undone = false;
    for direction in [
        Direction::Left,
        Direction::Down,
        Direction::Right,
        Direction::Up,
    ] {
        let before_board = app.board().clone();
        let before_score = app.score().current();
        app.handle_action(Action::Move(direction))
            .expect("move should not fail");
        if app.board() != &before_board {
            app.handle_action(Action::Undo)
                .expect("undo should not fail");
            assert_eq!(app.board(), &before_board);
            assert_eq!(app.score().current(), before_score);
            undone = true;
            break;
        }
    }
    assert!(undone, "at least one direction must change the board");
}

#[test]
fn test_undo_without_history_does_nothing() {
    let save = TempSave::new();
    let mut app = App::new(save.persistence.clone()).expect("app should start");
    let before = app.board().clone();
    app.handle_action(Action::Undo)
        .expect("undo should not fail");
    assert_eq!(app.board(), &before);
}

#[test]
fn test_restart_resets_game() {
    let save = TempSave::new();
    let mut app = App::new(save.persistence.clone()).expect("app should start");
    play_until_score(&mut app, 100);
    app.handle_action(Action::Restart)
        .expect("restart should not fail");
    assert_eq!(tile_count(app.board()), 2);
    assert_eq!(app.score().current(), 0);
    assert_eq!(app.status(), GameStatus::Playing);
}

#[test]
fn test_pause_blocks_moves() {
    let save = TempSave::new();
    let mut app = App::new(save.persistence.clone()).expect("app should start");
    app.handle_action(Action::Pause)
        .expect("pause should not fail");
    assert_eq!(app.status(), GameStatus::Paused);

    let before = app.board().clone();
    for direction in [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ] {
        app.handle_action(Action::Move(direction))
            .expect("move should not fail");
    }
    assert_eq!(app.board(), &before);

    app.handle_action(Action::Pause)
        .expect("resume should not fail");
    assert_eq!(app.status(), GameStatus::Playing);
}

#[test]
fn test_best_score_persists_between_sessions() {
    let save = TempSave::new();
    let mut app = App::new(save.persistence.clone()).expect("app should start");
    play_until_score(&mut app, 200);
    let best = app.score().best();
    assert!(best > 0, "a merge should add score within 200 moves");
    drop(app);

    let restored = App::new(save.persistence.clone()).expect("app should reload");
    assert_eq!(restored.score().best(), best);
}

#[test]
fn test_save_data_roundtrip() {
    let save = TempSave::new();
    let mut board = Board::default();
    board.set(0, 0, Some(2));
    board.set(3, 3, Some(1024));
    let data = SaveData::from_game(256, &board, 128);
    save.persistence.save(&data).expect("save should succeed");

    let loaded = save
        .persistence
        .load()
        .expect("load should succeed")
        .expect("save data should exist");
    assert_eq!(loaded, data);
    assert_eq!(loaded.best, 256);
    let game = loaded.game.expect("game snapshot should exist");
    assert_eq!(game.cells[0][0], Some(2));
    assert_eq!(game.cells[3][3], Some(1024));
    assert_eq!(game.score, 128);
}
