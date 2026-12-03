use crate::fixtures::{
    app, block, edited, empty_board, frame, is_defeated, moving, remove_moving, set_board,
};
use std::time::Duration;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::Mino;
use tetrogue::game::core::models::score_board::ScoreBoard;
use tetrogue::game::mino::component::{Gravity, LockDown, Shift, SoftDrop};
use tetrogue::game::next::component::NextVisible;
use tetrogue::game::shared::config::BoardConfig;

#[test]
fn プレイヤーの_entity_に盤面とルールの値が付く() {
    let mut app = app();
    let world = app.world_mut();
    let config = BoardConfig::load();
    let (board, score_board, lock_down, next_visible) = world
        .query::<(&Board, &ScoreBoard, &LockDown, &NextVisible)>()
        .single(world)
        .unwrap();
    assert_eq!(board.width(), config.width);
    assert_eq!(board.hidden_rows(), config.hidden_rows);
    assert_eq!(board.rows().len(), config.hidden_rows + config.visible_rows);
    assert_eq!(*score_board, ScoreBoard::default());
    assert_eq!(*lock_down, LockDown::default());
    assert_eq!(lock_down.time, Duration::ZERO);
    assert_eq!(next_visible.count(), 0);
    assert_eq!(world.query::<&Gravity>().iter(world).count(), 1);
    assert_eq!(world.query::<&Shift>().iter(world).count(), 1);
    assert_eq!(world.query::<&SoftDrop>().iter(world).count(), 1);
}

#[test]
fn プレイヤーは1人だけ() {
    let mut app = app();
    (0..3).for_each(|_| frame(&mut app, 16, &[], &[]));
    let world = app.world_mut();
    assert_eq!(world.query::<&Board>().iter(world).count(), 1);
}

#[test]
fn 出たミノが盤面と重なるとブロックアウト() {
    let mut app = app();
    // 出現位置(行 19〜20、列 3〜5)に固定済みのブロックを置いて、次のミノを出す。
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    assert!(!is_defeated(&mut app));
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
}

#[test]
fn 空の盤面に出たミノはブロックアウトではない() {
    let mut app = app();
    set_board(&mut app, empty_board());
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app));
    let _ = moving(&mut app);
}

#[test]
fn 敗北したら操作中のミノは動かない() {
    let mut app = app();
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    let before = moving(&mut app);
    frame(&mut app, 2000, &[bevy::input::keyboard::KeyCode::KeyA], &[]);
    let world = app.world_mut();
    let after = world
        .query::<&Mino>()
        .iter(world)
        .copied()
        .find(|m| m.index() == before.index());
    assert_eq!(after, Some(before));
}
