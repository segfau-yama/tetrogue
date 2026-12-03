//! 統計(ミノ数、ライン数、経過時間)。ミノが固定された1回につき1度だけ数える。
use super::fixtures::{board, board_with_bottom_six, bottom_i};
use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::gui::GuiPlugin;
use crate::adapter_bevy::gui::config::ControlConfig;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiGameOver, GuiMino, GuiStats};
use crate::adapter_bevy::gui::services::stats::{cleared_rows, locked_cells};
use crate::adapter_bevy::gui::services::{GuiServices, lock_result};
use crate::tetris_core::models::board::BoardModel;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::placement::PlacementService;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

// --- GuiStats ---

#[test]
fn locked_counts_one_piece_and_the_cleared_lines() {
    let stats = GuiStats::default().locked(0).locked(4).locked(2);
    assert_eq!((stats.pieces, stats.lines), (3, 6));
    assert_eq!(stats.elapsed, Duration::ZERO);
}

#[test]
fn advanced_changes_only_the_time() {
    let stats = GuiStats::default().locked(1);
    let later = stats.advanced(Duration::from_millis(1500));
    assert_eq!(later.elapsed, Duration::from_millis(1500));
    assert_eq!((later.pieces, later.lines), (1, 1));
}

#[test]
fn pieces_per_second_does_not_divide_by_zero() {
    let stats = GuiStats::default().locked(0);
    assert_eq!(stats.pieces_per_second(), 0.0);
    let running = stats
        .locked(0)
        .advanced(Duration::from_secs(4))
        .pieces_per_second();
    assert_eq!(running, 0.5);
    assert!(GuiStats::default().pieces_per_second().is_finite());
}

// --- cleared_rows / locked_cells ---

/// 縦向きの I を、右端の列の最下段に置いたミノ。
fn vertical_i_at_right_bottom() -> Mino {
    let mino = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::I, Index { i: 0, j: 0 })
    };
    let cells = mino.cells();
    let max_i = cells.iter().map(|cell| cell.i).max().unwrap();
    let max_j = cells.iter().map(|cell| cell.j).max().unwrap();
    Mino {
        index: Index {
            i: 21 - max_i,
            j: 9 - max_j,
        },
        ..mino
    }
}

/// 最下段から `rows` 行を、右端の列だけ空けて埋めた盤面。
fn bottom_rows_except_right(rows: usize) -> GuiBoard {
    let empty = board();
    let cells = empty
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .enumerate()
                .map(|(j, &cell)| {
                    if i >= 22 - rows && j < 9 {
                        Complex::from(Cell::Mino(MinoKind::Z))
                    } else {
                        cell
                    }
                })
                .collect()
        })
        .collect();
    GuiBoard(Board { cells, ..empty })
}

fn filled_count(board: &GuiBoard) -> usize {
    board
        .cells
        .iter()
        .flatten()
        .filter(|&&cell| cell != Complex::ZERO)
        .count()
}

#[test]
fn zero_to_four_lines_are_counted_with_their_row_numbers() {
    let mino = GuiMino(vertical_i_at_right_bottom());
    for lines in 0..=4 {
        let board = bottom_rows_except_right(lines);
        let (cells, rows) = lock_result(&board, &mino);
        assert_eq!(rows, (22 - lines..22).collect::<Vec<_>>(), "{lines}");
        assert_eq!(cells, mino.cells());
        assert_eq!(GuiStats::default().locked(rows.len()).lines, lines as u32);
    }
}

#[test]
fn cleared_rows_match_what_clear_line_removes() {
    let mino = GuiMino(vertical_i_at_right_bottom());
    for lines in 0..=4 {
        let locked =
            GuiServices::lock(&GuiMino::lock_down(mino), bottom_rows_except_right(lines)).unwrap();
        let removed = filled_count(&locked) - filled_count(&GuiBoard::clear_line(locked.clone()));
        assert_eq!(removed, 10 * cleared_rows(&locked).len());
    }
}

#[test]
fn a_full_hidden_row_is_treated_like_clear_line_does() {
    let empty = board();
    let cells = empty
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .map(|&cell| {
                    if i == 0 {
                        Complex::from(Cell::Mino(MinoKind::T))
                    } else {
                        cell
                    }
                })
                .collect()
        })
        .collect();
    let locked = GuiBoard(Board { cells, ..empty });
    assert_eq!(cleared_rows(&locked), vec![0]);
    assert_eq!(filled_count(&GuiBoard::clear_line(locked.clone())), 0);
}

#[test]
fn locked_cells_are_the_cells_of_the_mino() {
    let mino = GuiMino(bottom_i());
    assert_eq!(locked_cells(&mino), bottom_i().cells());
    assert_eq!(locked_cells(&mino).len(), 4);
}

// --- system ---

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GuiPlugin))
        .init_resource::<ButtonInput<KeyCode>>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )));
    app.update();
    app
}

fn frame(app: &mut App, ms: u64, pressed: &[KeyCode], released: &[KeyCode]) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        ms,
    )));
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    pressed.iter().for_each(|&key| input.press(key));
    released.iter().for_each(|&key| input.release(key));
    app.update();
}

fn stats(app: &mut App) -> GuiStats {
    *app.world_mut()
        .query::<&GuiStats>()
        .single(app.world())
        .unwrap()
}

fn set_mino(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    world.query::<&mut GuiMino>().single_mut(world).unwrap().0 = mino;
}

fn set_board(app: &mut App, board: Board) {
    let world = app.world_mut();
    world.query::<&mut GuiBoard>().single_mut(world).unwrap().0 = board;
}

fn key(keys: &[KeyCode]) -> KeyCode {
    keys[0]
}

#[test]
fn hard_drop_counts_one_piece_once() {
    let mut app = app();
    let hard_drop = key(&ControlConfig::load().hard_drop);
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 2, j: 3 }));
    frame(&mut app, 16, &[hard_drop], &[]);
    assert_eq!((stats(&mut app).pieces, stats(&mut app).lines), (1, 0));
    // キーを押し続けても、次の更新で数え直さない。
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[hard_drop]);
    assert_eq!(stats(&mut app).pieces, 1);
}

#[test]
fn hard_drop_counts_cleared_lines() {
    let mut app = app();
    let hard_drop = key(&ControlConfig::load().hard_drop);
    set_board(&mut app, board_with_bottom_six());
    set_mino(&mut app, bottom_i());
    frame(&mut app, 16, &[hard_drop], &[]);
    assert_eq!((stats(&mut app).pieces, stats(&mut app).lines), (1, 1));
}

#[test]
fn locking_after_landing_counts_one_piece() {
    let mut app = app();
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 20, j: 3 }));
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    assert_eq!(stats(&mut app).pieces, 0);
    frame(&mut app, 20, &[], &[]);
    assert_eq!(stats(&mut app).pieces, 1);
    // 次のミノはまだ落ちているので、増えない。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(stats(&mut app).pieces, 1);
}

#[test]
fn hold_does_not_count() {
    let mut app = app();
    let hold = key(&ControlConfig::load().hold);
    frame(&mut app, 16, &[hold], &[]);
    assert_eq!(stats(&mut app).pieces, 0);
    assert_eq!(stats(&mut app).lines, 0);
}

#[test]
fn time_advances_each_frame() {
    let mut app = app();
    let before = stats(&mut app).elapsed;
    frame(&mut app, 250, &[], &[]);
    assert_eq!(stats(&mut app).elapsed - before, Duration::from_millis(250));
}

#[test]
fn time_stops_when_the_game_is_over() {
    let mut app = app();
    frame(&mut app, 100, &[], &[]);
    // 盤面を全部埋めると、次の更新でゲームオーバーになる。
    let full = Board {
        cells: board()
            .cells
            .iter()
            .map(|line| {
                line.iter()
                    .map(|_| Complex::from(Cell::Mino(MinoKind::Z)))
                    .collect()
            })
            .collect(),
        ..board()
    };
    set_board(&mut app, full);
    frame(&mut app, 100, &[], &[]);
    let world = app.world_mut();
    assert_eq!(world.query::<&GuiGameOver>().iter(world).count(), 1);
    let stopped = stats(&mut app);
    frame(&mut app, 500, &[], &[]);
    frame(&mut app, 500, &[], &[]);
    assert_eq!(stats(&mut app), stopped);
}
