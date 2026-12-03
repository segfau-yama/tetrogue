use bevy::input::keyboard::KeyCode;
use tetrogue::adapter_bevy::core::config::ControlConfig;

#[test]
fn control_toml_can_be_loaded() {
    let config = ControlConfig::load();
    assert_eq!(config.hard_drop, [KeyCode::KeyW, KeyCode::Space]);
    assert_eq!(config.quit, [KeyCode::Escape]);
}
