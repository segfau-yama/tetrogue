//! プラグイン全体を、手で進めた時間とキーで動かす。
use crate::fixtures::{app, board_of, frame, is_defeated, locked, moving, next_count, score_of};
use bevy::input::keyboard::KeyCode;
use tetrogue::game::core::models::mino::{Mino, MinoState};

#[test]
fn 起動すると操作中のミノが出て_盤面は空() {
    let mut app = app();
    let spawned = moving(&mut app);
    assert_eq!(spawned.index().i, 19);
    assert!(
        board_of(&mut app)
            .rows()
            .iter()
            .all(|line| line.iter().all(|c| c.re == 0))
    );
    assert_eq!(score_of(&mut app).score(), 0);
    assert!(!is_defeated(&mut app));
}

#[test]
fn ハードドロップを続けると固定と出現を繰り返し_最後は敗北する() {
    let mut app = app();
    let mut locks = 0;
    for _ in 0..200 {
        if is_defeated(&mut app) {
            break;
        }
        frame(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]);
        locks += locked(&mut app).len();
    }
    assert!(is_defeated(&mut app));
    // 同じ列に積むので、10 個前後で天井に届く。
    assert!((5..=60).contains(&locks), "{locks}");
    assert!(score_of(&mut app).score() > 0);
}

#[test]
fn 敗北のあとは待ち行列も操作も進まない() {
    let mut app = app();
    (0..200).for_each(|_| frame(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]));
    assert!(is_defeated(&mut app));
    let board = board_of(&mut app);
    let score = score_of(&mut app);
    let next = next_count(&mut app);
    (0..10).for_each(|_| frame(&mut app, 1000, &[KeyCode::KeyW], &[KeyCode::KeyW]));
    assert_eq!(board_of(&mut app), board);
    assert_eq!(score_of(&mut app), score);
    assert_eq!(next_count(&mut app), next);
}

#[test]
fn ミノは1つずつしか操作中にならない() {
    let mut app = app();
    (0..30).for_each(|_| {
        frame(&mut app, 300, &[KeyCode::KeyK], &[KeyCode::KeyK]);
        let world = app.world_mut();
        let moving_count = world
            .query::<&Mino>()
            .iter(world)
            .filter(|mino| matches!(mino.state(), MinoState::Move { .. }))
            .count();
        assert!(moving_count <= 1);
    });
}

#[test]
fn 重力で落ち続けると接地して固定され_次のミノが出る() {
    let mut app = app();
    let mut fell = false;
    for _ in 0..200 {
        frame(&mut app, 1000, &[], &[]);
        if !locked(&mut app).is_empty() {
            fell = true;
            break;
        }
    }
    assert!(fell);
    assert_eq!(moving(&mut app).index().i, 19);
}
