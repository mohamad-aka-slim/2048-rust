use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::game::board::{Board, BOARD_SIZE};

const SAVE_DIR_NAME: &str = "game_2048";
const SAVE_FILE_NAME: &str = "save.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGame {
    pub cells: [[Option<u32>; BOARD_SIZE]; BOARD_SIZE],
    pub score: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SaveData {
    pub best: u64,
    pub game: Option<SavedGame>,
}

impl SaveData {
    pub fn from_game(best: u64, board: &Board, score: u64) -> Self {
        Self {
            best,
            game: Some(SavedGame {
                cells: board.cells(),
                score,
            }),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Persistence {
    path: PathBuf,
}

impl Default for Persistence {
    fn default() -> Self {
        Self::new()
    }
}

impl Persistence {
    pub fn new() -> Self {
        Self {
            path: default_save_path(),
        }
    }

    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Option<SaveData>> {
        match fs::read_to_string(&self.path) {
            Ok(contents) => {
                let data = serde_json::from_str(&contents).with_context(|| {
                    format!("failed to parse save file {}", self.path.display())
                })?;
                Ok(Some(data))
            }
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err)
                .with_context(|| format!("failed to read save file {}", self.path.display())),
        }
    }

    pub fn save(&self, data: &SaveData) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create save directory {}", parent.display())
                })?;
            }
        }
        let json = serde_json::to_string_pretty(data).context("failed to serialize save data")?;
        fs::write(&self.path, json)
            .with_context(|| format!("failed to write save file {}", self.path.display()))
    }
}

fn default_save_path() -> PathBuf {
    if let Some(dir) = env::var_os("APPDATA") {
        return PathBuf::from(dir).join(SAVE_DIR_NAME).join(SAVE_FILE_NAME);
    }
    if let Some(dir) = env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join(SAVE_DIR_NAME).join(SAVE_FILE_NAME);
    }
    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join(SAVE_DIR_NAME)
            .join(SAVE_FILE_NAME);
    }
    PathBuf::from(SAVE_FILE_NAME)
}
