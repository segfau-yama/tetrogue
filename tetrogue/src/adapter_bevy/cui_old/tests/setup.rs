use super::fixtures::{board, config, spawned};
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::MinoKind;
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiGravity, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_old::systems::setup_system;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn setup_system_spawns_player_components() {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_system).unwrap();
    let mut query = world.query::<(&CuiBoard, &CuiMino, &CuiNext, &CuiHold, &CuiGravity)>();
    let (board, mino, next, hold, gravity) = query.single(&world).unwrap();
    assert_eq!(board.0, self::board());
    // 7個を補充して1個出したので、残りは6個。
    assert_eq!(next.0.0.len(), MinoKind::ALL.len() - 1);
    assert_eq!(mino.0, spawned(mino.0.kind));
    assert!(!next.0.0.contains(&mino.0.kind));
    assert_eq!(hold.0, Hold::default());
    assert_eq!(gravity.0.mode(), TimerMode::Repeating);
    assert_eq!(gravity.0.duration(), Duration::from_secs(1));
}
