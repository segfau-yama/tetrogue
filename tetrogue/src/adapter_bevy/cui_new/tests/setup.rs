use super::fixtures::{board, config, spawned};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::cui_new::models::{CuiGravity, CuiShift, CuiSoftDrop, Display};
use crate::adapter_bevy::cui_new::systems::setup_system;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn setup_system_spawns_player_and_mino_entities() {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_system).unwrap();
    let mut player = world.query::<(&Board, &ScoreBoard, &CuiGravity, &CuiShift, &CuiSoftDrop)>();
    let (board, score_board, gravity, shift, soft_drop) = player.single(&world).unwrap();
    assert_eq!(*board, self::board());
    assert_eq!(*score_board, ScoreBoard::default());
    assert_eq!(gravity.0.mode(), TimerMode::Repeating);
    assert_eq!(gravity.0.duration(), Duration::from_secs(1));
    assert_eq!(*shift, CuiShift::default());
    assert_eq!(*soft_drop, CuiSoftDrop::default());
    // ミノの Entity は、`Mino` と、その種類の `Display` を持つ。
    let minos = world
        .query::<(&Mino, &Display)>()
        .iter(&world)
        .map(|(mino, display)| (*mino, *display))
        .collect::<Vec<_>>();
    assert!(
        minos
            .iter()
            .all(|(mino, display)| *display == Display::from(mino.kind()))
    );
    // 7個を補充して1個出したので、操作中が1個、next が6個。
    let moving = minos
        .iter()
        .filter(|(mino, _)| matches!(mino.state(), MinoState::Move { .. }))
        .map(|(mino, _)| *mino)
        .collect::<Vec<_>>();
    assert_eq!(minos.len(), MinoKind::ALL.len());
    // 出現位置で、ロックダウンは始まったばかり(回数 16、タイマー 0.5 秒)。
    assert_eq!(moving, [spawned(moving[0].kind())]);
    // 残りの Next は、先頭から順にカウントが振られている。
    let mut counts = minos
        .iter()
        .filter_map(|(mino, _)| match mino.state() {
            MinoState::Next { count } => Some(count),
            _ => None,
        })
        .collect::<Vec<_>>();
    counts.sort();
    assert_eq!(counts, (0..6).collect::<Vec<_>>());
    assert!(
        minos
            .iter()
            .filter(|(mino, _)| matches!(mino.state(), MinoState::Next { .. }))
            .all(|(mino, _)| mino.kind() != moving[0].kind())
    );
}
