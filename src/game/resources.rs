use crate::config::{BoardConfig, PlayerCommand};
use bevy::prelude::*;

#[derive(Resource)]
pub(crate) struct GameRule {
    pub(crate) board_width: usize,
    pub(crate) board_visible_height: usize,
    pub(crate) board_hidden_height: usize,
    pub(crate) next_visible_count: usize,
    pub(crate) lock_down_turns: u8,
}

impl Default for GameRule {
    fn default() -> Self {
        Self::from(BoardConfig::default())
    }
}

impl From<BoardConfig> for GameRule {
    fn from(config: BoardConfig) -> Self {
        Self {
            board_width: config.width,
            board_visible_height: config.height,
            board_hidden_height: config.overflow_height,
            next_visible_count: config.next_visible_count,
            lock_down_turns: config.lock_down_turns,
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct GameStatus {
    pub(crate) should_exit: bool,
}

#[derive(Resource)]
pub(crate) struct CommandInput {
    pub(crate) command: PlayerCommand,
    pub(crate) advance_tick: bool,
}

impl Default for CommandInput {
    fn default() -> Self {
        Self {
            command: PlayerCommand::None,
            advance_tick: false,
        }
    }
}

impl CommandInput {
    pub(crate) fn set(&mut self, command: PlayerCommand) {
        self.advance_tick = !matches!(command, PlayerCommand::None | PlayerCommand::Quit);
        self.command = command;
    }

    pub(crate) fn clear(&mut self) {
        self.command = PlayerCommand::None;
        self.advance_tick = false;
    }
}
