use crate::fixtures::{
    app, clear_debuffs, frame, go, grant_all, grant_cards, held, moving_entity, player, set_run,
    tap, title_app, win_and_skip,
};
use crate::hold::system::hold_app;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::core::models::mino::Index;
use tetrogue::game::hold::component::HoldPanel;
use tetrogue::game::hold::system::debuff_define_system;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::component::Card;
use tetrogue::game::shared::layout::{CELL, MINI_CELL, Z_ACTIVE, Z_BLOCK, cell_center};
use tetrogue::game::shared::schedule::AppState;

fn panels(app: &mut App) -> usize {
    crate::fixtures::count::<HoldPanel>(app)
}

fn transform_of(app: &App, entity: Entity) -> Transform {
    *app.world().get::<Transform>(entity).unwrap()
}

#[test]
fn ホールドできないルールでは_枠を作らない() {
    let mut app = app();
    assert_eq!(panels(&mut app), 0);
    assert!(
        crate::fixtures::texts(&mut app)
            .iter()
            .all(|text| text != "HOLD")
    );
}

#[test]
fn ホールドできるルールでは_枠と見出しが出る() {
    let mut app = hold_app();
    assert_eq!(panels(&mut app), 1);
    assert!(
        crate::fixtures::texts(&mut app)
            .iter()
            .any(|text| text == "HOLD")
    );
}

#[test]
fn ホールドしたミノは枠の中に小さく出る() {
    let mut app = hold_app();
    let entity = moving_entity(&mut app);
    tap(&mut app, KeyCode::KeyC);
    frame(&mut app, 16, &[], &[]);
    let transform = transform_of(&app, entity);
    assert_eq!(transform.scale.x, MINI_CELL / CELL);
    assert_eq!(transform.translation.z, Z_BLOCK);
    let visibility = *app.world().get::<Visibility>(entity).unwrap();
    assert_eq!(visibility, Visibility::Inherited);
    // 盤面の左に出る。
    let board = crate::fixtures::size_of(&mut app);
    assert!(transform.translation.x < cell_center(&board, Index { i: 20, j: 0 }).x);
}

#[test]
fn 出現位置から動かさずにホールドして戻すと_操作中の位置と大きさに戻る() {
    let mut app = hold_app();
    let first = moving_entity(&mut app);
    let first_index = *app.world().get::<Index>(first).unwrap();
    tap(&mut app, KeyCode::KeyC);
    // 次のミノを固定して、もう一度ホールドする(最初のミノが戻る)。
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(moving_entity(&mut app), first);
    let board = crate::fixtures::size_of(&mut app);
    let transform = transform_of(&app, first);
    assert_eq!(
        transform.translation,
        cell_center(&board, first_index).extend(Z_ACTIVE)
    );
    assert_eq!(transform.scale, Vec3::ONE);
    // 入れ替わりで、ホールドの枠に出るミノも変わる。
    assert!(held(&mut app).is_some());
}

/// ミノの Entity の、子のスプライトの色。
fn block_colors(app: &App, entity: Entity) -> Vec<Color> {
    app.world()
        .get::<Children>(entity)
        .unwrap()
        .iter()
        .map(|child| app.world().get::<Sprite>(child).unwrap().color)
        .collect()
}

#[test]
fn 使用済みのホールドは暗く出て_固定でロックが外れたフレームに元の色に戻る() {
    use tetrogue::game::hold::view::LOCKED_ALPHA;
    let mut app = hold_app();
    let entity = moving_entity(&mut app);
    let color = app
        .world()
        .get::<tetrogue::game::board::component::Display>(entity)
        .unwrap()
        .color();
    // ホールドしたフレームで `HoldLocked` が付き、暗く描かれる。
    tap(&mut app, KeyCode::KeyC);
    assert!(
        block_colors(&app, entity)
            .iter()
            .all(|&shown| shown == color.with_alpha(LOCKED_ALPHA))
    );
    // 次のミノを固定すると、そのフレームで `HoldLocked` が外れて元の色に戻る。
    tap(&mut app, KeyCode::Space);
    assert!(
        block_colors(&app, entity)
            .iter()
            .all(|&shown| shown == color)
    );
    // 次のフレームでも元の色のまま。
    frame(&mut app, 16, &[], &[]);
    assert!(
        block_colors(&app, entity)
            .iter()
            .all(|&shown| shown == color)
    );
}

#[test]
fn ホールドから操作中に戻ったミノは_暗くない() {
    let mut app = hold_app();
    let first = moving_entity(&mut app);
    let color = app
        .world()
        .get::<tetrogue::game::board::component::Display>(first)
        .unwrap()
        .color();
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(moving_entity(&mut app), first);
    assert!(
        block_colors(&app, first)
            .iter()
            .all(|&shown| shown == color)
    );
}

#[test]
fn hold禁止のボス戦では_holdレリックがあっても枠を作らず_次の通常階では戻る() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    app.world_mut()
        .run_system_once(debuff_define_system)
        .expect("debuff_define_system が走る");
    app.world_mut().flush();
    go(&mut app, AppState::Battle);
    grant_all(&mut app, &[("hold", 1)]);
    set_run(
        &mut app,
        (1..10).fold(Run::default(), |run, _| run.won(0, 0)),
    );
    go(&mut app, AppState::Battle);
    // レリック帯の略号("HOLD")はあるが、HOLD の枠(`HoldPanel`)は作られない。
    assert_eq!(panels(&mut app), 0);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(held(&mut app), None);

    // 10階のボスに勝って11階(通常階)へ進むと、HOLD の枠が戻り、ホールドも使える。
    win_and_skip(&mut app, 100);
    assert_eq!(panels(&mut app), 1);
    tap(&mut app, KeyCode::KeyC);
    assert!(held(&mut app).is_some());
}

#[test]
fn hold禁止の代償カードを持つと_holdレリックがあっても通常階で枠を作らない() {
    let mut app = hold_app();
    assert_eq!(panels(&mut app), 1);
    grant_cards(&mut app, &[("tradeoff_block_hold", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(panels(&mut app), 0);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(held(&mut app), None);

    // カードを手放して戦闘を作り直すと、枠が戻る。
    let p = player(&mut app);
    let world = app.world_mut();
    let owned = world
        .query_filtered::<(Entity, &ChildOf), With<Card>>()
        .iter(world)
        .filter(|(_, child_of)| child_of.parent() == p)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in owned {
        world.despawn(entity);
    }
    go(&mut app, AppState::Battle);
    assert_eq!(panels(&mut app), 1);
}
