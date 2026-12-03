use crate::fixtures::{app, frame, set_next_visible};
use bevy::prelude::*;
use tetrogue::game::core::models::mino::{Mino, MinoState};
use tetrogue::game::next::component::NextPanel;
use tetrogue::game::shared::layout::Z_BLOCK;

fn panels(app: &mut App) -> Vec<Visibility> {
    let world = app.world_mut();
    world
        .query_filtered::<&Visibility, With<NextPanel>>()
        .iter(world)
        .copied()
        .collect()
}

/// next 状態のミノの `(順番, 表示されているか)`。
fn nexts(app: &mut App) -> Vec<(u32, bool)> {
    let world = app.world_mut();
    world
        .query::<(&Mino, &Visibility)>()
        .iter(world)
        .filter_map(|(mino, visibility)| match mino.state() {
            MinoState::Next { count } => Some((count, *visibility != Visibility::Hidden)),
            _ => None,
        })
        .collect()
}

#[test]
fn 古典ルールでは_next_の枠もミノも見えない() {
    let mut app = app();
    frame(&mut app, 16, &[], &[]);
    // 地と見出しの2つ。
    let panels = panels(&mut app);
    assert_eq!(panels.len(), 2);
    assert!(panels.iter().all(|v| *v == Visibility::Hidden));
    let nexts = nexts(&mut app);
    assert!(!nexts.is_empty());
    assert!(nexts.iter().all(|(_, shown)| !shown));
}

#[test]
fn 表示数を増やすと枠と手前の_next_が見える() {
    let mut app = app();
    set_next_visible(&mut app, 3);
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Inherited));
    let nexts = nexts(&mut app);
    assert!(
        nexts
            .iter()
            .filter(|(count, _)| *count < 3)
            .all(|(_, shown)| *shown)
    );
    assert!(
        nexts
            .iter()
            .filter(|(count, _)| *count >= 3)
            .all(|(_, shown)| !shown)
    );
}

#[test]
fn 表示数を戻すとまた見えなくなる() {
    let mut app = app();
    set_next_visible(&mut app, 5);
    frame(&mut app, 16, &[], &[]);
    set_next_visible(&mut app, 0);
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Hidden));
    assert!(nexts(&mut app).iter().all(|(_, shown)| !shown));
}

#[test]
fn next_のミノは小さく並ぶ() {
    let mut app = app();
    set_next_visible(&mut app, 3);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let mut placed = world
        .query::<(&Mino, &Transform)>()
        .iter(world)
        .filter_map(|(mino, t)| match mino.state() {
            MinoState::Next { count } => Some((count, *t)),
            _ => None,
        })
        .collect::<Vec<_>>();
    placed.sort_by_key(|(count, _)| *count);
    assert!(
        placed
            .iter()
            .all(|(_, t)| t.scale.x == 0.5 && t.translation.z == Z_BLOCK)
    );
    // 順番が進むほど下に並ぶ。
    assert!(placed[0].1.translation.y > placed[1].1.translation.y);
    assert!(placed[1].1.translation.y > placed[2].1.translation.y);
}
