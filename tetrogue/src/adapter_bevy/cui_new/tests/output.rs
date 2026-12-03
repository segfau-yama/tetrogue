use super::fixtures::{held, mino_at, next as next_minos};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_new::systems::{changed, screen};
use crate::tetris_core::models::mino::MinoModel;
use num_complex::Complex;
use std::time::Duration;

fn board(width: usize, visible_rows: usize, hidden_rows: usize) -> CuiBoard {
    CuiBoard(Board::new(width, visible_rows, hidden_rows))
}

fn mino(kind: MinoKind, i: i32, j: i32) -> CuiMino {
    CuiMino(mino_at(kind, i, j))
}

fn next(kinds: &[MinoKind]) -> CuiNext {
    CuiNext(next_minos(kinds))
}

fn hold(kind: Option<MinoKind>) -> CuiHold {
    CuiHold(kind.map(|kind| held(kind, false)).into_iter().collect())
}

#[test]
fn screen_shows_basic_layout() {
    let text = screen(
        &board(4, 2, 0),
        &mino(MinoKind::O, 0, -1),
        &next(&[MinoKind::I, MinoKind::O, MinoKind::T]),
        &hold(None),
        3,
        false,
    );
    assert_eq!(
        text,
        "Hold: -\nNext: I O T\n+---------+\n| O O . . |\n| O O . . |\n+---------+\n"
    );
}

#[test]
fn screen_shows_hold_and_limits_next() {
    let text = screen(
        &board(4, 2, 0),
        &mino(MinoKind::O, 0, -1),
        &next(&[MinoKind::I, MinoKind::O, MinoKind::T]),
        &hold(Some(MinoKind::S)),
        2,
        false,
    );
    assert!(text.starts_with("Hold: S\nNext: I O\n+"));
}

#[test]
fn screen_overlays_mino_on_locked_blocks() {
    let locked = CuiBoard(Board::from_rows(
        vec![
            vec![Complex::ZERO; 4],
            vec![Complex::new(MinoKind::I.id(), 0); 3]
                .into_iter()
                .chain([Complex::ZERO])
                .collect(),
        ],
        0,
    ));
    let text = screen(
        &locked,
        &mino(MinoKind::O, 0, 0),
        &next(&[]),
        &hold(None),
        3,
        false,
    );
    assert_eq!(
        text,
        "Hold: -\nNext: \n+---------+\n| . O O . |\n| I O O . |\n+---------+\n"
    );
}

#[test]
fn screen_omits_hidden_rows() {
    let text = screen(
        &board(4, 1, 1),
        &mino(MinoKind::O, 0, -1),
        &next(&[]),
        &hold(None),
        3,
        false,
    );
    assert_eq!(
        text,
        "Hold: -\nNext: \n+---------+\n| O O . . |\n+---------+\n"
    );
}

#[test]
fn screen_shows_game_over_only_when_over() {
    let args = (
        board(4, 1, 0),
        mino(MinoKind::O, 0, -1),
        next(&[]),
        hold(None),
    );
    let over = screen(&args.0, &args.1, &args.2, &args.3, 3, true);
    let playing = screen(&args.0, &args.1, &args.2, &args.3, 3, false);
    assert!(over.ends_with("+---------+\nGAME OVER\n"));
    assert!(!playing.contains("GAME OVER"));
}

#[test]
fn screen_is_output_only_when_the_text_changes() {
    let mut last = None;
    assert!(changed(&mut last, "a"));
    // 同じ画面は、出力し直さない(接地中の、ロックダウンのタイマーだけの変化)。
    assert!(!changed(&mut last, "a"));
    assert!(changed(&mut last, "b"));
    assert!(!changed(&mut last, "b"));
}

#[test]
fn screen_does_not_depend_on_lock_down_timer() {
    let fresh = mino(MinoKind::T, 0, 0);
    let ticked = CuiMino::tick_lock_down(fresh, Duration::from_millis(300));
    assert_ne!(fresh, ticked);
    let text = |mino: &CuiMino| screen(&board(4, 2, 0), mino, &next(&[]), &hold(None), 3, false);
    assert_eq!(text(&fresh), text(&ticked));
}
