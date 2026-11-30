use super::fixtures::{board, config, spawned};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGravity, GuiHold, GuiLockDown, GuiMino, GuiNext, GuiRotationRule, GuiShift,
    GuiSoftDrop,
};
use crate::adapter_bevy::gui::systems::setup_system;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn setup_system_spawns_player_components() {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_system).unwrap();
    let mut query = world.query::<(
        &GuiBoard,
        &GuiMino,
        &GuiNext,
        &GuiHold,
        &GuiGravity,
        &GuiShift,
        &GuiSoftDrop,
        &GuiLockDown,
    )>();
    let (board, mino, next, hold, gravity, shift, soft_drop, lock_down) =
        query.single(&world).unwrap();
    assert_eq!(board.0, self::board());
    // 7個を補充して1個出したので、残りは6個。
    assert_eq!(next.0.0.len(), MinoKind::ALL.len() - 1);
    assert_eq!(mino.0, spawned(mino.0.kind));
    assert!(!next.0.0.contains(&mino.0.kind));
    assert_eq!(hold.0, Hold::default());
    assert_eq!(gravity.0.mode(), TimerMode::Repeating);
    assert_eq!(gravity.0.duration(), Duration::from_secs(1));
    assert_eq!(*shift, GuiShift::default());
    assert_eq!(*soft_drop, GuiSoftDrop::default());
    // タイマーなし、残りは上限、最も低い行は出現したミノの行。
    assert_eq!(*lock_down, GuiLockDown::new(mino.lowest_row(), 15));
}

#[test]
fn setup_system_attaches_configured_rotation_rule() {
    for rule in [GuiRotationRule::Normal, GuiRotationRule::Super] {
        let mut world = World::new();
        world.insert_resource(BoardConfig {
            rotation_rule: rule,
            ..config()
        });
        world.run_system_once(setup_system).unwrap();
        let attached = world.query::<&GuiRotationRule>().single(&world).unwrap();
        assert_eq!(*attached, rule);
    }
}
