use bevy::input::keyboard::KeyCode;
use std::time::Duration;
use tetrogue::game::shared::config::{
    BattleConfig, BoardConfig, ControlConfig, EnemyConfig, HandlingConfig,
};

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

#[test]
fn enemy_config_は敵の能力値の係数を読む() {
    let config = EnemyConfig::load();
    assert_eq!(config.base_hp, 1000);
    assert_eq!(config.hp_per_floor, 300);
    assert_eq!(config.hp_per_floor_squared, 20);
    assert_eq!(config.boss_hp_percent, 300);
    assert_eq!(config.base_interval_ms, 12_000);
    assert_eq!(config.interval_step_ms, 300);
    assert_eq!(config.min_interval_ms, 3_000);
    assert_eq!(config.boss_interval_percent, 70);
    assert_eq!(config.floors_per_extra_line, 3);
    assert_eq!(config.boss_extra_lines, 1);
    assert_eq!(config.delay_ms, 6_000);
    assert_eq!(config.boss_delay_ms, 4_000);
}

#[test]
fn battle_config_は相殺の基準を読む() {
    assert_eq!(BattleConfig::load().points_per_line, 200);
}
