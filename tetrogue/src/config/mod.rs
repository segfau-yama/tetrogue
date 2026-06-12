use bevy::prelude::KeyCode;
use controller_plugin::{Control, Controller};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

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
struct ControlConfig {
    das: f32,
    arr: f32,
    dcd: f32,
    move_left: Vec<KeyCode>,
    move_right: Vec<KeyCode>,
    soft_drop: Vec<KeyCode>,
    hard_drop: Vec<KeyCode>,
    rotate_ccw: Vec<KeyCode>,
    rotate_cw: Vec<KeyCode>,
    rotate_180: Vec<KeyCode>,
    hold: Vec<KeyCode>,
    quit: Vec<KeyCode>,
}

#[derive(Deserialize)]
struct ControlConfigFile {
    active_profile: String,
    controls: HashMap<String, ControlConfig>,
}

pub(crate) fn load_controller_config() -> Controller {
    parse_control_config(CONTROL_CONFIG, "src/config/control.toml")
}

fn parse_control_config(config: &str, source: &str) -> Controller {
    let config_file = toml::from_str::<ControlConfigFile>(config)
        .unwrap_or_else(|error| panic!("{source} must be valid: {error}"));

    let config = config_file
        .controls
        .get(&config_file.active_profile)
        .unwrap_or_else(|| {
            panic!(
                "{source} active_profile {:?} must exist under [controls]",
                config_file.active_profile
            )
        })
        .clone();

    let das = Duration::from_secs_f32(config.das);
    let arr = Duration::from_secs_f32(config.arr);
    let dcd = Duration::from_secs_f32(config.dcd);

    Controller {
        left: Control::new(config.move_left, das, arr, dcd),
        right: Control::new(config.move_right, das, arr, dcd),
        soft_drop: Control::new(config.soft_drop, das, arr, dcd),
        hard_drop: Control::new(config.hard_drop, das, arr, dcd),
        rotate_cw: Control::new(config.rotate_cw, das, arr, dcd),
        rotate_ccw: Control::new(config.rotate_ccw, das, arr, dcd),
        rotate_half: Control::new(config.rotate_180, das, arr, dcd),
        hold: Control::new(config.hold, das, arr, dcd),
        quit: Control::new(config.quit, das, arr, dcd),
    }
}
