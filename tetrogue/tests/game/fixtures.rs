use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use num_complex::Complex;
use std::collections::BTreeSet;
use std::time::Duration;
use tetrogue::game;
use tetrogue::game::board::component::Defeated;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::models::score_board::ScoreBoard;
use tetrogue::game::mino::component::LockDown;
use tetrogue::game::next::component::NextVisible;
use tetrogue::game::shared::message::Locked;

/// 古典ルールの操作中のミノ(ロックダウンの回数・猶予とも 0)。
pub fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    mino_with_lock(kind, i, j, direction, 0, 0, 0)
}

/// ロックダウンの回数・猶予時間(ミリ秒)を指定した、操作中のミノ。
pub fn mino_with_lock(
    kind: MinoKind,
    i: i32,
    j: i32,
    direction: Direction,
    count: u32,
    timer_ms: u64,
    lock_ms: u64,
) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        MinoState::Move {
            count,
            timer: Duration::from_millis(timer_ms),
            lock_time: Duration::from_millis(lock_ms),
            last_rotation: None,
        },
    )
}

/// 直前の操作が回転だった、操作中のミノ。
pub fn rotated_mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: Some(Direction::North),
        },
    )
}

pub fn next_mino(kind: MinoKind, index: Index, count: u32) -> Mino {
    Mino::new(kind, index, Direction::North, MinoState::Next { count })
}

/// 文字列の行から盤面を作る。`#` が固定済みのブロック、`.` が空き。
pub fn board(rows: &[&str], hidden_rows: usize) -> Board {
    Board::from_rows(
        rows.iter()
            .map(|line| {
                line.chars()
                    .map(|c| Complex::new(if c == '#' { 1 } else { 0 }, 0))
                    .collect()
            })
            .collect(),
        hidden_rows,
    )
}

/// ミノの座標を、`(i, j)` の昇順に並べて返す。
pub fn cells(mino: &Mino) -> Vec<(i32, i32)> {
    mino.cells()
        .into_iter()
        .map(|c| (c.i, c.j))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// 盤面の最下段の行(幅 10、見える 20 行、隠し 20 行)。
pub const BOTTOM: i32 = 39;

/// 空の盤面(幅 10、見える 20 行、隠し 20 行)。
pub fn empty_board() -> Board {
    Board::new(10, 20, 20)
}

/// 盤面を、`edit` でセルを書き換えて作り直す。
pub fn edited(board: &Board, edit: impl Fn(i32, i32, Complex<i32>) -> Complex<i32>) -> Board {
    let rows = board
        .rows()
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .enumerate()
                .map(|(j, &cell)| edit(i as i32, j as i32, cell))
                .collect()
        })
        .collect();
    Board::from_rows(rows, board.hidden_rows())
}

/// 固定済みのブロックのセル。
pub fn block() -> Complex<i32> {
    Complex::new(MinoKind::Z.id(), 0)
}

/// 全体を動かすアプリ。`game::Plugin` と、手で進める時間とキー入力だけで動く(ウィンドウは開かない)。
/// 最初の更新まで進めてあるので、プレイヤーの Entity、操作中のミノ、Next がある。
pub fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, game::Plugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )));
    app.update();
    app
}

/// `ms` ミリ秒進めて1回更新する。前の更新のキーを消してから、`pressed` を押し、`released` を離す。
pub fn frame(app: &mut App, ms: u64, pressed: &[KeyCode], released: &[KeyCode]) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        ms,
    )));
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    pressed.iter().for_each(|&key| input.press(key));
    released.iter().for_each(|&key| input.release(key));
    app.update();
}

/// 時間だけを進める(キーは押さない)。1回の更新の時間は 250 ミリ秒までに切り詰められるので、100 ミリ秒ずつ進める。
pub fn wait(app: &mut App, ms: u64) {
    (0..ms / 100).for_each(|_| frame(app, 100, &[], &[]));
    if !ms.is_multiple_of(100) {
        frame(app, ms % 100, &[], &[]);
    }
}

/// 操作中のミノ。
pub fn moving(app: &mut App) -> Mino {
    let world = app.world_mut();
    world
        .query::<&Mino>()
        .iter(world)
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .copied()
        .expect("操作中のミノがある")
}

/// 操作中のミノを `mino` に置き換える。
pub fn put(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    let mut moving = world
        .query::<&mut Mino>()
        .iter_mut(world)
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .expect("操作中のミノがある");
    *moving = mino;
}

/// 操作中のミノの Entity を消す(固定したあとのように、次のミノが出る)。
pub fn remove_moving(app: &mut App) {
    let world = app.world_mut();
    let entity = world
        .query::<(Entity, &Mino)>()
        .iter(world)
        .find(|(_, mino)| matches!(mino.state(), MinoState::Move { .. }))
        .map(|(entity, _)| entity)
        .expect("操作中のミノがある");
    world.despawn(entity);
}

pub fn set_board(app: &mut App, board: Board) {
    let world = app.world_mut();
    *world.query::<&mut Board>().single_mut(world).unwrap() = board;
}

pub fn board_of(app: &mut App) -> Board {
    let world = app.world_mut();
    world.query::<&Board>().single(world).unwrap().clone()
}

pub fn score_of(app: &mut App) -> ScoreBoard {
    let world = app.world_mut();
    *world.query::<&ScoreBoard>().single(world).unwrap()
}

pub fn set_lock_down(app: &mut App, lock_down: LockDown) {
    let world = app.world_mut();
    *world.query::<&mut LockDown>().single_mut(world).unwrap() = lock_down;
}

pub fn is_defeated(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query::<&Defeated>().iter(world).count() == 1
}

/// これまでに出た `Locked` を取り出す。
pub fn locked(app: &mut App) -> Vec<Locked> {
    app.world_mut()
        .resource_mut::<Messages<Locked>>()
        .drain()
        .collect()
}

/// next 状態のミノの数。
pub fn next_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world
        .query::<&Mino>()
        .iter(world)
        .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
        .count()
}

/// 画面に出す Next の数を変える。
pub fn set_next_visible(app: &mut App, count: usize) {
    let world = app.world_mut();
    *world.query::<&mut NextVisible>().single_mut(world).unwrap() = NextVisible::new(count);
}

/// 接地した位置(最下段)の、ロックダウンなし(古典ルール)の T。
pub fn grounded_t() -> Mino {
    mino(MinoKind::T, BOTTOM - 1, 3, Direction::North)
}

/// 空中の、ロックダウンなし(古典ルール)の T。
pub fn floating_t() -> Mino {
    mino(MinoKind::T, 2, 3, Direction::North)
}
