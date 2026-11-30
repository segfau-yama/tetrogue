use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::gui::config::{BoardConfig, ControlConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiHold, GuiLockDown, GuiLocked, GuiMino, GuiNext, GuiRotationRule,
    GuiShift, GuiSoftDrop, ShiftKeys,
};
use crate::adapter_bevy::gui::systems::{
    hard_drop_pressed, hard_drop_system, hold_not_pressed, hold_pressed, hold_system,
    rotate_system, shift_system, soft_drop_system,
};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;

pub(super) fn board() -> Board {
    Board::new(10, 20, 2)
}

/// 最下段の左6マスを埋めた盤面。
pub(super) fn board_with_bottom_six() -> Board {
    let board = board();
    let cells = board
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .enumerate()
                .map(|(j, &cell)| {
                    if i == 21 && j < 6 {
                        Cell::Mino(MinoKind::Z)
                    } else {
                        cell
                    }
                })
                .collect()
        })
        .collect();
    Board { cells, ..board }
}

/// 最下段の右4マスに収まる I ミノ。
pub(super) fn bottom_i() -> Mino {
    Mino::new(MinoKind::I, Index { i: 20, j: 6 })
}

pub(super) fn next(kinds: &[MinoKind]) -> Next {
    Next(kinds.to_vec())
}

pub(super) fn spawned(kind: MinoKind) -> Mino {
    Mino::new(
        kind,
        Index {
            i: 1,
            j: (10 - kind.shape().len() as i32) / 2,
        },
    )
}

pub(super) fn config() -> BoardConfig {
    BoardConfig {
        width: 10,
        visible_rows: 20,
        hidden_rows: 2,
        next_visible_count: 5,
        gravity_seconds: 1.0,
        rotation_rule: GuiRotationRule::Normal,
        lock_delay_ms: 500,
        lock_reset_limit: 15,
    }
}

/// 直前の実行で Changed になった Component。順に Board、Mino、Next、Hold。
#[derive(Resource, Default)]
pub(super) struct Changes(pub [bool; 4]);

pub(super) fn record_changes(
    mut changes: ResMut<Changes>,
    board: Query<(), Changed<GuiBoard>>,
    mino: Query<(), Changed<GuiMino>>,
    next: Query<(), Changed<GuiNext>>,
    hold: Query<(), Changed<GuiHold>>,
) {
    changes.0 = [
        !board.is_empty(),
        !mino.is_empty(),
        !next.is_empty(),
        !hold.is_empty(),
    ];
}

pub(super) fn t_at(i: i32, j: i32) -> Mino {
    Mino::new(MinoKind::T, Index { i, j })
}

/// 10x20(隠し行2)の空の盤面と、`mino`、Next(I, O, T)、空のホールドを持つ Entity を作る。
pub(super) fn setup(mino: Mino, hold: Hold, game_over: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(ButtonInput::<KeyCode>::default());
    world.insert_resource(ControlConfig::load());
    world.insert_resource(HandlingConfig::load());
    world.insert_resource(Time::<()>::default());
    world.init_resource::<Changes>();
    world.init_resource::<Messages<GuiLocked>>();
    let entity = world
        .spawn((
            GuiBoard(Board::new(10, 20, 2)),
            GuiMino(mino),
            GuiNext(Next(vec![MinoKind::I, MinoKind::O, MinoKind::T])),
            GuiHold(hold),
            GuiShift::default(),
            GuiSoftDrop::default(),
            GuiLockDown::new(GuiMino(mino).lowest_row(), 15),
            GuiRotationRule::Super,
        ))
        .id();
    if game_over {
        world.entity_mut(entity).insert(GuiGameOver);
    }
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            shift_system,
            hold_system.run_if(hold_pressed),
            (
                rotate_system::<BevyNormalRotationService>,
                rotate_system::<BevySuperRotationService>,
                hard_drop_system.run_if(hard_drop_pressed),
            )
                .chain()
                .run_if(hold_not_pressed),
            soft_drop_system,
            record_changes,
        )
            .chain(),
    );
    (world, schedule)
}

pub(super) fn press(world: &mut World, keys: &[KeyCode]) {
    keys.iter()
        .for_each(|&key| world.resource_mut::<ButtonInput<KeyCode>>().press(key));
}

/// 次のフレームにする。押したままのキーは、押した瞬間ではなくなる。
pub(super) fn next_frame(world: &mut World) {
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
}

pub(super) fn state(world: &mut World) -> (GuiBoard, GuiMino, GuiNext, GuiHold) {
    let (board, mino, next, hold) = world
        .query::<(&GuiBoard, &GuiMino, &GuiNext, &GuiHold)>()
        .single(world)
        .unwrap();
    (board.clone(), *mino, next.clone(), *hold)
}

pub(super) fn changes(world: &World) -> [bool; 4] {
    world.resource::<Changes>().0
}

pub(super) fn release(world: &mut World, keys: &[KeyCode]) {
    keys.iter()
        .for_each(|&key| world.resource_mut::<ButtonInput<KeyCode>>().release(key));
}

/// 時間を進めて Schedule を1回実行する。
pub(super) fn run(world: &mut World, schedule: &mut Schedule, millis: u64) {
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    schedule.run(world);
}

pub(super) fn shift(world: &mut World) -> GuiShift {
    *world.query::<&GuiShift>().single(world).unwrap()
}

/// 盤面を `mino` のマスだけ空けて、ほかをすべて埋める。
pub(super) fn board_filled_except(mino: Mino) -> Board {
    let board = Board::new(10, 20, 2);
    let cells = mino.cells();
    let filled = board
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            (0..line.len())
                .map(|j| {
                    if cells.contains(&Index {
                        i: i as i32,
                        j: j as i32,
                    }) {
                        Cell::Empty
                    } else {
                        Cell::Mino(MinoKind::Z)
                    }
                })
                .collect()
        })
        .collect();
    Board {
        cells: filled,
        ..board
    }
}

/// DCD を有効にした設定と、左右キーを押し始めた状態の GuiShift。
pub(super) fn dcd_handling() -> (HandlingConfig, GuiShift) {
    let handling = HandlingConfig {
        dcd_ms: 100,
        ..HandlingConfig::load()
    };
    let keys = ShiftKeys {
        right_held: true,
        right_pressed: true,
        ..ShiftKeys::default()
    };
    let (shift, _) = GuiShift::default().tick(keys, &handling, Duration::ZERO);
    // DAS が過ぎるまで押し続けた状態。
    let held = ShiftKeys {
        right_pressed: false,
        ..keys
    };
    let (shift, _) = shift.tick(held, &handling, Duration::from_millis(200));
    (handling, shift)
}

pub(super) fn mino_after(mino: Mino, keys: &[KeyCode]) -> Mino {
    let (mut world, mut schedule) = setup(mino, Hold::default(), false);
    schedule.run(&mut world);
    press(&mut world, keys);
    schedule.run(&mut world);
    state(&mut world).1.0
}

pub(super) fn lock_down(world: &mut World) -> GuiLockDown {
    *world.query::<&GuiLockDown>().single(world).unwrap()
}

pub(super) fn set_lock_down(world: &mut World, lock_down: GuiLockDown) {
    *world.query::<&mut GuiLockDown>().single_mut(world).unwrap() = lock_down;
}
