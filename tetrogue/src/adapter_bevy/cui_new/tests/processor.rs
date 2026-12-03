use super::fixtures::{
    BOTTOM, board, board_with_bottom_six, bottom_i, config, held, lock_down_of, mino_at, next,
    spawned, with_lock_down,
};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{
    Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind,
};
use crate::adapter_bevy::cui_new::config::HandlingConfig;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiGravity, CuiHold, CuiMino, CuiNext, CuiShift, CuiSoftDrop, ShiftKeys,
};
use crate::adapter_bevy::cui_new::systems::{game_over_system, gravity_system, refill_system};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;
use std::time::Duration;

/// 直前の実行で Changed になった Component の数。
#[derive(Resource, Default, Debug, PartialEq, Eq)]
struct Changes {
    board: usize,
    mino: usize,
    next: usize,
    hold: usize,
}

fn detect_changes(
    mut changes: ResMut<Changes>,
    board: Query<(), Changed<CuiBoard>>,
    mino: Query<(), Changed<CuiMino>>,
    next: Query<(), Changed<CuiNext>>,
    hold: Query<(), Changed<CuiHold>>,
) {
    *changes = Changes {
        board: board.iter().count(),
        mino: mino.iter().count(),
        next: next.iter().count(),
        hold: hold.iter().count(),
    };
}

/// system と変更検知を並べた Schedule を持つ、テスト用の世界。
struct Game {
    world: World,
    schedule: Schedule,
}

impl Game {
    fn new<M>(systems: impl IntoScheduleConfigs<ScheduleSystem, M>) -> Self {
        let mut world = World::new();
        world.insert_resource(config());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(HandlingConfig::load());
        world.init_resource::<Changes>();
        let mut schedule = Schedule::default();
        schedule.add_systems((systems, detect_changes).chain());
        Self { world, schedule }
    }

    /// 時間を進めて Schedule を1回実行する。
    fn run(&mut self, millis: u64) -> &Changes {
        self.world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        self.schedule.run(&mut self.world);
        self.world.resource::<Changes>()
    }

    fn spawn(&mut self, board: Board, mino: Mino, next: Vec<Mino>, hold: Vec<Mino>) -> Entity {
        self.world
            .spawn((
                CuiBoard(board),
                CuiMino(mino),
                CuiNext(next),
                CuiHold(hold),
                CuiGravity(Timer::from_seconds(1.0, TimerMode::Repeating)),
                CuiShift::default(),
                CuiSoftDrop::default(),
            ))
            .id()
    }

    fn set_soft_drop(&mut self, entity: Entity, pressed: bool) {
        *self.world.get_mut::<CuiSoftDrop>(entity).unwrap() = CuiSoftDrop(pressed);
    }

    /// SDF を変えた設定を入れる。
    fn set_handling(&mut self, sdf: f32, dcd_ms: u32) {
        self.world.insert_resource(HandlingConfig {
            sdf,
            dcd_ms,
            ..HandlingConfig::load()
        });
    }

    fn mino(&self, entity: Entity) -> Mino {
        self.world.get::<CuiMino>(entity).unwrap().0
    }
}

/// 右キーを DAS が過ぎるまで押し続けた状態。
fn held_shift(handling: &HandlingConfig) -> CuiShift {
    let keys = ShiftKeys {
        right_held: true,
        right_pressed: true,
        ..ShiftKeys::default()
    };
    let (shift, _) = CuiShift::default().tick(keys, handling, Duration::ZERO);
    let keys = ShiftKeys {
        right_pressed: false,
        ..keys
    };
    shift.tick(keys, handling, Duration::from_millis(200)).0
}

#[test]
fn gravity_system_waits_for_timer_then_drops_one_row() {
    let mut game = Game::new(gravity_system);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), vec![]);
    game.run(0);
    assert_eq!(*game.run(500), Changes::default());
    assert_eq!(game.mino(entity), start);
    // 満了したときは、ミノだけが変わる。
    assert_eq!(
        *game.run(500),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    assert_eq!(
        game.mino(entity).index(),
        Index {
            i: start.index().i + 1,
            ..start.index()
        }
    );
    // 1回の更新で、満了した回数だけ落とす。
    game.run(2500);
    assert_eq!(
        game.mino(entity).index(),
        Index {
            i: start.index().i + 3,
            ..start.index()
        }
    );
}

#[test]
fn soft_drop_speeds_up_gravity_by_sdf() {
    let mut game = Game::new(gravity_system);
    game.set_handling(20.0, 0);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), vec![]);
    game.run(0);
    // 押していないときは、通常の速さ。
    assert_eq!(*game.run(50), Changes::default());
    game.set_soft_drop(entity, true);
    // 50ms の20倍で1秒進み、1マス落ちる。
    game.run(0);
    assert_eq!(game.mino(entity).index().i, start.index().i);
    assert_eq!(
        *game.run(50),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    assert_eq!(game.mino(entity).index().i, start.index().i + 1);
    // 1回の更新で複数マス落ちる。
    game.run(150);
    assert_eq!(game.mino(entity).index().i, start.index().i + 4);
}

#[test]
fn soft_drop_locks_and_skips_rest_of_tick() {
    let mut game = Game::new(gravity_system);
    game.set_handling(20.0, 100);
    let handling = *game.world.resource::<HandlingConfig>();
    let entity = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    let started = held_shift(&handling);
    game.world.entity_mut(entity).insert(started);
    game.run(0);
    game.set_soft_drop(entity, true);
    // 3回満了するが、落とせないので、残りは処理しない。カウントダウンの間は固定しない。
    assert_eq!(game.run(150).next, 0);
    assert_eq!(game.mino(entity).index(), bottom_i().index());
    // 接地中の実時間(150ms)だけ、タイマーが減る。
    assert_eq!(
        lock_down_of(&game.mino(entity)),
        (
            LOCK_DOWN_COUNT,
            LOCK_DOWN_TIME - Duration::from_millis(150),
            None
        )
    );
    // 接地してから合計 500ms(実時間)で、タイマーが 0 になって固定される。
    assert_eq!(game.run(350).next, 1);
    assert_eq!(game.mino(entity), spawned(MinoKind::T));
    // 残りの O が先頭になり、1巡分が補充されている。
    let queue = &game.world.get::<CuiNext>(entity).unwrap().0;
    assert_eq!(queue[0], next(&[MinoKind::O])[0]);
    assert_eq!(queue.len(), 1 + MinoKind::ALL.len());
    // 固定のあとは、DCD で自動移動が止まる。
    let shift = *game.world.get::<CuiShift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

#[test]
fn infinite_soft_drop_lands_without_locking() {
    let mut game = Game::new(gravity_system);
    game.set_handling(0.0, 0);
    let entity = game.spawn(board(), spawned(MinoKind::T), next(&[MinoKind::O]), vec![]);
    game.run(0);
    game.set_soft_drop(entity, true);
    // 着地するまで落ちるが、固定はしない。
    assert_eq!(
        *game.run(0),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    assert_eq!(game.mino(entity).index().i, BOTTOM - 1);
    assert_eq!(game.world.get::<CuiBoard>(entity).unwrap().0, board());
    // ロックダウンのタイマーは実時間で進み、0 になったときに固定される。
    assert_eq!(
        *game.run(499),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    let changes = game.run(1);
    assert_eq!((changes.board, changes.next), (1, 1));
    assert_eq!(game.mino(entity), spawned(MinoKind::O));
}

#[test]
fn gravity_system_finishes_turn_when_grounded() {
    let mut game = Game::new(gravity_system);
    let hold = vec![held(MinoKind::L, true)];
    let entity = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        hold,
    );
    game.run(0);
    // 接地している間は毎回タイマーが進み(ミノだけが変わる)、固定はタイマーが 0 になったとき。
    assert_eq!(
        *game.run(499),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    let changes = game.run(1);
    assert_eq!(
        *changes,
        Changes {
            board: 1,
            mino: 1,
            next: 1,
            hold: 1
        }
    );
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(game.world.get::<CuiBoard>(entity).unwrap().0, board());
    assert_eq!(
        game.world.get::<CuiHold>(entity).unwrap().0,
        [held(MinoKind::L, false)]
    );
    // 残りの O が先頭になり、1巡分が補充されている。
    let queue = &game.world.get::<CuiNext>(entity).unwrap().0;
    assert_eq!(queue[0], next(&[MinoKind::O])[0]);
    assert_eq!(queue.len(), 1 + MinoKind::ALL.len());
    assert_eq!(game.mino(entity), spawned(MinoKind::T));
}

#[test]
fn gravity_system_cuts_shift_when_locking() {
    let mut game = Game::new(gravity_system);
    game.set_handling(20.0, 100);
    let handling = *game.world.resource::<HandlingConfig>();
    let entity = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    let started = held_shift(&handling);
    game.world.entity_mut(entity).insert(started);
    game.run(0);
    // 固定されるまで、自動移動は止まらない。
    assert_eq!(*game.world.get::<CuiShift>(entity).unwrap(), started);
    game.run(499);
    assert_eq!(*game.world.get::<CuiShift>(entity).unwrap(), started);
    game.run(1);
    let shift = *game.world.get::<CuiShift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

#[test]
fn gravity_system_ticks_lock_down_only_while_grounded() {
    let mut game = Game::new(gravity_system);
    let in_air = game.spawn(board(), spawned(MinoKind::T), next(&[MinoKind::O]), vec![]);
    let grounded = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    game.run(100);
    // 空中のミノは、タイマーが進まない。接地しているミノだけが進む。
    assert_eq!(
        lock_down_of(&game.mino(in_air)),
        (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None)
    );
    assert_eq!(
        lock_down_of(&game.mino(grounded)),
        (
            LOCK_DOWN_COUNT,
            LOCK_DOWN_TIME - Duration::from_millis(100),
            None
        )
    );
}

#[test]
fn gravity_system_locks_at_once_when_lock_down_is_confirmed() {
    // 回数が 0(やり直しを使い切った)で接地しているミノは、時間が進まなくても、最初の更新で固定される。
    let mut game = Game::new(gravity_system);
    let confirmed = with_lock_down(bottom_i(), 0, LOCK_DOWN_TIME);
    game.spawn(
        board_with_bottom_six(),
        confirmed,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    assert_eq!(game.run(0).next, 1);
}

#[test]
fn gravity_system_does_not_lock_confirmed_mino_in_the_air() {
    // 回数が 0 でも、空中のミノは固定しない(接地するまで落ちる)。
    let mut game = Game::new(gravity_system);
    let confirmed = with_lock_down(mino_at(MinoKind::T, 5, 3), 0, LOCK_DOWN_TIME);
    let entity = game.spawn(board(), confirmed, next(&[MinoKind::O]), vec![]);
    game.run(0);
    let changes = game.run(1000);
    assert_eq!((changes.board, changes.next), (0, 0));
    assert_eq!(game.mino(entity).index().i, 6);
}

#[test]
fn gravity_system_locks_when_timer_runs_out_even_with_resets_left() {
    let mut game = Game::new(gravity_system);
    let nearly = with_lock_down(bottom_i(), 9, Duration::from_millis(10));
    game.spawn(
        board_with_bottom_six(),
        nearly,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    assert_eq!(game.run(9).next, 0);
    assert_eq!(game.run(1).next, 1);
}

#[test]
fn gravity_system_starts_new_lock_down_after_locking() {
    let mut game = Game::new(gravity_system);
    let entity = game.spawn(
        board_with_bottom_six(),
        with_lock_down(bottom_i(), 0, LOCK_DOWN_TIME),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    // 固定のあとは、新しいミノが、回数 16・タイマー 0.5 秒で始まる。
    assert_eq!(
        lock_down_of(&game.mino(entity)),
        (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None)
    );
    assert_eq!(game.mino(entity), spawned(MinoKind::T));
}

#[test]
fn refill_system_fills_only_below_one_round() {
    let mut game = Game::new(refill_system);
    let six = [MinoKind::I; 6];
    let seven = [MinoKind::I; 7];
    let low = game.spawn(board(), spawned(MinoKind::T), next(&six), vec![]);
    let full = game.spawn(board(), spawned(MinoKind::T), next(&seven), vec![]);
    assert_eq!(game.run(0).next, 2);
    let low_next = &game.world.get::<CuiNext>(low).unwrap().0;
    assert_eq!(low_next.len(), 6 + MinoKind::ALL.len());
    assert_eq!(low_next[..6], next(&six));
    assert_eq!(game.world.get::<CuiNext>(full).unwrap().0, next(&seven));
    // 7個以上あれば何もしない。
    assert_eq!(*game.run(0), Changes::default());
    assert_eq!(game.world.get::<CuiNext>(low).unwrap().0.len(), 13);
}

#[test]
fn game_over_system_marks_only_invalid_mino_and_stops_gravity() {
    let mut game = Game::new((game_over_system, gravity_system).chain());
    let queue = next(&[MinoKind::O]);
    let blocked = game.spawn(
        board_with_bottom_six(),
        mino_at(MinoKind::I, BOTTOM - 1, 3),
        queue.clone(),
        vec![],
    );
    let playing = game.spawn(board(), spawned(MinoKind::T), queue, vec![]);
    game.run(0);
    assert!(game.world.get::<CuiGameOver>(blocked).is_some());
    assert!(game.world.get::<CuiGameOver>(playing).is_none());
    // ゲームオーバーの Entity は、タイマーが満了しても動かない。
    let before = game.mino(blocked);
    game.run(1000);
    assert_eq!(game.mino(blocked), before);
    assert_eq!(
        game.mino(playing).index().i,
        spawned(MinoKind::T).index().i + 1
    );
}
