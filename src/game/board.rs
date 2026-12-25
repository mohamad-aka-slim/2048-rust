use rand::Rng;

pub const BOARD_SIZE: usize = 4;
pub const WIN_TILE: u32 = 2048;
const TILE_TWO_PROBABILITY: f64 = 0.9;
const SPAWN_VALUE_TWO: u32 = 2;
const SPAWN_VALUE_FOUR: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    cells: [[Option<u32>; BOARD_SIZE]; BOARD_SIZE],
}

impl Default for Board {
    fn default() -> Self {
        Self {
            cells: [[None; BOARD_SIZE]; BOARD_SIZE],
        }
    }
}

impl Board {
    pub fn get(&self, row: usize, col: usize) -> Option<u32> {
        self.cells[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: Option<u32>) {
        self.cells[row][col] = value;
    }

    pub fn cells(&self) -> [[Option<u32>; BOARD_SIZE]; BOARD_SIZE] {
        self.cells
    }

    pub fn from_cells(cells: [[Option<u32>; BOARD_SIZE]; BOARD_SIZE]) -> Self {
        Self { cells }
    }

    pub fn row(&self, r: usize) -> [Option<u32>; BOARD_SIZE] {
        self.cells[r]
    }

    pub fn set_row(&mut self, r: usize, line: [Option<u32>; BOARD_SIZE]) {
        self.cells[r] = line;
    }

    pub fn empty_cell_count(&self) -> usize {
        self.cells
            .iter()
            .flat_map(|row| row.iter())
            .filter(|c| c.is_none())
            .count()
    }

    pub fn spawn_tile(&mut self) -> bool {
        let empty_count = self.empty_cell_count();
        if empty_count == 0 {
            return false;
        }
        let mut rng = rand::thread_rng();
        let target = rng.gen_range(0..empty_count);
        let value = if rng.gen::<f64>() < TILE_TWO_PROBABILITY {
            SPAWN_VALUE_TWO
        } else {
            SPAWN_VALUE_FOUR
        };

        let mut seen = 0;
        for row in &mut self.cells {
            for cell in row.iter_mut() {
                if cell.is_none() {
                    if seen == target {
                        *cell = Some(value);
                        return true;
                    }
                    seen += 1;
                }
            }
        }
        false
    }

    pub fn has_won(&self) -> bool {
        self.cells
            .iter()
            .flat_map(|row| row.iter())
            .any(|&c| c == Some(WIN_TILE))
    }

    pub fn is_full(&self) -> bool {
        self.empty_cell_count() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_board_is_empty() {
        let board = Board::default();
        assert_eq!(board.empty_cell_count(), BOARD_SIZE * BOARD_SIZE);
    }

    #[test]
    fn test_get_set() {
        let mut board = Board::default();
        board.set(1, 2, Some(4));
        assert_eq!(board.get(1, 2), Some(4));
    }
}
