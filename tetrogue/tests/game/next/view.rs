use crate::fixtures::{app, frame, set_next_count};
use bevy::prelude::*;
use tetrogue::game::next::component::{NextPanel, Queued};
use tetrogue::game::shared::layout::Z_BLOCK;

fn panels(app: &mut App) -> Vec<Visibility> {
    let world = app.world_mut();
    world
        .query_filtered::<&Visibility, With<NextPanel>>()
        .iter(world)
        .copied()
        .collect()
}

/// 待ち行列(`Queued`)のミノの `(順番, 表示されているか)`。
fn nexts(app: &mut App) -> Vec<(u32, bool)> {
    let world = app.world_mut();
    world
        .query::<(&Queued, &Visibility)>()
        .iter(world)
        .map(|(queued, visibility)| (queued.count(), *visibility != Visibility::Hidden))
        .collect()
}

#[test]
fn 古典ルールでは_next_の枠もミノも見えない() {
    let mut app = app();
    frame(&mut app, 16, &[], &[]);
    let panels = panels(&mut app);
    assert_eq!(panels.len(), 1);
    assert!(panels.iter().all(|v| *v == Visibility::Hidden));
    let nexts = nexts(&mut app);
    assert!(!nexts.is_empty());
    assert!(nexts.iter().all(|(_, shown)| !shown));
}

#[test]
fn 表示数を増やすと枠と手前の_next_が見える() {
    let mut app = app();
    set_next_count(&mut app, 3);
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
            .all(|(_, shown)| !*shown)
    );
}

#[test]
fn 表示数を戦闘中に変えると全_queued_の表示が追従し_変化がないフレームは再描画しない() {
    let mut app = app();
    for count in [3usize, 5, 1, 0] {
        set_next_count(&mut app, count);
        frame(&mut app, 16, &[], &[]);
        let nexts = nexts(&mut app);
        assert!(
            nexts
                .iter()
                .all(|(order, shown)| *shown == ((*order as usize) < count)),
            "count={count}, nexts={nexts:?}"
        );
    }
    // 変化のないフレームでは、待ち行列ミノの `Transform` は再書き込みされない。
    let ticks_before = {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, Ref<Transform>), With<Queued>>()
            .iter(world)
            .map(|(entity, transform)| (entity, transform.last_changed()))
            .collect::<Vec<_>>()
    };
    frame(&mut app, 16, &[], &[]);
    let ticks_after = {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, Ref<Transform>), With<Queued>>()
            .iter(world)
            .map(|(entity, transform)| (entity, transform.last_changed()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ticks_after, ticks_before);
}

#[test]
fn 表示数を戻すとまた見えなくなる() {
    let mut app = app();
    set_next_count(&mut app, 5);
    frame(&mut app, 16, &[], &[]);
    set_next_count(&mut app, 0);
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Hidden));
    assert!(nexts(&mut app).iter().all(|(_, shown)| !shown));
}

#[test]
fn next_のミノは小さく並ぶ() {
    let mut app = app();
    set_next_count(&mut app, 3);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let mut placed = world
        .query::<(&Queued, &Transform)>()
        .iter(world)
        .map(|(queued, t)| (queued.count(), *t))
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
