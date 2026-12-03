use super::fixtures::{held, mino_at, next as next_minos};
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind};
use crate::adapter_bevy::cui_new::systems::{Display, changed, display_system, screen};
use crate::tetris_core::models::mino::MinoModel;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use num_complex::Complex;
use std::time::Duration;

fn board(width: usize, visible_rows: usize, hidden_rows: usize) -> Board {
    Board::new(width, visible_rows, hidden_rows)
}

/// `Mino` と、その種類の `Display` の組。
fn shown(mino: Mino) -> (Mino, Display) {
    (mino, Display::from(mino.kind()))
}

fn mino(kind: MinoKind, i: i32, j: i32) -> (Mino, Display) {
    shown(mino_at(kind, i, j))
}

fn next(kinds: &[MinoKind]) -> Vec<(Mino, Display)> {
    next_minos(kinds).into_iter().map(shown).collect()
}

fn hold(kind: Option<MinoKind>) -> Vec<(Mino, Display)> {
    kind.map(|kind| shown(held(kind, false)))
        .into_iter()
        .collect()
}

#[test]
fn display_is_one_letter_per_kind() {
    let letters = MinoKind::ALL.map(|kind| Display::from(kind).0);
    assert_eq!(letters, ['I', 'O', 'T', 'S', 'Z', 'J', 'L']);
}

#[test]
fn display_of_cell_is_dot_hash_or_kind_letter() {
    assert_eq!(Display::from(Complex::new(0, 0)).0, '.');
    assert_eq!(Display::from(Complex::new(GARBAGE, 0)).0, '#');
    // 知らない値は、せり上がりと同じ。
    assert_eq!(Display::from(Complex::new(GARBAGE + 1, 0)).0, '#');
    for kind in MinoKind::ALL {
        assert_eq!(
            Display::from(Complex::new(kind.id(), 0)),
            Display::from(kind)
        );
    }
}

#[test]
fn screen_shows_basic_layout() {
    let minos = [
        vec![mino(MinoKind::O, 0, -1)],
        hold(None),
        next(&[MinoKind::I, MinoKind::O, MinoKind::T]),
    ]
    .concat();
    let text = screen(&board(4, 2, 0), &minos, 3, false);
    assert_eq!(
        text,
        "Hold: -\nNext: I O T\n+---------+\n| O O . . |\n| O O . . |\n+---------+\n"
    );
}

#[test]
fn screen_shows_hold_and_limits_next() {
    let minos = [
        vec![mino(MinoKind::O, 0, -1)],
        hold(Some(MinoKind::S)),
        next(&[MinoKind::I, MinoKind::O, MinoKind::T]),
    ]
    .concat();
    let text = screen(&board(4, 2, 0), &minos, 2, false);
    assert!(text.starts_with("Hold: S\nNext: I O\n+"));
}

#[test]
fn screen_orders_next_by_count_not_by_entity_order() {
    let minos = next(&[MinoKind::I, MinoKind::O, MinoKind::T])
        .into_iter()
        .rev()
        .chain([mino(MinoKind::O, 0, -1)])
        .collect::<Vec<_>>();
    let text = screen(&board(4, 2, 0), &minos, 3, false);
    assert!(text.starts_with("Hold: -\nNext: I O T\n+"));
}

#[test]
fn screen_overlays_mino_on_locked_blocks() {
    let locked = Board::from_rows(
        vec![
            vec![Complex::ZERO; 4],
            vec![Complex::new(MinoKind::I.id(), 0); 3]
                .into_iter()
                .chain([Complex::ZERO])
                .collect(),
        ],
        0,
    );
    let text = screen(&locked, &[mino(MinoKind::O, 0, 0)], 3, false);
    assert_eq!(
        text,
        "Hold: -\nNext: \n+---------+\n| . O O . |\n| I O O . |\n+---------+\n"
    );
}

#[test]
fn screen_omits_hidden_rows_and_shows_garbage() {
    let (e, i, g) = (
        Complex::ZERO,
        Complex::new(MinoKind::I.id(), 0),
        Complex::new(GARBAGE, 0),
    );
    let hidden = Board::from_rows(vec![vec![i, i], vec![e, g]], 1);
    let text = screen(&hidden, &[], 3, false);
    assert_eq!(text, "Hold: -\nNext: \n+-----+\n| . # |\n+-----+\n");
    let text = screen(&board(4, 1, 1), &[mino(MinoKind::O, 0, -1)], 3, false);
    assert_eq!(
        text,
        "Hold: -\nNext: \n+---------+\n| O O . . |\n+---------+\n"
    );
}

#[test]
fn screen_shows_game_over_only_when_over() {
    let args = (board(4, 1, 0), [mino(MinoKind::O, 0, -1)]);
    let over = screen(&args.0, &args.1, 3, true);
    let playing = screen(&args.0, &args.1, 3, false);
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
    let fresh = mino_at(MinoKind::T, 0, 0);
    let ticked = Mino::tick_lock_down(fresh, Duration::from_millis(300));
    assert_ne!(fresh, ticked);
    let text = |mino: Mino| screen(&board(4, 2, 0), &[shown(mino)], 3, false);
    assert_eq!(text(fresh), text(ticked));
}

#[test]
fn display_system_adds_display_of_the_kind_to_new_minos() {
    let mut world = World::new();
    let minos = MinoKind::ALL.map(|kind| world.spawn(mino_at(kind, 0, 0)).id());
    world.run_system_once(display_system).unwrap();
    for (kind, entity) in MinoKind::ALL.into_iter().zip(minos) {
        assert_eq!(world.get::<Display>(entity), Some(&Display::from(kind)));
    }
}

#[test]
fn display_system_does_not_touch_minos_it_has_already_seen() {
    let mut schedule = Schedule::default();
    schedule.add_systems(display_system);
    let mut world = World::new();
    let entity = world.spawn(mino_at(MinoKind::T, 0, 0)).id();
    schedule.run(&mut world);
    // 次の更新では、追加されたミノがないので、付け直さない。
    world.entity_mut(entity).insert(Display('x'));
    schedule.run(&mut world);
    assert_eq!(world.get::<Display>(entity), Some(&Display('x')));
    // 新しく追加されたミノには、付く。
    let added = world.spawn(mino_at(MinoKind::O, 0, 0)).id();
    schedule.run(&mut world);
    assert_eq!(world.get::<Display>(added), Some(&Display('O')));
    assert_eq!(world.get::<Display>(entity), Some(&Display('x')));
    assert_eq!(world.query::<&Mino>().iter(&world).count(), 2);
}
