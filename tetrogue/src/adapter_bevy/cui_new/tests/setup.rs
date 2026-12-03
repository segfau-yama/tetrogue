use super::fixtures::{board, config, spawned};
use crate::adapter_bevy::core::models::mino::{MinoKind, MinoState};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGravity, CuiHold, CuiMino, CuiNext, CuiScoreBoard, CuiShift, CuiSoftDrop,
};
use crate::adapter_bevy::cui_new::systems::setup_system;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn setup_system_spawns_player_components() {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_system).unwrap();
    let mut query = world.query::<(
        &CuiBoard,
        &CuiMino,
        &CuiNext,
        &CuiHold,
        &CuiGravity,
        &CuiShift,
        &CuiSoftDrop,
        &CuiScoreBoard,
    )>();
    let (board, mino, next, hold, gravity, shift, soft_drop, score_board) =
        query.single(&world).unwrap();
    assert_eq!(board.0, self::board());
    // 7個を補充して1個出したので、残りは6個。
    assert_eq!(next.0.len(), MinoKind::ALL.len() - 1);
    // 出現位置で、ロックダウンは始まったばかり(回数 16、タイマー 0.5 秒)。
    assert_eq!(mino.0, spawned(mino.0.kind()));
    assert!(next.0.iter().all(|waiting| waiting.kind() != mino.0.kind()));
    // 残りの Next は、先頭から順にカウントが振られている。
    assert_eq!(
        next.0
            .iter()
            .map(|waiting| waiting.state())
            .collect::<Vec<_>>(),
        (0..6)
            .map(|count| MinoState::Next { count })
            .collect::<Vec<_>>()
    );
    assert_eq!(*hold, CuiHold::default());
    assert_eq!(*score_board, CuiScoreBoard::default());
    assert_eq!(gravity.0.mode(), TimerMode::Repeating);
    assert_eq!(gravity.0.duration(), Duration::from_secs(1));
    assert_eq!(*shift, CuiShift::default());
    assert_eq!(*soft_drop, CuiSoftDrop::default());
}
