use game_2048::game::{Board, BOARD_SIZE, WIN_TILE};

#[test]
fn test_new_board_is_empty() {
    let board = Board::default();
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            assert_eq!(board.get(r, c), None);
        }
    }
}

#[test]
fn test_spawn_tile_on_empty_board() {
    let mut board = Board::default();
    let spawned = board.spawn_tile();
    assert!(spawned);
    let mut filled = 0;
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            if board.get(r, c).is_some() {
                filled += 1;
            }
        }
    }
    assert_eq!(filled, 1);
}

#[test]
fn test_spawn_tile_value_is_two_or_four() {
    let mut board = Board::default();
    board.spawn_tile();
    let value = (0..BOARD_SIZE)
        .flat_map(|r| (0..BOARD_SIZE).map(move |c| (r, c)))
        .find_map(|(r, c)| board.get(r, c))
        .expect("tile should exist");
    assert!(value == 2 || value == 4);
}

#[test]
fn test_spawn_fails_on_full_board() {
    let mut board = Board::default();
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            board.set(r, c, Some(2));
        }
    }
    assert!(!board.spawn_tile());
}

#[test]
fn test_has_won_detects_win_tile() {
    let mut board = Board::default();
    board.set(1, 2, Some(WIN_TILE));
    assert!(board.has_won());
}

#[test]
fn test_has_won_returns_false_without_win_tile() {
    let mut board = Board::default();
    board.set(0, 0, Some(1024));
    assert!(!board.has_won());
}

#[test]
fn test_is_full_when_all_cells_occupied() {
    let mut board = Board::default();
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            board.set(r, c, Some(2));
        }
    }
    assert!(board.is_full());
}

#[test]
fn test_is_not_full_when_one_cell_empty() {
    let mut board = Board::default();
    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            board.set(r, c, Some(2));
        }
    }
    board.set(3, 3, None);
    assert!(!board.is_full());
}

#[test]
fn test_empty_cells_count() {
    let mut board = Board::default();
    board.set(0, 0, Some(2));
    board.set(2, 3, Some(4));
    assert_eq!(board.empty_cell_count(), 14);
}
