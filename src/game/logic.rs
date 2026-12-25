use super::board::{Board, BOARD_SIZE};
use super::state::Direction;

struct MergeResult {
    line: [Option<u32>; BOARD_SIZE],
    score: u32,
}

fn merge_line_left(line: &[Option<u32>; BOARD_SIZE]) -> MergeResult {
    let mut compacted = [None; BOARD_SIZE];
    let mut write_idx = 0;
    for &cell in line {
        if cell.is_some() {
            compacted[write_idx] = cell;
            write_idx += 1;
        }
    }

    let mut merged = [None; BOARD_SIZE];
    let mut score = 0u32;
    let mut i = 0;
    let mut j = 0;
    while i < BOARD_SIZE {
        if let Some(val) = compacted[i] {
            if i + 1 < BOARD_SIZE && compacted[i + 1] == Some(val) {
                let new_val = val * 2;
                merged[j] = Some(new_val);
                score += new_val;
                i += 2;
            } else {
                merged[j] = Some(val);
                i += 1;
            }
            j += 1;
        } else {
            break;
        }
    }

    MergeResult {
        line: merged,
        score,
    }
}

fn get_column(board: &Board, col: usize) -> [Option<u32>; BOARD_SIZE] {
    let mut line = [None; BOARD_SIZE];
    for (r, cell) in line.iter_mut().enumerate() {
        *cell = board.get(r, col);
    }
    line
}

fn set_column(board: &mut Board, col: usize, line: &[Option<u32>; BOARD_SIZE]) {
    for (r, &val) in line.iter().enumerate() {
        board.set(r, col, val);
    }
}

fn reverse_line(line: &[Option<u32>; BOARD_SIZE]) -> [Option<u32>; BOARD_SIZE] {
    let mut reversed = [None; BOARD_SIZE];
    for (i, slot) in reversed.iter_mut().enumerate() {
        *slot = line[BOARD_SIZE - 1 - i];
    }
    reversed
}

pub fn move_board(board: &mut Board, direction: Direction) -> Option<u32> {
    let mut total_score = 0u32;
    let mut changed = false;

    match direction {
        Direction::Left => {
            for r in 0..BOARD_SIZE {
                let original = board.row(r);
                let result = merge_line_left(&original);
                if result.line != original {
                    changed = true;
                }
                board.set_row(r, result.line);
                total_score += result.score;
            }
        }
        Direction::Right => {
            for r in 0..BOARD_SIZE {
                let original = board.row(r);
                let reversed = reverse_line(&original);
                let result = merge_line_left(&reversed);
                let new_line = reverse_line(&result.line);
                if new_line != original {
                    changed = true;
                }
                board.set_row(r, new_line);
                total_score += result.score;
            }
        }
        Direction::Up => {
            for c in 0..BOARD_SIZE {
                let original = get_column(board, c);
                let result = merge_line_left(&original);
                if result.line != original {
                    changed = true;
                }
                set_column(board, c, &result.line);
                total_score += result.score;
            }
        }
        Direction::Down => {
            for c in 0..BOARD_SIZE {
                let original = get_column(board, c);
                let reversed = reverse_line(&original);
                let result = merge_line_left(&reversed);
                let new_line = reverse_line(&result.line);
                if new_line != original {
                    changed = true;
                }
                set_column(board, c, &new_line);
                total_score += result.score;
            }
        }
    }

    if changed {
        Some(total_score)
    } else {
        None
    }
}

pub fn can_move(board: &Board) -> bool {
    if !board.is_full() {
        return true;
    }

    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            let val = board.get(r, c);
            if c + 1 < BOARD_SIZE && board.get(r, c + 1) == val {
                return true;
            }
            if r + 1 < BOARD_SIZE && board.get(r + 1, c) == val {
                return true;
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_board(rows: [[Option<u32>; BOARD_SIZE]; BOARD_SIZE]) -> Board {
        let mut board = Board::default();
        for (r, row) in rows.iter().enumerate() {
            for (c, &val) in row.iter().enumerate() {
                board.set(r, c, val);
            }
        }
        board
    }

    #[test]
    fn test_merge_left_basic() {
        let mut board = make_board([
            [Some(2), None, Some(2), None],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
        ]);
        let score = move_board(&mut board, Direction::Left);
        assert_eq!(score, Some(4));
        assert_eq!(board.get(0, 0), Some(4));
        assert_eq!(board.get(0, 1), None);
    }

    #[test]
    fn test_no_double_merge() {
        let mut board = make_board([
            [Some(2), Some(2), Some(2), Some(2)],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
        ]);
        let score = move_board(&mut board, Direction::Left);
        assert_eq!(score, Some(8));
        assert_eq!(board.get(0, 0), Some(4));
        assert_eq!(board.get(0, 1), Some(4));
        assert_eq!(board.get(0, 2), None);
    }

    #[test]
    fn test_invalid_move_returns_none() {
        let mut board = make_board([
            [Some(2), None, None, None],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
            [None; BOARD_SIZE],
        ]);
        let score = move_board(&mut board, Direction::Left);
        assert_eq!(score, None);
    }

    #[test]
    fn test_can_move_empty_board() {
        let board = Board::default();
        assert!(can_move(&board));
    }

    #[test]
    fn test_game_over_detection() {
        let board = make_board([
            [Some(2), Some(4), Some(8), Some(16)],
            [Some(16), Some(8), Some(4), Some(2)],
            [Some(2), Some(4), Some(8), Some(16)],
            [Some(16), Some(8), Some(4), Some(2)],
        ]);
        assert!(!can_move(&board));
    }
}
