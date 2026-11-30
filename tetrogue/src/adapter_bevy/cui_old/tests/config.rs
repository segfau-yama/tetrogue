use crate::adapter_bevy::cui_old::config::{BoardConfig, ControlConfig};
use bevy::input::keyboard::KeyCode;

#[test]
fn board_toml_can_be_loaded() {
    let config = BoardConfig::load();
    assert_eq!(
        (config.width, config.visible_rows, config.hidden_rows),
        (10, 20, 2)
    );
    assert_eq!(config.next_visible_count, 5);
}

#[test]
fn control_toml_can_be_loaded() {
    let config = ControlConfig::load();
    assert_eq!(config.hard_drop, [KeyCode::KeyW, KeyCode::Space]);
    assert_eq!(config.quit, [KeyCode::Escape]);
}
