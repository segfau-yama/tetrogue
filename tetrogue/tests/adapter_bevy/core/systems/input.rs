use crate::game_fixtures::{
    BOTTOM, block, board, board_filled_except, cell_at, changes, dcd_handling, edited, facing,
    held, lock_down, lock_down_of, mino_after, mino_at, next, next_frame, press, release, run,
    setup, shift, spawned, state, t_at, with_block, with_lock_down,
};
use bevy::app::AppExit;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::adapter_bevy::core::components::{GameOver, Shift, SoftDrop};
use tetrogue::adapter_bevy::core::config::{ControlConfig, HandlingConfig};
use tetrogue::adapter_bevy::core::events::{HardDropped, Locked};
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind,
};
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;
use tetrogue::adapter_bevy::core::services::BevyCollisionService;
use tetrogue::adapter_bevy::core::systems::*;
use tetrogue::tetris_core::models::mino::MinoModel;
use tetrogue::tetris_core::services::collision::CollisionService;

#[test]
fn shift_moves_one_cell_on_press() {
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyA]), t_at(5, 2));
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyD]), t_at(5, 4));
}

#[test]
fn shift_waits_for_das_then_moves_at_arr() {
    let (mut world, mut schedule) = setup(t_at(5, 4), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    run(&mut world, &mut schedule, 0);
    assert_eq!(state(&mut world).1, t_at(5, 3));
    next_frame(&mut world);
    // DAS(150ms)の前は動かない。
    run(&mut world, &mut schedule, 149);
    assert_eq!(state(&mut world).1, t_at(5, 3));
    run(&mut world, &mut schedule, 1);
    assert_eq!(state(&mut world).1, t_at(5, 2));
    // ARR(30ms)の間隔で動く。
    run(&mut world, &mut schedule, 29);
    assert_eq!(state(&mut world).1, t_at(5, 2));
    run(&mut world, &mut schedule, 1);
    assert_eq!(state(&mut world).1, t_at(5, 1));
}

#[test]
fn shift_stops_when_key_released() {
    let (mut world, mut schedule) = setup(t_at(5, 4), vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world).1, t_at(5, 5));
}

#[test]
fn shift_with_zero_arr_goes_to_wall() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    world.insert_resource(HandlingConfig {
        arr_ms: 0,
        ..HandlingConfig::load()
    });
    press(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    run(&mut world, &mut schedule, 150);
    // T は幅3なので、右端は j = 7。
    assert_eq!(state(&mut world).1, t_at(5, 7));
}

#[test]
fn shift_stops_at_wall() {
    let (mut world, mut schedule) = setup(t_at(5, 1), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world).1, t_at(5, 0));
}

#[test]
fn shift_state_only_when_hold_pressed() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyA]);
    world.run_system_once(shift_system).unwrap();
    assert_eq!(state(&mut world).1, t_at(5, 3));
    // 状態は更新されている。
    assert_ne!(shift(&mut world), Shift::default());
}

#[test]
fn soft_drop_key_does_not_move_mino() {
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyS]), t_at(5, 3));
}

#[test]
fn game_over_entity_cannot_be_operated() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], true);
    schedule.run(&mut world);
    let before = state(&mut world);
    let shift_before = shift(&mut world);
    press(
        &mut world,
        &[KeyCode::KeyA, KeyCode::KeyK, KeyCode::KeyH, KeyCode::KeyW],
    );
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world), before);
    assert_eq!(shift(&mut world), shift_before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn no_input_or_unchanged_result_does_not_change_components() {
    let (mut world, mut schedule) = setup(t_at(5, 0), vec![held(MinoKind::O, false)], false);
    schedule.run(&mut world);
    // 初期化直後は、すべて Changed になっている。
    assert_eq!(changes(&world), [true; 4]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    // 左端で左を押しても、ミノは変わらない。
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyA]);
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

#[derive(Resource, Default)]
struct SoftDropChanged(bool);

fn record_soft_drop_change(
    mut changed: ResMut<SoftDropChanged>,
    query: Query<(), Changed<SoftDrop>>,
) {
    changed.0 = !query.is_empty();
}

fn soft_drop_of(world: &mut World) -> SoftDrop {
    *world.query::<&SoftDrop>().single(world).unwrap()
}

#[test]
fn soft_drop_system_follows_key() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    assert_eq!(soft_drop_of(&mut world), SoftDrop(false));
    press(&mut world, &[KeyCode::KeyS]);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), SoftDrop(true));
    // 押し続けている間は、押した瞬間でなくても真のまま。
    next_frame(&mut world);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), SoftDrop(true));
    release(&mut world, &[KeyCode::KeyS]);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), SoftDrop(false));
}

#[test]
fn soft_drop_system_does_not_change_when_unchanged() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    world.init_resource::<SoftDropChanged>();
    let mut schedule = Schedule::default();
    schedule.add_systems((soft_drop_system, record_soft_drop_change).chain());
    // 追加した直後の実行は、Changed になる。
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert!(!world.resource::<SoftDropChanged>().0);
    press(&mut world, &[KeyCode::KeyS]);
    schedule.run(&mut world);
    assert!(world.resource::<SoftDropChanged>().0);
    // 押し続けても変わらない。
    next_frame(&mut world);
    schedule.run(&mut world);
    assert!(!world.resource::<SoftDropChanged>().0);
}

/// 接地中で、カウントダウンが進んだ状態の、最下段の1つ上の行の T。
fn grounded_t(i: i32, j: i32) -> Mino {
    with_lock_down(t_at(i, j), 10, Duration::from_millis(200))
}

#[test]
fn shift_on_ground_resets_lock_down() {
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 1, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 1, 4).index());
    // タイマーが戻り、回数が 1 減る。
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn shift_leaving_ground_resets_lock_down() {
    // 最下段の左端の1マスだけを埋める。T は、その上で接地している。
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 2, 0), vec![], false);
    let board = world.query::<&Board>().single(&world).unwrap().clone();
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() =
        with_block(&board, Index { i: BOTTOM, j: 0 }, MinoKind::Z);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 右に動くと、下が空いて接地しなくなる。接地中の移動だったので、やり直しを1回使う。
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 2, 1).index());
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn shift_in_air_does_not_change_lock_down() {
    let in_air = with_lock_down(t_at(5, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(in_air, vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(5, 4).index());
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn shift_onto_ground_does_not_reset_lock_down() {
    // 左端の1マスだけ段になっている。空中の T が右から、段の上に動いて接地する。
    let (mut world, mut schedule) = setup(t_at(BOTTOM - 2, 4), vec![], false);
    let board = world.query::<&Board>().single(&world).unwrap().clone();
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() =
        with_block(&board, Index { i: BOTTOM, j: 2 }, MinoKind::Z);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 2, 3).index());
    // 動く前は空中だったので、やり直しを使わない。
    assert_eq!(lock_down(&mut world), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME));
}

#[test]
fn shift_blocked_does_not_change_lock_down() {
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 1, 0), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 1, 0).index());
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn hold_ignores_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, mino, queue, hold) = state(&mut world);
    // Next の先頭の I が出て、残りの O、T が詰まる。
    assert_eq!(mino, spawned(MinoKind::I));
    assert_eq!(queue, next(&[MinoKind::O, MinoKind::T]));
    // 操作中だった T は出現位置に戻って、使用済みのホールドになる。
    assert_eq!(hold, [held(MinoKind::T, true)]);
    // ハードドロップは行われず、盤面は空のまま。
    assert_eq!(board, self::board());
}

#[test]
fn used_hold_changes_nothing_and_skips_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![held(MinoKind::O, true)], false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn hold_swaps_with_unused_hold() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![held(MinoKind::O, false)], false);
    press(&mut world, &[KeyCode::KeyH]);
    schedule.run(&mut world);
    let (_, mino, queue, hold) = state(&mut world);
    // ホールドしていた O が出現位置に出て、Next は変わらない。
    assert_eq!(mino, spawned(MinoKind::O));
    assert_eq!(queue, next(&[MinoKind::I, MinoKind::O, MinoKind::T]));
    assert_eq!(hold, [held(MinoKind::T, true)]);
}

#[test]
fn hold_and_hard_drop_cut_shift() {
    for key in [KeyCode::KeyH, KeyCode::KeyW] {
        let (mut world, _) = setup(t_at(5, 3), vec![], false);
        let (handling, started) = dcd_handling();
        world.insert_resource(handling);
        *world.query::<&mut Shift>().single_mut(&mut world).unwrap() = started;
        press(&mut world, &[key]);
        if key == KeyCode::KeyH {
            world.run_system_once(hold_system).unwrap();
        } else {
            world.run_system_once(hard_drop_system).unwrap();
            world.run_system_once(lock_system).unwrap();
        }
        assert_ne!(shift(&mut world), started);
        assert_eq!(shift(&mut world), started.cut(&handling));
    }
}

#[test]
fn used_hold_does_not_cut_shift() {
    let used = vec![held(MinoKind::O, true)];
    let (handling, started) = dcd_handling();
    for (hold, cut) in [(used, false), (vec![], true)] {
        let (mut world, _) = setup(t_at(5, 3), hold, false);
        world.insert_resource(handling.clone());
        *world.query::<&mut Shift>().single_mut(&mut world).unwrap() = started;
        press(&mut world, &[KeyCode::KeyH]);
        world.run_system_once(hold_system).unwrap();
        // 使用済みのホールドでは変わらず、ホールドできるときは止まる。
        assert_eq!(shift(&mut world) != started, cut);
    }
}

#[test]
fn hard_drop_locks_and_spawns_next() {
    for key in [KeyCode::KeyW, KeyCode::Space] {
        let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
        schedule.run(&mut world);
        press(&mut world, &[key]);
        schedule.run(&mut world);
        let (board, mino, next, _) = state(&mut world);
        // T が最下段に固定される。
        assert_eq!(cell_at(&board, BOTTOM - 1, 4), block(MinoKind::T));
        assert_eq!(
            [3, 4, 5].map(|j| cell_at(&board, BOTTOM, j)),
            [block(MinoKind::T); 3]
        );
        assert_eq!(mino, spawned(MinoKind::I));
        // 残りの O、T の後ろに、1巡分が補充されている。
        assert_eq!(next[..2], self::next(&[MinoKind::O, MinoKind::T]));
        assert_eq!(next.len(), 2 + MinoKind::ALL.len());
        assert_eq!(changes(&world), [true, true, true, false]);
    }
}

#[test]
fn hard_drop_uses_mino_rotated_in_same_frame() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, _, _, _) = state(&mut world);
    // 東向きの T は縦に3マス並ぶ。
    assert_eq!(cell_at(&board, BOTTOM - 2, 4), block(MinoKind::T));
    assert_eq!(cell_at(&board, BOTTOM - 1, 4), block(MinoKind::T));
    assert_eq!(cell_at(&board, BOTTOM, 4), block(MinoKind::T));
}

#[test]
fn hard_drop_scores_two_points_per_cell() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    // 北向きの T は、行 5 から 33 マス落ちて行 38 に着地する。
    let score_board = *world.query::<&ScoreBoard>().single(&world).unwrap();
    assert_eq!(score_board.score(), 2 * 33);
}

#[test]
fn hard_drop_locking_above_visible_rows_is_game_over() {
    let game_overs = |world: &mut World| world.query::<&GameOver>().iter(world).count();
    // 隠し行(上から20行)に収まる位置までしか落ちない盤面。行 2 は、左端だけ空けて埋める。
    let (mut world, mut schedule) = setup(mino_at(MinoKind::O, 0, 3), vec![], false);
    let blocked = edited(&board(), |i, j, cell| {
        if i == 2 && j != 0 {
            block(MinoKind::Z)
        } else {
            cell
        }
    });
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() = blocked;
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(game_overs(&mut world), 1);
    // ふつうのハードドロップでは、ゲームオーバーにならない。
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(game_overs(&mut world), 0);
}

#[test]
fn rotations() {
    let rotated = |keys: &[KeyCode]| mino_after(t_at(5, 3), keys).direction();
    assert_eq!(rotated(&[KeyCode::KeyJ]), Direction::West);
    assert_eq!(rotated(&[KeyCode::KeyK]), Direction::East);
    assert_eq!(rotated(&[KeyCode::KeyL]), Direction::South);
}

#[test]
fn rotation_uses_wall_kick() {
    // 左端の縦向きの I は、そのままでは回転できないが、壁蹴りで置ける。
    let vertical = facing(MinoKind::I, 5, -2, Direction::East);
    let rotated = mino_after(vertical, &[KeyCode::KeyK]);
    assert_eq!(rotated.direction(), Direction::South);
    assert!(!BevyCollisionService::check_collide(&rotated, &board()));
}

#[test]
fn rotation_that_cannot_be_placed_keeps_mino() {
    let mino = t_at(5, 3);
    let (mut world, mut schedule) = setup(mino, vec![], false);
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() = board_filled_except(mino);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1, mino);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn rotations_run_in_order() {
    // 時計回りのあとに反時計回りで、元の向きに戻る(直前の操作が回転だった記録は残る)。
    let mino = mino_after(t_at(5, 3), &[KeyCode::KeyK, KeyCode::KeyJ]);
    assert_eq!(lock_down_of(&mino).2, Some(Direction::West));
    assert_eq!(
        (mino.direction(), mino.index()),
        (Direction::North, t_at(5, 3).index())
    );
}

#[test]
fn rotation_does_not_cut_shift() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    let (handling, started) = dcd_handling();
    world.insert_resource(handling);
    *world.query::<&mut Shift>().single_mut(&mut world).unwrap() = started;
    press(&mut world, &[KeyCode::KeyK]);
    world.run_system_once(rotate_system).unwrap();
    assert_eq!(shift(&mut world), started);
}

#[test]
fn rotation_is_always_super_rotation() {
    // 左壁際の東向きの T。時計回りは、壁蹴りがなければ回れない。
    let at_wall = facing(MinoKind::T, 10, -1, Direction::East);
    let (mut world, mut schedule) = setup(at_wall, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::South);
}

#[test]
fn rotate_onto_ground_does_not_reset_lock_down() {
    // 北向きの T は最下段の2行上で空中にあり、東向きに回ると接地する。
    let (mut world, mut schedule) = setup(t_at(BOTTOM - 2, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::East);
    // 空中からの回転では、やり直しを使わない。
    assert_eq!(lock_down(&mut world), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME));
}

#[test]
fn rotate_on_ground_resets_lock_down() {
    // 接地中(最下段の1つ上の行に T)で、カウントダウンが進んだ状態から回転する。
    let grounded = with_lock_down(t_at(BOTTOM - 1, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(grounded, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    let mino = state(&mut world).1;
    assert_eq!(mino.direction(), Direction::East);
    // 回数が 1 減り、タイマーが 0.5 秒に戻る。
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn rotate_in_air_does_not_change_lock_down() {
    let in_air = with_lock_down(t_at(5, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(in_air, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::East);
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn rotation_that_cannot_be_placed_does_not_reset_lock_down() {
    let grounded = with_lock_down(t_at(BOTTOM - 1, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(grounded, vec![], false);
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() = board_filled_except(grounded);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1, grounded);
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn rotation_is_recorded_until_the_next_move() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // 回転する前の向きが記録される。
    assert_eq!(lock_down_of(&state(&mut world).1).2, Some(Direction::North));
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyK]);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 移動すると、記録は解除される。
    assert_eq!(lock_down_of(&state(&mut world).1).2, None);
}

#[test]
fn hold_not_pressed_is_false_only_on_the_frame_hold_is_pressed() {
    let mut world = World::new();
    world.insert_resource(ControlConfig::load());
    world.insert_resource(ButtonInput::<KeyCode>::default());
    let run = |world: &mut World| world.run_system_once(hold_not_pressed).unwrap();
    assert!(run(&mut world));
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyK);
    assert!(run(&mut world));
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyH);
    assert!(!run(&mut world));
    // 押し続けているだけの更新では、真になる。
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
    assert!(run(&mut world));
}

#[test]
fn hold_and_hard_drop_pressed_are_true_only_on_the_frame_the_key_is_pressed() {
    let mut world = World::new();
    world.insert_resource(ControlConfig::load());
    world.insert_resource(ButtonInput::<KeyCode>::default());
    assert!(!world.run_system_once(hold_pressed).unwrap());
    assert!(!world.run_system_once(hard_drop_pressed).unwrap());
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyH);
    keys.press(KeyCode::KeyW);
    assert!(world.run_system_once(hold_pressed).unwrap());
    assert!(world.run_system_once(hard_drop_pressed).unwrap());
    // 押し続けているだけの更新では、偽になる。
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
    assert!(!world.run_system_once(hold_pressed).unwrap());
    assert!(!world.run_system_once(hard_drop_pressed).unwrap());
}

#[test]
fn hard_drop_sends_hard_dropped_and_locked_with_the_same_mino() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    // 北向きの T は、行 5 から行 38 まで落ちて、ロックダウンが確定する。
    let landed = Mino::lock_down(t_at(38, 3));
    let dropped = world
        .resource_mut::<Messages<HardDropped>>()
        .drain()
        .collect::<Vec<_>>();
    assert_eq!(
        dropped,
        [HardDropped {
            from: t_at(5, 3),
            landed
        }]
    );
    let locked = world
        .resource_mut::<Messages<Locked>>()
        .drain()
        .collect::<Vec<_>>();
    assert_eq!(locked.len(), 1);
    assert_eq!(locked[0].mino, landed);
    assert_eq!(locked[0].cells, landed.cells());
}

#[test]
fn hard_dropped_is_not_sent_without_the_key_or_while_holding() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(world.resource::<Messages<HardDropped>>().len(), 0);
    // ホールドでは、固定の通知も出ない。
    assert_eq!(world.resource::<Messages<Locked>>().len(), 0);
}
