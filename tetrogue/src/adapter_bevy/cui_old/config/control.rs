use bevy::input::keyboard::KeyCode;
use bevy::prelude::Resource;
use serde::Deserialize;

/// キー割り当て。1つの操作に複数のキーを割り当てられる。
#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlConfig {
    pub shift_left: Vec<KeyCode>,
    pub shift_right: Vec<KeyCode>,
    pub soft_drop: Vec<KeyCode>,
    pub hard_drop: Vec<KeyCode>,
    pub rotate_ccw: Vec<KeyCode>,
    pub rotate_cw: Vec<KeyCode>,
    pub rotate_half: Vec<KeyCode>,
    pub hold: Vec<KeyCode>,
    pub quit: Vec<KeyCode>,
}

impl ControlConfig {
    /// `control.toml` を読み込む。形式が正しくなければ panic する。
    pub fn load() -> Self {
        toml::from_str(include_str!("control.toml")).expect("control.toml の形式が正しくない")
    }
}
