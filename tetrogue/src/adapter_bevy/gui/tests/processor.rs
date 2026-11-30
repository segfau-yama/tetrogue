use super::fixtures::{board, board_with_bottom_six, bottom_i, config, next, spawned};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::gui::config::{BoardConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiGravity, GuiHold, GuiLockDown, GuiLocked, GuiMino, GuiNext, GuiShift,
    GuiSoftDrop, ShiftKeys,
};
use crate::adapter_bevy::gui::systems::{game_over_system, gravity_system, refill_system};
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
    board: Query<(), Changed<GuiBoard>>,
    mino: Query<(), Changed<GuiMino>>,
    next: Query<(), Changed<GuiNext>>,
    hold: Query<(), Changed<GuiHold>>,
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
        world.init_resource::<Messages<GuiLocked>>();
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

    fn spawn(&mut self, board: Board, mino: Mino, next: Next, hold: Hold) -> Entity {
        self.world
            .spawn((
                GuiBoard(board),
                GuiMino(mino),
                GuiNext(next),
                GuiHold(hold),
                GuiGravity(Timer::from_seconds(1.0, TimerMode::Repeating)),
                GuiShift::default(),
                GuiSoftDrop::default(),
                GuiLockDown::new(GuiMino(mino).lowest_row(), 15),
            ))
            .id()
    }

    fn set_soft_drop(&mut self, entity: Entity, pressed: bool) {
        *self.world.get_mut::<GuiSoftDrop>(entity).unwrap() = GuiSoftDrop(pressed);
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
        self.world.get::<GuiMino>(entity).unwrap().0
    }
}

/// 右キーを DAS が過ぎるまで押し続けた状態。
fn held_shift(handling: &HandlingConfig) -> GuiShift {
    let keys = ShiftKeys {
        right_held: true,
        right_pressed: true,
        ..ShiftKeys::default()
    };
    let (shift, _) = GuiShift::default().tick(keys, handling, Duration::ZERO);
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
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), Hold::default());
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
        game.mino(entity).index,
        Index {
            i: 2,
            ..start.index
        }
    );
    // 1回の更新で、満了した回数だけ落とす。
    game.run(2500);
    assert_eq!(
        game.mino(entity).index,
        Index {
            i: 4,
            ..start.index
        }
    );
}

#[test]
fn soft_drop_speeds_up_gravity_by_sdf() {
    let mut game = Game::new(gravity_system);
    game.set_handling(20.0, 0);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), Hold::default());
    game.run(0);
    // 押していないときは、通常の速さ。
    assert_eq!(*game.run(50), Changes::default());
    game.set_soft_drop(entity, true);
    // 50ms の20倍で1秒進み、1マス落ちる。
    game.run(0);
    assert_eq!(game.mino(entity).index.i, start.index.i);
    assert_eq!(
        *game.run(50),
        Changes {
            mino: 1,
            ..Changes::default()
        }
    );
    assert_eq!(game.mino(entity).index.i, start.index.i + 1);
    // 1回の更新で複数マス落ちる。
    game.run(150);
    assert_eq!(game.mino(entity).index.i, start.index.i + 4);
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
        Hold::default(),
    );
    let started = held_shift(&handling);
    game.world.entity_mut(entity).insert(started);
    game.run(0);
    game.set_soft_drop(entity, true);
    // 3回満了するが、落とせないので、残りは処理しない。猶予の間は固定しない。
    assert_eq!(game.run(150).next, 0);
    assert_eq!(game.mino(entity), bottom_i());
    // 接地してから500ms(実時間)で固定される。
    assert_eq!(game.run(500).next, 1);
    assert_eq!(game.mino(entity), spawned(MinoKind::T));
    assert_eq!(
        game.world.get::<GuiNext>(entity).unwrap().0,
        next(&[MinoKind::O])
    );
    // 固定のあとは、DCD で自動移動が止まる。
    let shift = *game.world.get::<GuiShift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

#[test]
fn infinite_soft_drop_lands_without_locking() {
    let mut game = Game::new(gravity_system);
    game.set_handling(0.0, 0);
    let entity = game.spawn(
        board(),
        spawned(MinoKind::T),
        next(&[MinoKind::O]),
        Hold::default(),
    );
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
    assert_eq!(game.mino(entity).index.i, 20);
    assert_eq!(game.world.get::<GuiBoard>(entity).unwrap().0, board());
    // ロックタイマーは実時間で進み、満了したときに固定される。
    assert_eq!(*game.run(499), Changes::default());
    let changes = game.run(1);
    assert_eq!((changes.board, changes.next), (1, 1));
    assert_eq!(game.mino(entity), spawned(MinoKind::O));
}

#[test]
fn gravity_system_finishes_turn_when_grounded() {
    let mut game = Game::new(gravity_system);
    let hold = Hold {
        kind: Some(MinoKind::L),
        used: true,
    };
    let entity = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        hold,
    );
    game.run(0);
    // 最初の更新で接地してタイマーが始まり、固定は猶予が過ぎたとき。
    assert_eq!(*game.run(499), Changes::default());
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
    assert_eq!(game.world.get::<GuiBoard>(entity).unwrap().0, board());
    assert!(!game.world.get::<GuiHold>(entity).unwrap().0.used);
    assert_eq!(
        game.world.get::<GuiNext>(entity).unwrap().0,
        next(&[MinoKind::O])
    );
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
        Hold::default(),
    );
    let started = held_shift(&handling);
    game.world.entity_mut(entity).insert(started);
    game.run(0);
    // 固定されるまで、自動移動は止まらない。
    assert_eq!(*game.world.get::<GuiShift>(entity).unwrap(), started);
    game.run(499);
    assert_eq!(*game.world.get::<GuiShift>(entity).unwrap(), started);
    game.run(1);
    let shift = *game.world.get::<GuiShift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

/// 残りの回数を使い切った、接地中の `GuiLockDown`。
fn spent_lock_down(row: i32) -> GuiLockDown {
    (0..=15).fold(GuiLockDown::new(row, 15), |lock, _| lock.moved(true))
}

#[test]
fn falling_below_lowest_row_restores_resets() {
    let mut game = Game::new(gravity_system);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), Hold::default());
    // 最も低い行が、いまの行と同じ。1マス落ちると、それより下になる。
    game.world
        .entity_mut(entity)
        .insert(spent_lock_down(start.index.i + 1));
    game.run(0);
    game.run(1000);
    assert_eq!(
        *game.world.get::<GuiLockDown>(entity).unwrap(),
        GuiLockDown::new(start.index.i + 2, 15)
    );
}

#[test]
fn infinite_soft_drop_restores_resets_for_the_landing_row() {
    let mut game = Game::new(gravity_system);
    game.set_handling(0.0, 0);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), Hold::default());
    game.world
        .entity_mut(entity)
        .insert(spent_lock_down(start.index.i + 1));
    game.set_soft_drop(entity, true);
    game.run(0);
    // 先に着地まで落ちた行(最下段)で、残りの回数が戻り、タイマーが始まる。
    assert_eq!(
        *game.world.get::<GuiLockDown>(entity).unwrap(),
        GuiLockDown::new(21, 15).moved(true)
    );
}

#[test]
fn falling_to_or_above_lowest_row_keeps_resets() {
    let mut game = Game::new(gravity_system);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), Hold::default());
    let spent = spent_lock_down(start.index.i + 5);
    game.world.entity_mut(entity).insert(spent);
    game.run(0);
    game.run(1000);
    assert_eq!(game.mino(entity).index.i, start.index.i + 1);
    // 接地していないのでタイマーだけが止まり、残りの回数は戻らない。
    assert_eq!(
        *game.world.get::<GuiLockDown>(entity).unwrap(),
        spent.tick(false, Duration::ZERO, Duration::ZERO).0
    );
}

#[test]
fn gravity_system_locks_at_once_without_delay() {
    let mut game = Game::new(gravity_system);
    game.world.insert_resource(BoardConfig {
        lock_delay_ms: 0,
        ..config()
    });
    game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        Hold::default(),
    );
    // 接地した最初の更新で固定される。
    assert_eq!(game.run(0).next, 1);
}

#[test]
fn gravity_system_renews_lock_down_after_locking() {
    let mut game = Game::new(gravity_system);
    let entity = game.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        Hold::default(),
    );
    game.run(0);
    game.run(500);
    // 固定のあとは、新しいミノの状態で新しく始まる。
    assert_eq!(
        *game.world.get::<GuiLockDown>(entity).unwrap(),
        GuiLockDown::new(spawned(MinoKind::T).index.i + 1, 15)
    );
}

#[test]
fn refill_system_fills_only_below_one_round() {
    let mut game = Game::new(refill_system);
    let six = [MinoKind::I; 6];
    let seven = [MinoKind::I; 7];
    let low = game.spawn(board(), spawned(MinoKind::T), next(&six), Hold::default());
    let full = game.spawn(board(), spawned(MinoKind::T), next(&seven), Hold::default());
    assert_eq!(game.run(0).next, 2);
    let low_next = &game.world.get::<GuiNext>(low).unwrap().0;
    assert_eq!(low_next.0.len(), 6 + MinoKind::ALL.len());
    assert_eq!(low_next.0[..6], six);
    assert_eq!(game.world.get::<GuiNext>(full).unwrap().0, next(&seven));
    // 7個以上あれば何もしない。
    assert_eq!(*game.run(0), Changes::default());
    assert_eq!(game.world.get::<GuiNext>(low).unwrap().0.0.len(), 13);
}

#[test]
fn game_over_system_marks_only_invalid_mino_and_stops_gravity() {
    let mut game = Game::new((game_over_system, gravity_system).chain());
    let queue = next(&[MinoKind::O]);
    let blocked = game.spawn(
        board_with_bottom_six(),
        Mino::new(MinoKind::I, Index { i: 20, j: 3 }),
        queue.clone(),
        Hold::default(),
    );
    let playing = game.spawn(board(), spawned(MinoKind::T), queue, Hold::default());
    game.run(0);
    assert!(game.world.get::<GuiGameOver>(blocked).is_some());
    assert!(game.world.get::<GuiGameOver>(playing).is_none());
    // ゲームオーバーの Entity は、タイマーが満了しても動かない。
    let before = game.mino(blocked);
    game.run(1000);
    assert_eq!(game.mino(blocked), before);
    assert_eq!(game.mino(playing).index.i, 2);
}
