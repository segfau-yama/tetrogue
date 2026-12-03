use crate::adapter_bevy::cui_new::config::{BoardConfig, ControlConfig, HandlingConfig};
use bevy::input::keyboard::KeyCode;
use std::time::Duration;

#[test]
fn board_toml_can_be_loaded() {
    let config = BoardConfig::load();
    assert_eq!(
        (config.width, config.visible_rows, config.hidden_rows),
        (10, 20, 20)
    );
    assert_eq!(config.next_visible_count, 5);
}

#[test]
fn control_toml_can_be_loaded() {
    let config = ControlConfig::load();
    assert_eq!(config.hard_drop, [KeyCode::KeyW, KeyCode::Space]);
    assert_eq!(config.quit, [KeyCode::Escape]);
}

#[test]
fn handling_toml_can_be_loaded() {
    let config = HandlingConfig::load();
    assert_eq!(
        (config.das_ms, config.arr_ms, config.dcd_ms, config.sdf),
        (150, 30, 0, 20.0)
    );
}

#[test]
fn handling_converts_to_duration() {
    let config = HandlingConfig::load();
    assert_eq!(config.das(), Duration::from_millis(150));
    assert_eq!(config.arr(), Duration::from_millis(30));
    assert_eq!(config.dcd(), Duration::ZERO);
}
