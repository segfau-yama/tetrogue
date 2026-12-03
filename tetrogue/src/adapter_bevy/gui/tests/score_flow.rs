//! 判定と加点を、実際の system を通して確かめる。プラグイン全体を、手で進めた時間とキーで動かす。
use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::GuiPlugin;
use crate::adapter_bevy::gui::config::{BoardConfig, ControlConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiHold, GuiLocked, GuiMino, GuiNext, GuiScore, GuiStats,
};
use crate::adapter_bevy::gui::plugin::GuiSet;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// これまでに出た通知。
#[derive(Resource, Default)]
struct Locks(Vec<GuiLocked>);

fn collect(mut reader: MessageReader<GuiLocked>, mut locks: ResMut<Locks>) {
    locks.0.extend(reader.read().cloned());
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GuiPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Locks>()
        .add_systems(Update, collect.in_set(GuiSet::Output));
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
    // 押した瞬間にするため、押されたままのキーも、いったん離してから押す。
    pressed.iter().for_each(|&key| {
        input.release(key);
        input.press(key)
    });
    released.iter().for_each(|&key| input.release(key));
    app.update();
}

/// 自然落下の 1 マスが落ちる更新(`GuiGravity` は 1 秒)まで、100ms ずつ進める。最後の更新で、`pressed` を押す。
/// 1 回の更新の時間は 250ms までに丸められるので、1 回では進められない。
fn until_the_next_fall(app: &mut App, pressed: &[KeyCode]) {
    (0..9).for_each(|_| frame(app, 100, &[], &[]));
    frame(app, 110, pressed, &[]);
}

/// 直前の操作が回転だったことにする(回転する前の向きは北)。
fn set_rotated(app: &mut App) {
    let world = app.world_mut();
    world
        .query::<&mut GuiMino>()
        .single_mut(world)
        .unwrap()
        .0
        .last_rotation = Some(Direction::North);
}

fn control() -> ControlConfig {
    ControlConfig::load()
}

fn set_board(app: &mut App, board: Board) {
    let world = app.world_mut();
    world.query::<&mut GuiBoard>().single_mut(world).unwrap().0 = board;
}

fn set_mino(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    world.query::<&mut GuiMino>().single_mut(world).unwrap().0 = mino;
}

/// Back-to-Back と、消去が続いた回数を設定する。
fn set_chain(app: &mut App, back_to_back: bool, combo: u32) {
    let world = app.world_mut();
    let mut score = world.query::<&mut GuiScore>().single_mut(world).unwrap();
    score.0 = ScoreBoard {
        back_to_back,
        combo,
        ..score.0
    };
}

fn mino(app: &mut App) -> Mino {
    let world = app.world_mut();
    world.query::<&GuiMino>().single(world).unwrap().0
}

fn score(app: &mut App) -> u64 {
    let world = app.world_mut();
    world.query::<&GuiScore>().single(world).unwrap().0.score
}

/// (Back-to-Back, 消去が続いた回数)。
fn chain(app: &mut App) -> (bool, u32) {
    let world = app.world_mut();
    let score = world.query::<&GuiScore>().single(world).unwrap().0;
    (score.back_to_back, score.combo)
}

/// 直前の操作が回転だったとき、回転する前の向き。
fn rotation(app: &mut App) -> Option<Direction> {
    mino(app).last_rotation
}

fn pieces(app: &mut App) -> u32 {
    let world = app.world_mut();
    world.query::<&GuiStats>().single(world).unwrap().pieces
}

fn locks(app: &App) -> Vec<GuiLocked> {
    app.world().resource::<Locks>().0.clone()
}

/// `open` のマスと、`rows` の行の `except` の列以外を埋めた、10x20(隠し行 2)の盤面。
/// 空きの多い盤面にしたいときは、`filled` だけを使う。
fn board_with(filled: &[Index]) -> Board {
    let board = Board::new(10, 20, 2);
    let cells = board
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            (0..line.len())
                .map(|j| {
                    if filled.contains(&Index {
                        i: i as i32,
                        j: j as i32,
                    }) {
                        Complex::from(Cell::Mino(MinoKind::Z))
                    } else {
                        Complex::ZERO
                    }
                })
                .collect()
        })
        .collect();
    Board { cells, ..board }
}

/// 最下段の 4 行を、左端の列だけ空けて埋めた盤面。縦の I を左端に落とすと 4 ライン消える。
/// 消えたあとにブロックが残るように、右端の上にも 1 マス置く(Perfect Clear にならない)。
fn quad_board() -> Board {
    let filled: Vec<Index> = (18..22)
        .flat_map(|i| (1..10).map(move |j| Index { i, j }))
        .chain([Index { i: 16, j: 9 }])
        .collect();
    board_with(&filled)
}

/// `quad_board` から残りの 1 マスを除いた盤面。縦の I を落とすと、Perfect Clear になる。
fn quad_perfect_board() -> Board {
    let filled: Vec<Index> = (18..22)
        .flat_map(|i| (1..10).map(move |j| Index { i, j }))
        .collect();
    board_with(&filled)
}

/// 左端の列に立てた I(East の I は列 `j + 2` を使う)。
fn vertical_i() -> Mino {
    Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::I, Index { i: 10, j: -2 })
    }
}

/// 揃わない行ができるように、最下段の左 5 マスを埋めた盤面と、右に落とす O。
fn plain_drop() -> (Board, Mino) {
    let filled: Vec<Index> = (0..5).map(|j| Index { i: 21, j }).collect();
    (
        board_with(&filled),
        Mino::new(MinoKind::O, Index { i: 5, j: 4 }),
    )
}

/// スピン Triple の盤面。North の T (8, 4) を時計回りに回すと、5 番目の候補で East の (10, 3) に入る。
/// 10〜12 行目は、T のマス以外すべて埋まっている。ほかの行は、揃わないように左端を空けておく。
fn triple_board() -> Board {
    let start = Mino::new(MinoKind::T, Index { i: 8, j: 4 }).cells();
    let goal = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::T, Index { i: 10, j: 3 })
    }
    .cells();
    let open: Vec<Index> = start
        .into_iter()
        .chain(goal)
        .chain(
            (0..22)
                .filter(|i| !(10..=12).contains(i))
                .map(|i| Index { i, j: 0 }),
        )
        .collect();
    let filled: Vec<Index> = (0..22)
        .flat_map(|i| (0..10).map(move |j| Index { i, j }))
        .filter(|index| !open.contains(index))
        .collect();
    board_with(&filled)
}

fn triple_start() -> Mino {
    Mino::new(MinoKind::T, Index { i: 8, j: 4 })
}

/// ハードドロップのあと、落ちたマス数。通知の位置から求める。
fn dropped(lock: &GuiLocked) -> u64 {
    (lock.landed.index.i - lock.from.index.i) as u64
}

// --- 固定 1 回につき 1 回だけ加点される ---

#[test]
fn hard_drop_adds_two_points_per_cell_and_scores_the_lock_once() {
    let mut app = app();
    let (board, o) = plain_drop();
    set_board(&mut app, board);
    set_mino(&mut app, o);
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    assert!(locks[0].hard_drop);
    assert!(dropped(&locks[0]) > 0);
    // 消去がないので、固定の点は 0。スコアはハードドロップの点だけ。
    assert_eq!(locks[0].result.points, 0);
    assert_eq!(score(&mut app), 2 * dropped(&locks[0]));
    assert_eq!(pieces(&mut app), 1);
    // 次の更新では、増えない。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(score(&mut app), 2 * dropped(&locks[0]));
    assert_eq!(self::locks(&app).len(), 1);
}

#[test]
fn hard_drop_of_zero_cells_adds_no_drop_points() {
    let mut app = app();
    let (board, _) = plain_drop();
    set_board(&mut app, board);
    set_mino(&mut app, Mino::new(MinoKind::O, Index { i: 20, j: 4 }));
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    assert_eq!(locks(&app).len(), 1);
    assert_eq!(score(&mut app), 0);
}

#[test]
fn auto_lock_scores_the_lock_once_and_gives_no_points_for_falling() {
    let mut app = app();
    let (board, _) = plain_drop();
    set_board(&mut app, board);
    set_mino(&mut app, Mino::new(MinoKind::O, Index { i: 20, j: 4 }));
    // 接地したまま、猶予(500ms)が過ぎるまで待つ。
    (0..60).for_each(|_| frame(&mut app, 16, &[], &[]));
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    assert!(!locks[0].hard_drop);
    assert_eq!(pieces(&mut app), 1);
    assert_eq!(score(&mut app), 0);
}

#[test]
fn natural_fall_gives_no_points() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    let before = mino(&mut app);
    // 1 秒ごとに 1 マス落ちる。
    until_the_next_fall(&mut app, &[]);
    assert!(mino(&mut app).index.i > before.index.i);
    assert_eq!(score(&mut app), 0);
}

#[test]
fn soft_drop_scores_the_cells_that_actually_fell() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 2, j: 3 }));
    let start = mino(&mut app).index.i;
    frame(&mut app, 16, &[control().soft_drop[0]], &[]);
    (0..20).for_each(|_| frame(&mut app, 16, &[], &[]));
    let fallen = (mino(&mut app).index.i - start) as u64;
    assert!(fallen > 0);
    assert_eq!(score(&mut app), fallen);
}

#[test]
fn soft_drop_stops_scoring_at_the_floor() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 19, j: 3 }));
    frame(&mut app, 16, &[control().soft_drop[0]], &[]);
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    // 床に着いたあとは、押し続けても点は増えない(固定の猶予の間)。
    let at_floor = score(&mut app);
    assert_eq!(at_floor, 1);
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert_eq!(score(&mut app), at_floor);
}

#[test]
fn infinite_soft_drop_scores_all_cells_fallen_at_once() {
    let mut app = app();
    app.insert_resource(HandlingConfig {
        sdf: 0.0,
        ..HandlingConfig::load()
    });
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 2, j: 3 }));
    frame(&mut app, 16, &[control().soft_drop[0]], &[]);
    // T の最下段は 1 行下。床(i = 22)の手前の i = 20 まで落ちる。
    assert_eq!(mino(&mut app).index.i, 20);
    assert_eq!(score(&mut app), 18);
    assert!(locks(&app).is_empty());
}

#[test]
fn soft_drop_points_are_counted_once_when_the_lock_happens_in_the_same_update() {
    let mut app = app();
    // 猶予なし(0ms)にして、落ちた更新で、そのまま固定されるようにする。
    app.insert_resource(HandlingConfig {
        sdf: 0.0,
        ..HandlingConfig::load()
    });
    app.insert_resource(BoardConfig {
        lock_delay_ms: 0,
        ..BoardConfig::load()
    });
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 2, j: 3 }));
    frame(&mut app, 16, &[control().soft_drop[0]], &[]);
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    assert_eq!(pieces(&mut app), 1);
    // 18 マス落ちた点が 1 回だけ。固定そのものの点(消去なし)は 0。
    assert_eq!(locks[0].result.points, 0);
    assert_eq!(score(&mut app), 18);
}

// --- スピンと、最後の操作 ---

#[test]
fn real_srs_t_spin_triple_through_the_systems() {
    let mut app = app();
    set_board(&mut app, triple_board());
    set_mino(&mut app, triple_start());
    frame(&mut app, 16, &[control().rotate_cw[0]], &[]);
    assert_eq!(
        mino(&mut app),
        Mino {
            direction: Direction::East,
            last_rotation: Some(Direction::North),
            ..Mino::new(MinoKind::T, Index { i: 10, j: 3 })
        }
    );
    // 0 マスのハードドロップでは、記録は消えない。
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    let result = locks[0].result;
    assert_eq!((result.spin, result.lines), (true, 3));
    assert_eq!(locks[0].rows, [10, 11, 12]);
    assert_eq!(result.points, 1600);
    assert!(!result.back_to_back && !result.perfect_clear);
    assert_eq!(score(&mut app), 1600);
    // 次のミノが出て、記録は消える。
    assert_eq!(rotation(&mut app), None);
    assert_eq!(chain(&mut app), (true, 1));
}

#[test]
fn rotation_and_fall_in_the_same_update_clear_the_record() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 5, j: 3 }));
    // 回転して、同じ更新で自然落下する(1 秒たまる)。
    until_the_next_fall(&mut app, &[control().rotate_cw[0]]);
    assert_eq!(mino(&mut app).index.i, 6);
    assert_eq!(rotation(&mut app), None);
    // 回転だけなら、記録が残る。
    frame(&mut app, 16, &[control().rotate_cw[0]], &[]);
    // 最初の回転で東向きになっているので、回転する前の向きは東。
    assert_eq!(rotation(&mut app), Some(Direction::East));
}

#[test]
fn a_fall_after_a_rotation_removes_the_spin_from_the_lock() {
    // 床に接した T を回してから、同じ更新ではなく、あとの更新で落ちて固定された場合と、
    // 回転と同じ更新で落ちて固定された場合は、どちらもスピンにならない。
    let mut app = app();
    app.insert_resource(HandlingConfig {
        sdf: 0.0,
        ..HandlingConfig::load()
    });
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 5, j: 3 }));
    frame(
        &mut app,
        16,
        &[control().rotate_cw[0], control().soft_drop[0]],
        &[],
    );
    (0..60).for_each(|_| frame(&mut app, 16, &[], &[]));
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    assert!(!locks[0].result.spin);
}

#[test]
fn shifting_clears_the_record_and_a_failed_shift_keeps_it() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 5, j: 3 }));
    set_rotated(&mut app);
    frame(&mut app, 16, &[control().shift_right[0]], &[]);
    assert_eq!(mino(&mut app).index.j, 4);
    assert_eq!(rotation(&mut app), None);
    // 左の壁に接した、East の T(j = -1)は、左に動けない。記録は残る。
    set_mino(&mut app, east_t_at(5));
    set_rotated(&mut app);
    frame(&mut app, 16, &[control().shift_left[0]], &[]);
    assert_eq!(mino(&mut app).index.j, -1);
    assert_eq!(rotation(&mut app), Some(Direction::North));
}

#[test]
fn a_failed_rotation_keeps_the_record() {
    let mut app = app();
    set_board(&mut app, triple_board());
    set_mino(&mut app, triple_start());
    frame(&mut app, 16, &[control().rotate_cw[0]], &[]);
    let after_kick = rotation(&mut app);
    assert_eq!(after_kick, Some(Direction::North));
    // 時計回りに続けても、どの候補も置けず、回転できない。
    let before = mino(&mut app);
    frame(&mut app, 16, &[control().rotate_cw[0]], &[]);
    assert_eq!(mino(&mut app), before);
    assert_eq!(rotation(&mut app), after_kick);
}

#[test]
fn several_rotations_in_one_update_are_recorded_one_by_one() {
    let mut app = app();
    set_board(&mut app, triple_board());
    set_mino(&mut app, triple_start());
    // 時計回りは 5 番目の候補で成功し、続く 180 度回転は置けずに失敗する。
    frame(
        &mut app,
        16,
        &[control().rotate_cw[0], control().rotate_half[0]],
        &[],
    );
    assert_eq!(rotation(&mut app), Some(Direction::North));
}

#[test]
fn hold_clears_the_record_and_does_not_touch_the_score_or_the_chain() {
    let mut app = app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 5, j: 3 }));
    set_chain(&mut app, true, 3);
    frame(&mut app, 16, &[control().rotate_cw[0]], &[]);
    assert_ne!(rotation(&mut app), None);
    frame(&mut app, 16, &[control().hold[0]], &[]);
    assert_eq!(rotation(&mut app), None);
    assert_eq!(chain(&mut app), (true, 3));
    assert_eq!(score(&mut app), 0);
    assert!(locks(&app).is_empty());
}

// --- Back-to-Back、REN ---

/// 4 ライン消える状態にして、ハードドロップする。
fn quad(app: &mut App) {
    set_board(app, quad_board());
    set_mino(app, vertical_i());
    frame(app, 16, &[control().hard_drop[0]], &[]);
}

#[test]
fn quads_in_a_row_use_back_to_back_and_ren_through_the_systems() {
    let mut app = app();
    quad(&mut app);
    quad(&mut app);
    let locks = locks(&app);
    assert_eq!(locks.len(), 2);
    assert_eq!((locks[0].result.lines, locks[0].result.points), (4, 800));
    assert!(!locks[0].result.back_to_back);
    assert_eq!(locks[0].result.ren, 0);
    // 2 回目は 1.5 倍の 1200 と、REN 1 の 50。
    assert_eq!((locks[1].result.lines, locks[1].result.points), (4, 1250));
    assert!(locks[1].result.back_to_back);
    assert_eq!(locks[1].result.ren, 1);
    let drops = 2 * (dropped(&locks[0]) + dropped(&locks[1]));
    assert_eq!(score(&mut app), 800 + 1250 + drops);
    assert_eq!(pieces(&mut app), 2);
}

#[test]
fn ren_survives_a_hold_and_ends_with_a_lock_without_clearing() {
    let mut app = app();
    quad(&mut app);
    frame(&mut app, 16, &[control().hold[0]], &[]);
    assert_eq!(chain(&mut app).1, 1);
    // 消去のない固定で途切れる。Back-to-Back は続く。
    let (board, o) = plain_drop();
    set_board(&mut app, board);
    set_mino(&mut app, o);
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    assert_eq!(chain(&mut app), (true, 0));
    // 続けて Quad を消すと、倍率が付き、REN は 0。
    quad(&mut app);
    let locks = locks(&app);
    assert_eq!(locks.len(), 3);
    assert_eq!((locks[2].result.points, locks[2].result.ren), (1200, 0));
    assert!(locks[2].result.back_to_back);
}

#[test]
fn blocks_left_after_the_clear_prevent_a_perfect_clear_in_the_notification() {
    let mut app = app();
    // 最下段の 10 マスのうち 9 マスを埋めて、残りの 1 マスに縦の I を落とす。
    let filled: Vec<Index> = (1..10).map(|j| Index { i: 21, j }).collect();
    set_board(&mut app, board_with(&filled));
    set_mino(&mut app, vertical_i());
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    // I の縦は 4 マス。最下段の 1 マスだけ消え、上の 3 マスが残るので、Perfect Clear ではない。
    assert_eq!(locks[0].result.lines, 1);
    assert!(!locks[0].result.perfect_clear);
}

#[test]
fn a_perfect_clear_is_reported_and_scored() {
    let mut app = app();
    // 最下段 2 行を、左 2 マスだけ空けて埋める。そこに O を落とすと、2 ライン消えて、盤面が空になる。
    let rows: Vec<Index> = (20..22)
        .flat_map(|i| (2..10).map(move |j| Index { i, j }))
        .collect();
    set_board(&mut app, board_with(&rows));
    set_mino(&mut app, Mino::new(MinoKind::O, Index { i: 5, j: -1 }));
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    let result = locks[0].result;
    assert_eq!(result.lines, 2);
    assert!(result.perfect_clear);
    // 300 + 1200。
    assert_eq!(result.points, 1500);
    assert_eq!(score(&mut app), 1500 + 2 * dropped(&locks[0]));
}

#[test]
fn back_to_back_quad_perfect_clear_scores_4400_through_the_systems() {
    let mut app = app();
    set_chain(&mut app, true, 0);
    set_board(&mut app, quad_perfect_board());
    set_mino(&mut app, vertical_i());
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    let result = locks[0].result;
    assert!(result.perfect_clear && result.back_to_back);
    assert_eq!((result.lines, result.ren, result.points), (4, 0, 4400));
    assert_eq!(score(&mut app), 4400 + 2 * dropped(&locks[0]));
}

#[test]
fn score_board_is_written_back_only_when_it_changes() {
    let mut app = app();
    app.update();
    let world = app.world_mut();
    let changed = world
        .query_filtered::<(), Changed<GuiScore>>()
        .iter(world)
        .count();
    // 起動直後の 1 回を除いて、何もなければ変わらない。
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let after = world
        .query_filtered::<(), Changed<GuiScore>>()
        .iter(world)
        .count();
    assert!(changed <= 1);
    assert_eq!(after, 0);
}

#[test]
fn game_state_types_have_the_defaults_at_start() {
    let mut app = app();
    assert_eq!(score(&mut app), 0);
    assert_eq!(chain(&mut app), (false, 0));
    assert_eq!(rotation(&mut app), None);
    let world = app.world_mut();
    assert_eq!(
        world.query::<&GuiScore>().single(world).unwrap().0,
        ScoreBoard::default()
    );
    assert_eq!(world.query::<&GuiHold>().single(world).unwrap().0, None);
    assert!(world.query::<&GuiNext>().single(world).is_ok());
}

/// 左の壁に沿って落ちる East の T。(19, -1) に着地すると、左は壁、右は (21, 1) のブロック、下は床、
/// 上は (18, 0) のブロックで、上下左右のどこにも動けない。
fn wall_slot() -> Board {
    board_with(&[Index { i: 21, j: 1 }, Index { i: 18, j: 0 }])
}

fn east_t_at(i: i32) -> Mino {
    Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::T, Index { i, j: -1 })
    }
}

#[test]
fn hard_drop_of_zero_cells_keeps_the_spin_and_one_or_more_cells_clear_it() {
    // 0 マス: 回転のあとそのまま固定すると、スピン(動けないので)。
    let mut app = app();
    set_board(&mut app, wall_slot());
    set_mino(&mut app, east_t_at(19));
    set_rotated(&mut app);
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = locks(&app);
    assert!(locks[0].result.spin);
    assert_eq!(locks[0].landed.last_rotation, Some(Direction::North));
    // 消去のないスピンは 400 点。
    assert_eq!(locks[0].result.points, 400);
    assert_eq!(score(&mut app), 400);
    // 1 マス以上: 落ちたので、回転の記録が消え、スピンではない。
    let mut app = self::app();
    set_board(&mut app, board_with(&[]));
    set_mino(&mut app, Mino::new(MinoKind::T, Index { i: 14, j: 3 }));
    set_rotated(&mut app);
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    let locks = self::locks(&app);
    assert_eq!(locks[0].landed.index.i, 20);
    assert_eq!(locks[0].landed.last_rotation, None);
    assert!(!locks[0].result.spin);
    assert_eq!(score(&mut app), 2 * 6);
}

#[test]
fn spin_needs_the_mino_to_be_unable_to_move() {
    // 回転のあとでも、上下左右のどこかに動けるなら、スピンではない。
    let mut app = app();
    set_board(&mut app, board_with(&[Index { i: 21, j: 1 }]));
    set_mino(&mut app, east_t_at(19));
    set_rotated(&mut app);
    frame(&mut app, 16, &[control().hard_drop[0]], &[]);
    assert!(!locks(&app)[0].result.spin);
}

#[test]
fn time_passing_while_grounded_keeps_the_record() {
    let mut app = app();
    set_board(&mut app, wall_slot());
    set_mino(&mut app, east_t_at(19));
    set_rotated(&mut app);
    // 猶予(500ms)より短い間、接地したまま時間が過ぎる。
    (0..20).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert!(locks(&app).is_empty());
    assert_eq!(rotation(&mut app), Some(Direction::North));
    // 猶予が過ぎて固定されると、スピンとして数える。
    (0..20).for_each(|_| frame(&mut app, 16, &[], &[]));
    let locks = locks(&app);
    assert_eq!(locks.len(), 1);
    assert!(locks[0].result.spin);
}
