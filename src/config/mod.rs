use serde::Deserialize;
use std::collections::HashMap;

const BOARD_CONFIG: &str = include_str!("board.toml");
const CONTROL_CONFIG: &str = include_str!("control.toml");

#[derive(Clone, Deserialize)]
pub(crate) struct BoardConfig {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) overflow_height: usize,
    pub(crate) next_visible_count: usize,
    pub(crate) lock_down_turns: u8,
}

impl Default for BoardConfig {
    fn default() -> Self {
        load_board_config()
    }
}

#[derive(Deserialize)]
struct BoardConfigFile {
    board: BoardConfig,
}

pub(crate) fn load_board_config() -> BoardConfig {
    toml::from_str::<BoardConfigFile>(BOARD_CONFIG)
        .expect("src/config/board.toml must be valid")
        .board
}

#[derive(Clone, Deserialize)]
pub(crate) struct ControlConfig {
    #[serde(default = "default_active_profile")]
    active_profile: String,
    #[serde(default)]
    controls: HashMap<String, ControlProfile>,
}

impl ControlConfig {
    pub(crate) fn command_from_input(&self, input: &str) -> PlayerCommand {
        let Some(profile) = self.active_profile() else {
            return PlayerCommand::None;
        };
        profile.command_from_input(input)
    }

    pub(crate) fn prompt(&self) -> String {
        let Some(profile) = self.active_profile() else {
            return "command > ".to_string();
        };

        format!(
            "command [{}:{} {}:{} {}:{} {}:{} {}:{} {}:{} {}:{} {}:{} {}:{}] > ",
            profile.first_alias(&profile.move_left).as_str(),
            "left",
            profile.first_alias(&profile.move_right).as_str(),
            "right",
            profile.first_alias(&profile.soft_drop).as_str(),
            "down",
            profile.first_alias(&profile.rotate_cw).as_str(),
            "rot",
            profile.first_alias(&profile.rotate_ccw).as_str(),
            "ccw",
            profile.first_alias(&profile.rotate_180).as_str(),
            "180",
            profile.first_alias(&profile.hold).as_str(),
            "hold",
            profile.first_alias(&profile.hard_drop).as_str(),
            "drop",
            profile.first_alias(&profile.quit).as_str(),
            "quit",
        )
    }

    fn active_profile(&self) -> Option<&ControlProfile> {
        self.controls.get(&self.active_profile)
    }
}

#[derive(Clone, Deserialize)]
struct ControlProfile {
    #[serde(default)]
    move_left: Vec<String>,
    #[serde(default)]
    move_right: Vec<String>,
    #[serde(default)]
    soft_drop: Vec<String>,
    #[serde(default)]
    hard_drop: Vec<String>,
    #[serde(default)]
    rotate_ccw: Vec<String>,
    #[serde(default)]
    rotate_cw: Vec<String>,
    #[serde(default)]
    rotate_180: Vec<String>,
    #[serde(default)]
    hold: Vec<String>,
    #[serde(default)]
    tick: Vec<String>,
    #[serde(default)]
    quit: Vec<String>,
}

impl ControlProfile {
    fn command_from_input(&self, input: &str) -> PlayerCommand {
        let raw = input.trim_end_matches(['\r', '\n']);
        let trimmed = raw.trim();

        if matches_alias(&self.move_left, raw, trimmed) {
            PlayerCommand::Left
        } else if matches_alias(&self.move_right, raw, trimmed) {
            PlayerCommand::Right
        } else if matches_alias(&self.soft_drop, raw, trimmed) {
            PlayerCommand::SoftDrop
        } else if matches_alias(&self.hard_drop, raw, trimmed) {
            PlayerCommand::HardDrop
        } else if matches_alias(&self.rotate_ccw, raw, trimmed) {
            PlayerCommand::RotateCcw
        } else if matches_alias(&self.rotate_cw, raw, trimmed) {
            PlayerCommand::RotateCw
        } else if matches_alias(&self.rotate_180, raw, trimmed) {
            PlayerCommand::RotateHalf
        } else if matches_alias(&self.hold, raw, trimmed) {
            PlayerCommand::Hold
        } else if matches_alias(&self.tick, raw, trimmed) {
            PlayerCommand::Tick
        } else if matches_alias(&self.quit, raw, trimmed) {
            PlayerCommand::Quit
        } else {
            PlayerCommand::None
        }
    }

    fn first_alias(&self, aliases: &[String]) -> String {
        let Some(alias) = aliases.first() else {
            return "-".to_string();
        };
        if alias == " " {
            "space".to_string()
        } else if alias.is_empty() {
            "enter".to_string()
        } else {
            alias.to_string()
        }
    }
}

fn default_active_profile() -> String {
    "cui".to_string()
}

fn matches_alias(aliases: &[String], raw: &str, trimmed: &str) -> bool {
    aliases.iter().any(|alias| {
        if alias.is_empty() {
            trimmed.is_empty()
        } else if alias.trim().is_empty() {
            raw == alias
        } else {
            alias.eq_ignore_ascii_case(trimmed)
        }
    })
}

pub(crate) fn load_control_config() -> ControlConfig {
    toml::from_str(CONTROL_CONFIG).expect("src/config/control.toml must be valid")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlayerCommand {
    None,
    Tick,
    Left,
    Right,
    SoftDrop,
    RotateCw,
    RotateCcw,
    RotateHalf,
    Hold,
    HardDrop,
    Quit,
}
