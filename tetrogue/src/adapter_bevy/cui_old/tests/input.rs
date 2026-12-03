use crate::adapter_bevy::cui_old::legacy::models::board::{Board, Cell};
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::config::ControlConfig;
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiGameOver, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_old::systems::{game_input_system, quit_input_system};
use bevy::app::AppExit;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 直前の実行で Changed になった Component。順に Board、Mino、Next、Hold。
#[derive(Resource, Default)]
struct Changes([bool; 4]);

fn record_changes(
    mut changes: ResMut<Changes>,
    board: Query<(), Changed<CuiBoard>>,
    mino: Query<(), Changed<CuiMino>>,
    next: Query<(), Changed<CuiNext>>,
    hold: Query<(), Changed<CuiHold>>,
) {
    changes.0 = [
        !board.is_empty(),
        !mino.is_empty(),
        !next.is_empty(),
        !hold.is_empty(),
    ];
}

fn t_at(i: i32, j: i32) -> Mino {
    Mino::new(MinoKind::T, Index { i, j })
}

/// 10x20(隠し行2)の空の盤面と、`mino`、Next(I, O, T)、空のホールドを持つ Entity を作る。
fn setup(mino: Mino, hold: Hold, game_over: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(ButtonInput::<KeyCode>::default());
    world.insert_resource(ControlConfig::load());
    world.init_resource::<Changes>();
    let entity = world
        .spawn((
            CuiBoard(Board::new(10, 20, 2)),
            CuiMino(mino),
            CuiNext(Next(vec![MinoKind::I, MinoKind::O, MinoKind::T])),
            CuiHold(hold),
        ))
        .id();
    if game_over {
        world.entity_mut(entity).insert(CuiGameOver);
    }
    let mut schedule = Schedule::default();
    schedule.add_systems((game_input_system, record_changes).chain());
    (world, schedule)
}

fn press(world: &mut World, keys: &[KeyCode]) {
    keys.iter()
        .for_each(|&key| world.resource_mut::<ButtonInput<KeyCode>>().press(key));
}

/// 次のフレームにする。押したままのキーは、押した瞬間ではなくなる。
fn next_frame(world: &mut World) {
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
}

fn state(world: &mut World) -> (CuiBoard, CuiMino, CuiNext, CuiHold) {
    let (board, mino, next, hold) = world
        .query::<(&CuiBoard, &CuiMino, &CuiNext, &CuiHold)>()
        .single(world)
        .unwrap();
    (board.clone(), *mino, next.clone(), *hold)
}

fn changes(world: &World) -> [bool; 4] {
    world.resource::<Changes>().0
}

/// 初期状態の変更を記録に流してから、キーを押して1回実行し、ミノを返す。
fn mino_after(mino: Mino, keys: &[KeyCode]) -> Mino {
    let (mut world, mut schedule) = setup(mino, Hold::default(), false);
    schedule.run(&mut world);
    press(&mut world, keys);
    schedule.run(&mut world);
    state(&mut world).1.0
}

#[test]
fn shift_left_and_right() {
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyA]), t_at(5, 2));
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyD]), t_at(5, 4));
}

#[test]
fn rotations() {
    let rotated = |keys: &[KeyCode]| mino_after(t_at(5, 3), keys).direction;
    assert_eq!(rotated(&[KeyCode::KeyJ]), Direction::West);
    assert_eq!(rotated(&[KeyCode::KeyK]), Direction::East);
    assert_eq!(rotated(&[KeyCode::KeyL]), Direction::South);
}

#[test]
fn soft_drop_lowers_without_locking() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    let (board, _, next, _) = state(&mut world);
    press(&mut world, &[KeyCode::KeyS]);
    schedule.run(&mut world);
    let (new_board, mino, new_next, _) = state(&mut world);
    assert_eq!(mino.0, t_at(6, 3));
    assert_eq!((new_board, new_next), (board, next));
}

#[test]
fn held_key_acts_only_once() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    next_frame(&mut world);
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.0, t_at(5, 2));
    // 離して押し直すと、もう一度動く。
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyA);
    next_frame(&mut world);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.0, t_at(5, 1));
}

#[test]
fn invalid_operation_is_cancelled() {
    // 左端では、左に動かせない。
    assert_eq!(mino_after(t_at(5, 0), &[KeyCode::KeyA]), t_at(5, 0));
    // 右端では、右に動かせない。
    assert_eq!(mino_after(t_at(5, 7), &[KeyCode::KeyD]), t_at(5, 7));
    // 縦向きの I は、左端の外に出るので回転できない。
    let vertical = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::I, Index { i: 5, j: -2 })
    };
    assert_eq!(mino_after(vertical, &[KeyCode::KeyK]), vertical);
}

#[test]
fn grounded_soft_drop_does_not_lock() {
    let (mut world, mut schedule) = setup(t_at(20, 3), Hold::default(), false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyS]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn hard_drop_locks_and_spawns_next() {
    for key in [KeyCode::KeyW, KeyCode::Space] {
        let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
        schedule.run(&mut world);
        press(&mut world, &[key]);
        schedule.run(&mut world);
        let (board, mino, next, _) = state(&mut world);
        // T が最下段に固定される。
        assert_eq!(board.0.cells[20][4], Cell::Mino(MinoKind::T));
        assert_eq!(board.0.cells[21][3..6], [Cell::Mino(MinoKind::T); 3],);
        assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
        assert_eq!(next.0, Next(vec![MinoKind::O, MinoKind::T]));
        assert_eq!(changes(&world), [true, true, true, false]);
    }
}

#[test]
fn hard_drop_uses_mino_moved_in_same_frame() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    press(&mut world, &[KeyCode::KeyA, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, _, _, _) = state(&mut world);
    assert_eq!(board.0.cells[21][2..5], [Cell::Mino(MinoKind::T); 3]);
}

#[test]
fn hold_ignores_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    press(
        &mut world,
        &[KeyCode::KeyH, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyW],
    );
    schedule.run(&mut world);
    let (board, mino, next, hold) = state(&mut world);
    assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
    assert_eq!(next.0, Next(vec![MinoKind::O, MinoKind::T]));
    assert_eq!(
        hold.0,
        Hold {
            kind: Some(MinoKind::T),
            used: true
        }
    );
    // ハードドロップは行われず、盤面は空のまま。
    assert_eq!(board.0, Board::new(10, 20, 2));
}

#[test]
fn used_hold_changes_nothing_and_skips_other_operations() {
    let used = Hold {
        kind: Some(MinoKind::O),
        used: true,
    };
    let (mut world, mut schedule) = setup(t_at(5, 3), used, false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyA, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn operations_run_in_order() {
    // 左、回転、ソフトドロップの順に、すべて行われる。
    let mino = mino_after(t_at(5, 3), &[KeyCode::KeyS, KeyCode::KeyK, KeyCode::KeyA]);
    assert_eq!(
        mino,
        Mino {
            direction: Direction::East,
            ..t_at(6, 2)
        }
    );
    // 左端で左と右を押すと、左を取り消した後のミノに右が行われる。
    assert_eq!(
        mino_after(t_at(5, 0), &[KeyCode::KeyD, KeyCode::KeyA]),
        t_at(5, 1)
    );
}

#[test]
fn game_over_entity_cannot_be_operated() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), true);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(
        &mut world,
        &[KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyH, KeyCode::KeyW],
    );
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn no_input_or_cancelled_operation_does_not_change_components() {
    let (mut world, mut schedule) = setup(t_at(5, 0), Hold::default(), false);
    schedule.run(&mut world);
    // 初期化直後は、すべて Changed になっている。
    assert_eq!(changes(&world), [true; 4]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    next_frame(&mut world);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 動かしたときは、ミノだけが Changed になる。
    assert_eq!(changes(&world), [false, true, false, false]);
}

#[test]
fn quit_sends_app_exit() {
    let sent = |keys: &[KeyCode]| {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(ControlConfig::load());
        world.init_resource::<Messages<AppExit>>();
        press(&mut world, keys);
        world.run_system_once(quit_input_system).unwrap();
        world
            .resource_mut::<Messages<AppExit>>()
            .drain()
            .collect::<Vec<_>>()
    };
    assert_eq!(sent(&[KeyCode::Escape]), [AppExit::Success]);
    assert_eq!(sent(&[KeyCode::KeyA]), []);
}
