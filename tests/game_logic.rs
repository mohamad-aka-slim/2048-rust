use game_2048::game::{can_move, move_board, Board, Direction, Score, BOARD_SIZE, WIN_TILE};

fn make_board(cells: [[Option<u32>; BOARD_SIZE]; BOARD_SIZE]) -> Board {
    let mut board = Board::default();
    for (r, row) in cells.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            board.set(r, c, val);
        }
    }
    board
}

#[test]
fn test_move_left_merges_tiles() {
    let mut board = make_board([
        [Some(2), Some(2), None, None],
        [None, None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Left);
    assert_eq!(score, Some(4));
    assert_eq!(board.get(0, 0), Some(4));
    assert_eq!(board.get(0, 1), None);
}

#[test]
fn test_move_right_merges_tiles() {
    let mut board = make_board([
        [None, None, Some(4), Some(4)],
        [None, None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Right);
    assert_eq!(score, Some(8));
    assert_eq!(board.get(0, 3), Some(8));
    assert_eq!(board.get(0, 2), None);
}

#[test]
fn test_move_up_merges_tiles() {
    let mut board = make_board([
        [Some(2), None, None, None],
        [Some(2), None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Up);
    assert_eq!(score, Some(4));
    assert_eq!(board.get(0, 0), Some(4));
    assert_eq!(board.get(1, 0), None);
}

#[test]
fn test_move_down_merges_tiles() {
    let mut board = make_board([
        [None, None, None, None],
        [None, None, None, None],
        [Some(8), None, None, None],
        [Some(8), None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Down);
    assert_eq!(score, Some(16));
    assert_eq!(board.get(3, 0), Some(16));
    assert_eq!(board.get(2, 0), None);
}

#[test]
fn test_no_double_merge_in_single_move() {
    // Four 2s in a row should merge into two 4s, not one 8.
    let mut board = make_board([
        [Some(2), Some(2), Some(2), Some(2)],
        [None, None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Left);
    assert_eq!(score, Some(8)); // two merges of 4 each
    assert_eq!(board.get(0, 0), Some(4));
    assert_eq!(board.get(0, 1), Some(4));
    assert_eq!(board.get(0, 2), None);
    assert_eq!(board.get(0, 3), None);
}

#[test]
fn test_invalid_move_returns_none() {
    let mut board = make_board([
        [Some(2), None, None, None],
        [None, None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let result = move_board(&mut board, Direction::Left);
    assert_eq!(result, None);
}

#[test]
fn test_score_accumulation() {
    let mut score = Score::default();
    score.add(4);
    score.add(8);
    assert_eq!(score.current(), 12);
    assert_eq!(score.best(), 12);
}

#[test]
fn test_score_best_tracking() {
    let mut score = Score::with_best(100);
    score.add(50);
    assert_eq!(score.current(), 50);
    assert_eq!(score.best(), 100);
    score.add(60);
    assert_eq!(score.current(), 110);
    assert_eq!(score.best(), 110);
}

#[test]
fn test_score_reset() {
    let mut score = Score::default();
    score.add(20);
    score.reset();
    assert_eq!(score.current(), 0);
    assert_eq!(score.best(), 20);
}

#[test]
fn test_win_detection() {
    let mut board = Board::default();
    board.set(0, 0, Some(WIN_TILE));
    assert!(board.has_won());
}

#[test]
fn test_game_over_no_moves() {
    let board = make_board([
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), Some(2)],
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), Some(2)],
    ]);
    assert!(!can_move(&board));
}

#[test]
fn test_can_move_with_empty_cells() {
    let board = make_board([
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), Some(2)],
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), None],
    ]);
    assert!(can_move(&board));
}

#[test]
fn test_can_move_with_adjacent_equal_tiles() {
    let board = make_board([
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), Some(2)],
        [Some(2), Some(4), Some(8), Some(16)],
        [Some(16), Some(8), Some(4), Some(4)],
    ]);
    assert!(can_move(&board));
}

#[test]
fn test_slide_without_merge() {
    let mut board = make_board([
        [None, None, None, Some(2)],
        [None, None, None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Left);
    assert_eq!(score, Some(0));
    assert_eq!(board.get(0, 0), Some(2));
    assert_eq!(board.get(0, 3), None);
}

#[test]
fn test_multiple_merges_in_different_rows() {
    let mut board = make_board([
        [Some(2), Some(2), None, None],
        [Some(4), Some(4), None, None],
        [None, None, None, None],
        [None, None, None, None],
    ]);
    let score = move_board(&mut board, Direction::Left);
    assert_eq!(score, Some(12)); // 4 + 8
    assert_eq!(board.get(0, 0), Some(4));
    assert_eq!(board.get(1, 0), Some(8));
}
