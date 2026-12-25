pub mod board;
pub mod logic;
pub mod scoring;
pub mod state;

pub use board::{Board, BOARD_SIZE, WIN_TILE};
pub use logic::{can_move, move_board};
pub use scoring::Score;
pub use state::{Direction, GameStatus};
