use crate::fixtures::{
    activate_debuff, app, clear_debuffs, frame, go, grant_all, moving, set_next_count, set_run,
    tap, title_app,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::next::component::{HideNext, NextPanel, Queued};
use tetrogue::game::next::system::debuff_define_system;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::component::{ActiveDebuff, Debuff};
use tetrogue::game::shared::layout::Z_BLOCK;
use tetrogue::game::shared::schedule::AppState;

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

// ボスのデバフ(Next 隠し)

#[test]
fn next隠しのデバフの定義がある() {
    let mut app = app();
    let world = app.world_mut();
    let mut definitions =
        world.query_filtered::<(), (With<HideNext>, With<Debuff>, Without<ActiveDebuff>)>();
    assert_eq!(definitions.iter(world).count(), 1);
}

#[test]
fn next隠しが発動していると_表示数があっても枠とミノが見えず_内部の待ち行列は動き続ける() {
    let mut app = app();
    set_next_count(&mut app, 3);
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Inherited));

    activate_debuff(&mut app, "hide_next");
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Hidden));
    assert!(nexts(&mut app).iter().all(|(_, shown)| !shown));

    // 変化がないフレームでは再描画しない。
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

    // ハードドロップしても次のミノが正常に出て、待ち行列は隠れたまま。
    tap(&mut app, KeyCode::Space);
    let _ = moving(&mut app);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Hidden));
    assert!(nexts(&mut app).iter().all(|(_, shown)| !shown));
}

#[test]
fn next隠しが発動したボス戦に入ると_最初から枠もミノも隠れている() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = title_app();
    clear_debuffs(&mut app);
    app.world_mut()
        .run_system_once(debuff_define_system)
        .expect("debuff_define_system が走る");
    app.world_mut().flush();
    go(&mut app, AppState::Battle);
    grant_all(&mut app, &[("next", 3)]);
    set_run(
        &mut app,
        (1..10).fold(Run::default(), |run, _| run.won(0, 0)),
    );
    go(&mut app, AppState::Battle);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Hidden));
    assert!(nexts(&mut app).iter().all(|(_, shown)| !shown));
}

#[test]
fn next隠しは定義があるだけでは効かない() {
    let mut app = app();
    set_next_count(&mut app, 3);
    frame(&mut app, 16, &[], &[]);
    assert!(panels(&mut app).iter().all(|v| *v == Visibility::Inherited));
    assert_eq!(
        nexts(&mut app).iter().filter(|(_, shown)| *shown).count(),
        3
    );
}
