//! system と Plugin のテストで使う、盤面・ミノ・World のヘルパー。
use crate::fixtures::MOVE;
pub use crate::fixtures::{facing, lock_down_of, mino as mino_at};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use num_complex::Complex;
use std::time::Duration;
use tetrogue::adapter_bevy::core::components::{GameOver, Shift, ShiftKeys, SoftDrop};
use tetrogue::adapter_bevy::core::config::{BoardConfig, ControlConfig, HandlingConfig};
use tetrogue::adapter_bevy::core::events::{HardDropped, Locked};
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{
    Direction, Index, Mino, MinoKind, MinoState, SPAWN_BOARD_WIDTH, SPAWN_ROW,
};
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;
use tetrogue::adapter_bevy::core::systems::{
    hard_drop_pressed, hard_drop_system, hold_not_pressed, hold_pressed, hold_system, lock_system,
    rotate_system, shift_system, soft_drop_system,
};

/// 盤面の最下段の行(幅 10、見える 20 行、隠し 20 行)。
pub const BOTTOM: i32 = 39;

/// 空の盤面(見える 20 行、隠し 20 行)。
pub fn board() -> Board {
    Board::new(10, 20, 20)
}

/// 盤面のセル(実数)。
pub fn block(kind: MinoKind) -> Complex<i32> {
    Complex::new(kind.id(), 0)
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

/// 盤面の `(i, j)` のセルに `kind` のブロックを置く。
pub fn with_block(board: &Board, at: Index, kind: MinoKind) -> Board {
    edited(board, |i, j, cell| {
        if (i, j) == (at.i, at.j) {
            block(kind)
        } else {
            cell
        }
    })
}

/// 最下段の左6マスを埋めた盤面。
pub fn board_with_bottom_six() -> Board {
    edited(&board(), |i, j, cell| {
        if i == BOTTOM && j < 6 {
            block(MinoKind::Z)
        } else {
            cell
        }
    })
}

/// ロックダウンの `(回数, タイマー)` を指定した、操作中のミノ。
pub fn with_lock_down(mino: Mino, count: u32, timer: Duration) -> Mino {
    Mino::new(
        mino.kind(),
        mino.index(),
        mino.direction(),
        MinoState::Move {
            count,
            timer,
            last_rotation: None,
        },
    )
}

/// 出現位置。
fn spawn_index(kind: MinoKind) -> Index {
    Index {
        i: SPAWN_ROW,
        j: (SPAWN_BOARD_WIDTH - kind.shape().len() as i32) / 2,
    }
}

/// 最下段の右4マスに収まる I ミノ(最下段の左6マスを埋めた盤面で、接地している)。
pub fn bottom_i() -> Mino {
    mino_at(MinoKind::I, BOTTOM - 1, 6)
}

/// 順番に並んだ、next 状態のミノ。
pub fn next(kinds: &[MinoKind]) -> Vec<Mino> {
    kinds
        .iter()
        .zip(0..)
        .map(|(&kind, count)| {
            Mino::new(
                kind,
                spawn_index(kind),
                Direction::North,
                MinoState::Next { count },
            )
        })
        .collect()
}

/// 出現位置の、操作中のミノ。
pub fn spawned(kind: MinoKind) -> Mino {
    Mino::new(kind, spawn_index(kind), Direction::North, MOVE)
}

/// hold 状態のミノ。
pub fn held(kind: MinoKind, locked: bool) -> Mino {
    Mino::new(
        kind,
        spawn_index(kind),
        Direction::North,
        MinoState::Hold { locked },
    )
}

pub fn config() -> BoardConfig {
    BoardConfig {
        width: 10,
        visible_rows: 20,
        hidden_rows: 20,
        next_visible_count: 5,
        gravity_seconds: 1.0,
    }
}

/// 直前の実行で Changed になった Component。順に Board、操作中のミノ、next 状態のミノ、hold 状態のミノ。
#[derive(Resource, Default)]
pub struct Changes(pub [bool; 4]);

pub fn record_changes(
    mut changes: ResMut<Changes>,
    board: Query<(), Changed<Board>>,
    minos: Query<&Mino, Changed<Mino>>,
) {
    let changed =
        |is_state: fn(&MinoState) -> bool| minos.iter().any(|mino| is_state(&mino.state()));
    changes.0 = [
        !board.is_empty(),
        changed(|state| matches!(state, MinoState::Move { .. })),
        changed(|state| matches!(state, MinoState::Next { .. })),
        changed(|state| matches!(state, MinoState::Hold { .. })),
    ];
}

/// ミノの Entity を作る。
pub fn spawn_mino(world: &mut World, mino: Mino) -> Entity {
    world.spawn(mino).id()
}

pub fn t_at(i: i32, j: i32) -> Mino {
    mino_at(MinoKind::T, i, j)
}

/// 10x40(隠し行20)の空の盤面などを持つプレイヤーの Entity と、`mino`、Next(I, O, T)、`hold` のミノの Entity を作る。
pub fn setup(mino: Mino, hold: Vec<Mino>, game_over: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(ButtonInput::<KeyCode>::default());
    world.insert_resource(ControlConfig::load());
    world.insert_resource(HandlingConfig::load());
    world.insert_resource(Time::<()>::default());
    world.init_resource::<Changes>();
    world.init_resource::<Messages<Locked>>();
    world.init_resource::<Messages<HardDropped>>();
    let entity = world
        .spawn((
            board(),
            ScoreBoard::default(),
            Shift::default(),
            SoftDrop::default(),
        ))
        .id();
    [
        vec![mino],
        hold,
        next(&[MinoKind::I, MinoKind::O, MinoKind::T]),
    ]
    .concat()
    .into_iter()
    .for_each(|mino| {
        spawn_mino(&mut world, mino);
    });
    if game_over {
        world.entity_mut(entity).insert(GameOver);
    }
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            shift_system,
            hold_system.run_if(hold_pressed),
            (rotate_system, hard_drop_system.run_if(hard_drop_pressed))
                .chain()
                .run_if(hold_not_pressed),
            soft_drop_system,
            lock_system,
            record_changes,
        )
            .chain(),
    );
    (world, schedule)
}

pub fn press(world: &mut World, keys: &[KeyCode]) {
    keys.iter()
        .for_each(|&key| world.resource_mut::<ButtonInput<KeyCode>>().press(key));
}

/// 次のフレームにする。押したままのキーは、押した瞬間ではなくなる。
pub fn next_frame(world: &mut World) {
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
}

/// 盤面、操作中のミノ、next 状態のミノ(順番どおり)、hold 状態のミノ。
pub fn state(world: &mut World) -> (Board, Mino, Vec<Mino>, Vec<Mino>) {
    let board = world.query::<&Board>().single(world).unwrap().clone();
    let minos = world
        .query::<&Mino>()
        .iter(world)
        .copied()
        .collect::<Vec<_>>();
    let of = |is_state: fn(&MinoState) -> bool| {
        minos
            .iter()
            .copied()
            .filter(|mino| is_state(&mino.state()))
            .collect::<Vec<_>>()
    };
    let next = of(|state| matches!(state, MinoState::Next { .. }));
    let next = (0..next.len() as u32)
        .filter_map(|count| {
            next.iter()
                .copied()
                .find(|mino| mino.state() == MinoState::Next { count })
        })
        .collect();
    let moving = of(|state| matches!(state, MinoState::Move { .. }));
    (
        board,
        moving[0],
        next,
        of(|state| matches!(state, MinoState::Hold { .. })),
    )
}

pub fn changes(world: &World) -> [bool; 4] {
    world.resource::<Changes>().0
}

pub fn release(world: &mut World, keys: &[KeyCode]) {
    keys.iter()
        .for_each(|&key| world.resource_mut::<ButtonInput<KeyCode>>().release(key));
}

/// 時間を進めて Schedule を1回実行する。
pub fn run(world: &mut World, schedule: &mut Schedule, millis: u64) {
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    schedule.run(world);
}

pub fn shift(world: &mut World) -> Shift {
    *world.query::<&Shift>().single(world).unwrap()
}

/// 盤面を `mino` のマスだけ空けて、ほかをすべて埋める。
pub fn board_filled_except(mino: Mino) -> Board {
    let cells = mino.cells();
    edited(&board(), |i, j, _| {
        if cells.contains(&Index { i, j }) {
            Complex::ZERO
        } else {
            block(MinoKind::Z)
        }
    })
}

/// DCD を有効にした設定と、左右キーを押し始めた状態の Shift。
pub fn dcd_handling() -> (HandlingConfig, Shift) {
    let handling = HandlingConfig {
        dcd_ms: 100,
        ..HandlingConfig::load()
    };
    let keys = ShiftKeys {
        right_held: true,
        right_pressed: true,
        ..ShiftKeys::default()
    };
    let (shift, _) = Shift::default().tick(keys, &handling, Duration::ZERO);
    // DAS が過ぎるまで押し続けた状態。
    let held = ShiftKeys {
        right_pressed: false,
        ..keys
    };
    let (shift, _) = shift.tick(held, &handling, Duration::from_millis(200));
    (handling, shift)
}

pub fn mino_after(mino: Mino, keys: &[KeyCode]) -> Mino {
    let (mut world, mut schedule) = setup(mino, vec![], false);
    schedule.run(&mut world);
    press(&mut world, keys);
    schedule.run(&mut world);
    state(&mut world).1
}

/// 操作中のミノの `(回数, タイマー)`。
pub fn lock_down(world: &mut World) -> (u32, Duration) {
    let (count, timer, _) = lock_down_of(&state(world).1);
    (count, timer)
}

/// 盤面の `(i, j)` のセル。
pub fn cell_at(board: &Board, i: i32, j: i32) -> Complex<i32> {
    board.rows()[i as usize][j as usize]
}
