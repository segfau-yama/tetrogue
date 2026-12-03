use crate::fixtures::{app, frame, held, moving_entity, tap};
use crate::hold::system::hold_app;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::core::models::mino::Mino;
use tetrogue::game::hold::component::HoldPanel;
use tetrogue::game::shared::layout::{CELL, MINI_CELL, Z_ACTIVE, Z_BLOCK, cell_center};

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
    // 地と見出しの2つ。
    assert_eq!(panels(&mut app), 2);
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
    let board = crate::fixtures::board_of(&mut app);
    assert!(
        transform.translation.x
            < cell_center(
                &board,
                tetrogue::game::core::models::mino::Index { i: 20, j: 0 }
            )
            .x
    );
}

#[test]
fn 出現位置から動かさずにホールドして戻すと_操作中の位置と大きさに戻る() {
    let mut app = hold_app();
    let first = moving_entity(&mut app);
    let first_mino = *app.world().get::<Mino>(first).unwrap();
    tap(&mut app, KeyCode::KeyC);
    // 次のミノを固定して、もう一度ホールドする(最初のミノが戻る)。
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(moving_entity(&mut app), first);
    let board = crate::fixtures::board_of(&mut app);
    let transform = transform_of(&app, first);
    assert_eq!(
        transform.translation,
        cell_center(&board, first_mino.index()).extend(Z_ACTIVE)
    );
    assert_eq!(transform.scale, Vec3::ONE);
    // 入れ替わりで、ホールドの枠に出るミノも変わる。
    assert!(held(&mut app).is_some());
}
