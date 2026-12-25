use std::io::{self, Stdout};
use std::time::Duration;

use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::game::{can_move, move_board, Board, GameStatus, Score};
use crate::input::{handle_event, Action};
use crate::storage::{Persistence, SaveData};
use crate::ui::{app_layout, render_board, render_footer, render_header};

const INITIAL_TILE_COUNT: usize = 2;
const POLL_TIMEOUT_MS: u64 = 50;

pub struct App {
    board: Board,
    score: Score,
    status: GameStatus,
    history: Vec<(Board, u64)>,
    win_acknowledged: bool,
    running: bool,
    persistence: Persistence,
}

impl App {
    pub fn new(persistence: Persistence) -> Result<Self> {
        let data = persistence.load()?;
        let mut app = Self {
            board: Board::default(),
            score: Score::default(),
            status: GameStatus::Playing,
            history: Vec::new(),
            win_acknowledged: false,
            running: true,
            persistence,
        };
        match data {
            Some(data) => app.restore(data),
            None => app.start_new_game(),
        }
        app.persist()?;
        Ok(app)
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn score(&self) -> Score {
        self.score
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    fn restore(&mut self, data: SaveData) {
        let saved_best = data.game.as_ref().map_or(0, |game| game.score);
        self.score = Score::with_best(data.best.max(saved_best));
        match data.game {
            Some(game) => {
                self.board = Board::from_cells(game.cells);
                self.score.set_current(game.score);
                self.history.clear();
                self.win_acknowledged = self.board.has_won();
                self.status = if can_move(&self.board) {
                    GameStatus::Playing
                } else {
                    GameStatus::GameOver
                };
            }
            None => self.start_new_game(),
        }
    }

    fn start_new_game(&mut self) {
        self.board = Board::default();
        for _ in 0..INITIAL_TILE_COUNT {
            self.board.spawn_tile();
        }
        self.score.reset();
        self.history.clear();
        self.status = GameStatus::Playing;
        self.win_acknowledged = false;
    }

    fn persist(&self) -> Result<()> {
        let data = SaveData::from_game(self.score.best(), &self.board, self.score.current());
        self.persistence.save(&data)
    }

    pub fn handle_action(&mut self, action: Action) -> Result<()> {
        match action {
            Action::Move(direction) => {
                if self.status != GameStatus::Playing {
                    return Ok(());
                }
                let previous_board = self.board.clone();
                let Some(points) = move_board(&mut self.board, direction) else {
                    return Ok(());
                };
                self.history.push((previous_board, self.score.current()));
                self.score.add(points);
                self.board.spawn_tile();
                self.update_status();
                self.persist()?;
            }
            Action::Restart => {
                self.start_new_game();
                self.persist()?;
            }
            Action::Undo => {
                if self.undo() {
                    self.persist()?;
                }
            }
            Action::Pause => self.toggle_pause(),
            Action::Quit => {
                self.running = false;
                self.persist()?;
            }
            Action::Continue => self.continue_after_win(),
        }
        Ok(())
    }

    fn update_status(&mut self) {
        if !self.win_acknowledged && self.board.has_won() {
            self.status = GameStatus::Won;
        } else if !can_move(&self.board) {
            self.status = GameStatus::GameOver;
        }
    }

    fn continue_after_win(&mut self) {
        if self.status != GameStatus::Won {
            return;
        }
        self.win_acknowledged = true;
        self.status = GameStatus::Playing;
        if !can_move(&self.board) {
            self.status = GameStatus::GameOver;
        }
    }

    fn toggle_pause(&mut self) {
        match self.status {
            GameStatus::Playing => self.status = GameStatus::Paused,
            GameStatus::Paused => self.status = GameStatus::Playing,
            _ => {}
        }
    }

    /// Restores the board and score from the last saved move.
    /// Returns true when a move was undone.
    fn undo(&mut self) -> bool {
        if self.status == GameStatus::Paused {
            return false;
        }
        let Some((board, current_score)) = self.history.pop() else {
            return false;
        };
        self.board = board;
        self.score.set_current(current_score);
        self.status = GameStatus::Playing;
        self.win_acknowledged = self.board.has_won();
        true
    }

    pub fn status_text(&self) -> &'static str {
        match self.status {
            GameStatus::Playing => "Use WASD or arrow keys to move.",
            GameStatus::Paused => "Paused. Press P to resume.",
            GameStatus::Won => "You reached 2048! Press Enter to continue, R to restart.",
            GameStatus::GameOver => "Game over! Press R to restart or U to undo.",
        }
    }

    fn draw(&self, frame: &mut ratatui::Frame) {
        let [header_area, board_area, footer_area] = app_layout(frame.area());
        render_header(frame, header_area, self.score.current(), self.score.best());
        render_board(frame, board_area, &self.board);
        render_footer(frame, footer_area, self.status_text());
    }

    pub fn run(mut self) -> Result<()> {
        let mut guard = TerminalGuard::new()?;
        guard
            .terminal()
            .clear()
            .context("failed to clear terminal")?;
        guard
            .terminal()
            .hide_cursor()
            .context("failed to hide cursor")?;

        let mut dirty = true;
        while self.running {
            if dirty {
                guard
                    .terminal()
                    .draw(|frame| self.draw(frame))
                    .context("failed to draw frame")?;
                dirty = false;
            }

            if event::poll(Duration::from_millis(POLL_TIMEOUT_MS))
                .context("failed to poll events")?
            {
                match event::read().context("failed to read event")? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        if let Some(action) = handle_event(key) {
                            self.handle_action(action)?;
                            dirty = true;
                        }
                    }
                    Event::Resize(_, _) => dirty = true,
                    _ => {}
                }
            }
        }

        Ok(())
    }
}

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn new() -> Result<Self> {
        enable_raw_mode().context("failed to enable raw mode")?;

        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err).context("failed to enter alternate screen");
        }

        let backend = CrosstermBackend::new(stdout);
        match Terminal::new(backend) {
            Ok(terminal) => Ok(Self { terminal }),
            Err(err) => {
                let _ = disable_raw_mode();
                let _ = execute!(io::stdout(), LeaveAlternateScreen);
                Err(err).context("failed to create terminal")
            }
        }
    }

    fn terminal(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}
