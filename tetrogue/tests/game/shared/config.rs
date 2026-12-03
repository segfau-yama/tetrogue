use bevy::input::keyboard::KeyCode;
use std::time::Duration;
use tetrogue::game::shared::config::{BoardConfig, ControlConfig, HandlingConfig};

#[test]
fn board_config_は盤面の初期値と重力を読む() {
    let config = BoardConfig::load();
    assert_eq!(config.width, 10);
    assert_eq!(config.visible_rows, 20);
    assert_eq!(config.hidden_rows, 20);
    assert!(config.gravity_seconds > 0.0);
}

#[test]
fn control_config_は複数のキーを割り当てられる() {
    let config = ControlConfig::load();
    assert_eq!(config.hard_drop, vec![KeyCode::KeyW, KeyCode::Space]);
    assert_eq!(config.quit, vec![KeyCode::Escape]);
    assert!(!config.shift_left.is_empty() && !config.rotate_cw.is_empty());
}

#[test]
fn handling_config_は時間をミリ秒から変える() {
    let config = HandlingConfig::load();
    assert_eq!(config.das(), Duration::from_millis(config.das_ms.into()));
    assert_eq!(config.arr(), Duration::from_millis(config.arr_ms.into()));
    assert_eq!(config.dcd(), Duration::from_millis(config.dcd_ms.into()));
    assert!(config.sdf >= 0.0);
}

#[test]
fn control_config_はメニューのキーを持ち_決定にハードドロップのキーを使わない() {
    let config = ControlConfig::load();
    assert!(!config.menu_up.is_empty() && !config.menu_down.is_empty());
    assert_eq!(config.menu_confirm, vec![KeyCode::Enter]);
    assert!(
        config
            .menu_confirm
            .iter()
            .all(|key| !config.hard_drop.contains(key))
    );
}
