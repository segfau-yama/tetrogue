use super::fixtures::{board, board_with_bottom_six, bottom_i, config, next, spawned};
use crate::adapter_bevy::cui_old::legacy::models::board::Board;
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::models::{
    CuiBoard, CuiGameOver, CuiGravity, CuiHold, CuiMino, CuiNext,
};
use crate::adapter_bevy::cui_old::systems::{game_over_system, gravity_system, refill_system};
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

    fn spawn(&mut self, board: Board, mino: Mino, next: Next, hold: Hold) -> Entity {
        self.world
            .spawn((
                CuiBoard(board),
                CuiMino(mino),
                CuiNext(next),
                CuiHold(hold),
                CuiGravity(Timer::from_seconds(1.0, TimerMode::Repeating)),
            ))
            .id()
    }

    fn mino(&self, entity: Entity) -> Mino {
        self.world.get::<CuiMino>(entity).unwrap().0
    }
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
    // 1回の更新で落とすのは最大1マス。
    game.run(2500);
    assert_eq!(
        game.mino(entity).index,
        Index {
            i: 3,
            ..start.index
        }
    );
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
    let changes = game.run(1000);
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
    assert!(!game.world.get::<CuiHold>(entity).unwrap().0.used);
    assert_eq!(
        game.world.get::<CuiNext>(entity).unwrap().0,
        next(&[MinoKind::O])
    );
    assert_eq!(game.mino(entity), spawned(MinoKind::T));
}

#[test]
fn refill_system_fills_only_below_one_round() {
    let mut game = Game::new(refill_system);
    let six = [MinoKind::I; 6];
    let seven = [MinoKind::I; 7];
    let low = game.spawn(board(), spawned(MinoKind::T), next(&six), Hold::default());
    let full = game.spawn(board(), spawned(MinoKind::T), next(&seven), Hold::default());
    assert_eq!(game.run(0).next, 2);
    let low_next = &game.world.get::<CuiNext>(low).unwrap().0;
    assert_eq!(low_next.0.len(), 6 + MinoKind::ALL.len());
    assert_eq!(low_next.0[..6], six);
    assert_eq!(game.world.get::<CuiNext>(full).unwrap().0, next(&seven));
    // 7個以上あれば何もしない。
    assert_eq!(*game.run(0), Changes::default());
    assert_eq!(game.world.get::<CuiNext>(low).unwrap().0.0.len(), 13);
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
    assert!(game.world.get::<CuiGameOver>(blocked).is_some());
    assert!(game.world.get::<CuiGameOver>(playing).is_none());
    // ゲームオーバーの Entity は、タイマーが満了しても動かない。
    let before = game.mino(blocked);
    game.run(1000);
    assert_eq!(game.mino(blocked), before);
    assert_eq!(game.mino(playing).index.i, 2);
}
