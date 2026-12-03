use crate::game_fixtures::{
    BOTTOM, block, board, board_with_bottom_six, bottom_i, config, edited, held, lock_down_of,
    mino_at, next, spawn_mino, spawned, t_at, with_lock_down,
};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::adapter_bevy::core::components::{GameOver, Gravity, Shift, ShiftKeys, SoftDrop};
use tetrogue::adapter_bevy::core::config::HandlingConfig;
use tetrogue::adapter_bevy::core::events::{LockResult, Locked};
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{
    Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
};
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;
use tetrogue::adapter_bevy::core::systems::{
    game_over_system, gravity_system, lock_system, refill_system,
};
use tetrogue::tetris_core::models::mino::MinoModel;

/// 直前の実行で Changed になった Component。ミノは、状態(move・next・hold)ごとに、1つでも Changed になったか。
#[derive(Resource, Default, Debug, PartialEq, Eq)]
struct Changes {
    board: bool,
    mino: bool,
    next: bool,
    hold: bool,
}

fn detect_changes(
    mut changes: ResMut<Changes>,
    board: Query<(), Changed<Board>>,
    minos: Query<&Mino, Changed<Mino>>,
) {
    let changed =
        |is_state: fn(&MinoState) -> bool| minos.iter().any(|mino| is_state(&mino.state()));
    *changes = Changes {
        board: !board.is_empty(),
        mino: changed(|state| matches!(state, MinoState::Move { .. })),
        next: changed(|state| matches!(state, MinoState::Next { .. })),
        hold: changed(|state| matches!(state, MinoState::Hold { .. })),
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
        world.init_resource::<Messages<Locked>>();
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

    /// プレイヤーの Entity と、ミノの Entity(`mino`、`next`、`hold`)を作る。プレイヤーの Entity を返す。
    fn spawn(&mut self, board: Board, mino: Mino, next: Vec<Mino>, hold: Vec<Mino>) -> Entity {
        [vec![mino], next, hold]
            .concat()
            .into_iter()
            .for_each(|mino| {
                spawn_mino(&mut self.world, mino);
            });
        self.world
            .spawn((
                board,
                ScoreBoard::default(),
                Gravity(Timer::from_seconds(1.0, TimerMode::Repeating)),
                Shift::default(),
                SoftDrop::default(),
            ))
            .id()
    }

    fn set_soft_drop(&mut self, entity: Entity, pressed: bool) {
        *self.world.get_mut::<SoftDrop>(entity).unwrap() = SoftDrop(pressed);
    }

    /// SDF を変えた設定を入れる。
    fn set_handling(&mut self, sdf: f32, dcd_ms: u32) {
        self.world.insert_resource(HandlingConfig {
            sdf,
            dcd_ms,
            ..HandlingConfig::load()
        });
    }

    /// 状態が `is_state` のミノ。
    fn minos(&mut self, is_state: fn(&MinoState) -> bool) -> Vec<Mino> {
        self.world
            .query::<&Mino>()
            .iter(&self.world)
            .copied()
            .filter(|mino| is_state(&mino.state()))
            .collect()
    }

    /// 操作中のミノ。
    fn mino(&mut self) -> Mino {
        self.minos(|state| matches!(state, MinoState::Move { .. }))[0]
    }

    /// next 状態のミノ。順番(count)の小さい順。
    fn next(&mut self) -> Vec<Mino> {
        let waiting = self.minos(|state| matches!(state, MinoState::Next { .. }));
        (0..waiting.len() as u32)
            .filter_map(|count| {
                waiting
                    .iter()
                    .copied()
                    .find(|mino| mino.state() == MinoState::Next { count })
            })
            .collect()
    }

    fn hold(&mut self) -> Vec<Mino> {
        self.minos(|state| matches!(state, MinoState::Hold { .. }))
    }

    /// これまでに出た `Locked` を取り出す。
    fn locked(&mut self) -> Vec<Locked> {
        self.world
            .resource_mut::<Messages<Locked>>()
            .drain()
            .collect()
    }

    fn board(&mut self) -> Board {
        self.world
            .query::<&Board>()
            .single(&self.world)
            .unwrap()
            .clone()
    }
}

/// 右キーを DAS が過ぎるまで押し続けた状態。
fn held_shift(handling: &HandlingConfig) -> Shift {
    let keys = ShiftKeys {
        right_held: true,
        right_pressed: true,
        ..ShiftKeys::default()
    };
    let (shift, _) = Shift::default().tick(keys, handling, Duration::ZERO);
    let keys = ShiftKeys {
        right_pressed: false,
        ..keys
    };
    shift.tick(keys, handling, Duration::from_millis(200)).0
}

#[test]
fn gravity_system_waits_for_timer_then_drops_one_row() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    let start = spawned(MinoKind::T);
    game.spawn(board(), start, next(&[MinoKind::O]), vec![]);
    game.run(0);
    assert_eq!(*game.run(500), Changes::default());
    assert_eq!(game.mino(), start);
    // 満了したときは、ミノだけが変わる。
    assert_eq!(
        *game.run(500),
        Changes {
            mino: true,
            ..Changes::default()
        }
    );
    assert_eq!(
        game.mino().index(),
        Index {
            i: start.index().i + 1,
            ..start.index()
        }
    );
    // 1回の更新で、満了した回数だけ落とす。
    game.run(2500);
    assert_eq!(
        game.mino().index(),
        Index {
            i: start.index().i + 3,
            ..start.index()
        }
    );
}

#[test]
fn soft_drop_speeds_up_gravity_by_sdf() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    game.set_handling(20.0, 0);
    let start = spawned(MinoKind::T);
    let entity = game.spawn(board(), start, next(&[MinoKind::O]), vec![]);
    game.run(0);
    // 押していないときは、通常の速さ。
    assert_eq!(*game.run(50), Changes::default());
    game.set_soft_drop(entity, true);
    // 50ms の20倍で1秒進み、1マス落ちる。
    game.run(0);
    assert_eq!(game.mino().index().i, start.index().i);
    assert_eq!(
        *game.run(50),
        Changes {
            mino: true,
            ..Changes::default()
        }
    );
    assert_eq!(game.mino().index().i, start.index().i + 1);
    // 1回の更新で複数マス落ちる。
    game.run(150);
    assert_eq!(game.mino().index().i, start.index().i + 4);
}

#[test]
fn soft_drop_locks_and_skips_rest_of_tick() {
    let mut game = Game::new((gravity_system, lock_system).chain());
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
    assert!(!game.run(150).next);
    assert_eq!(game.mino().index(), bottom_i().index());
    // 接地中の実時間(150ms)だけ、タイマーが減る。
    assert_eq!(
        lock_down_of(&game.mino()),
        (
            LOCK_DOWN_COUNT,
            LOCK_DOWN_TIME - Duration::from_millis(150),
            None
        )
    );
    // 接地してから合計 500ms(実時間)で、タイマーが 0 になって固定される。
    assert!(game.run(350).next);
    assert_eq!(game.mino(), spawned(MinoKind::T));
    // 残りの O が先頭になり、1巡分が補充されている。
    let queue = game.next();
    assert_eq!(queue[0], next(&[MinoKind::O])[0]);
    assert_eq!(queue.len(), 1 + MinoKind::ALL.len());
    // 固定のあとは、DCD で自動移動が止まる。
    let shift = *game.world.get::<Shift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

#[test]
fn infinite_soft_drop_lands_without_locking() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    game.set_handling(0.0, 0);
    let entity = game.spawn(board(), spawned(MinoKind::T), next(&[MinoKind::O]), vec![]);
    game.run(0);
    game.set_soft_drop(entity, true);
    // 着地するまで落ちるが、固定はしない。
    assert_eq!(
        *game.run(0),
        Changes {
            mino: true,
            ..Changes::default()
        }
    );
    assert_eq!(game.mino().index().i, BOTTOM - 1);
    assert_eq!(game.board(), board());
    // ロックダウンのタイマーは実時間で進み、0 になったときに固定される。
    assert_eq!(
        *game.run(499),
        Changes {
            mino: true,
            ..Changes::default()
        }
    );
    let changes = game.run(1);
    assert_eq!((changes.board, changes.next), (true, true));
    assert_eq!(game.mino(), spawned(MinoKind::O));
}

#[test]
fn gravity_system_finishes_turn_when_grounded() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    let hold = vec![held(MinoKind::L, true)];
    game.spawn(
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
            mino: true,
            ..Changes::default()
        }
    );
    let changes = game.run(1);
    assert_eq!(
        *changes,
        Changes {
            board: true,
            mino: true,
            next: true,
            hold: true
        }
    );
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(game.board(), board());
    assert_eq!(game.hold(), [held(MinoKind::L, false)]);
    // 残りの O が先頭になり、1巡分が補充されている。
    let queue = game.next();
    assert_eq!(queue[0], next(&[MinoKind::O])[0]);
    assert_eq!(queue.len(), 1 + MinoKind::ALL.len());
    assert_eq!(game.mino(), spawned(MinoKind::T));
}

#[test]
fn gravity_system_cuts_shift_when_locking() {
    let mut game = Game::new((gravity_system, lock_system).chain());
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
    assert_eq!(*game.world.get::<Shift>(entity).unwrap(), started);
    game.run(499);
    assert_eq!(*game.world.get::<Shift>(entity).unwrap(), started);
    game.run(1);
    let shift = *game.world.get::<Shift>(entity).unwrap();
    assert_ne!(shift, started);
    assert_eq!(shift, started.cut(&handling));
}

#[test]
fn gravity_system_ticks_lock_down_only_while_grounded() {
    // 空中のミノは、タイマーが進まない。接地しているミノだけが進む。
    let mut in_air = Game::new(gravity_system);
    in_air.spawn(board(), spawned(MinoKind::T), next(&[MinoKind::O]), vec![]);
    in_air.run(0);
    in_air.run(100);
    assert_eq!(
        lock_down_of(&in_air.mino()),
        (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None)
    );
    let mut grounded = Game::new(gravity_system);
    grounded.spawn(
        board_with_bottom_six(),
        bottom_i(),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    grounded.run(0);
    grounded.run(100);
    assert_eq!(
        lock_down_of(&grounded.mino()),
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
    let mut game = Game::new((gravity_system, lock_system).chain());
    let confirmed = with_lock_down(bottom_i(), 0, LOCK_DOWN_TIME);
    game.spawn(
        board_with_bottom_six(),
        confirmed,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    assert!(game.run(0).next);
}

#[test]
fn gravity_system_does_not_lock_confirmed_mino_in_the_air() {
    // 回数が 0 でも、空中のミノは固定しない(接地するまで落ちる)。
    let mut game = Game::new((gravity_system, lock_system).chain());
    let confirmed = with_lock_down(mino_at(MinoKind::T, 5, 3), 0, LOCK_DOWN_TIME);
    game.spawn(board(), confirmed, next(&[MinoKind::O]), vec![]);
    game.run(0);
    let changes = game.run(1000);
    assert_eq!((changes.board, changes.next), (false, false));
    assert_eq!(game.mino().index().i, 6);
}

#[test]
fn gravity_system_locks_when_timer_runs_out_even_with_resets_left() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    let nearly = with_lock_down(bottom_i(), 9, Duration::from_millis(10));
    game.spawn(
        board_with_bottom_six(),
        nearly,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    assert!(!game.run(9).next);
    assert!(game.run(1).next);
}

#[test]
fn gravity_system_starts_new_lock_down_after_locking() {
    let mut game = Game::new((gravity_system, lock_system).chain());
    game.spawn(
        board_with_bottom_six(),
        with_lock_down(bottom_i(), 0, LOCK_DOWN_TIME),
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    // 固定のあとは、新しいミノが、回数 16・タイマー 0.5 秒で始まる。
    assert_eq!(
        lock_down_of(&game.mino()),
        (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None)
    );
    assert_eq!(game.mino(), spawned(MinoKind::T));
}

#[test]
fn refill_system_fills_only_below_one_round() {
    let six = [MinoKind::I; 6];
    let seven = [MinoKind::I; 7];
    let mut low = Game::new(refill_system);
    low.spawn(board(), spawned(MinoKind::T), next(&six), vec![]);
    assert!(low.run(0).next);
    let low_next = low.next();
    assert_eq!(low_next.len(), 6 + MinoKind::ALL.len());
    assert_eq!(low_next[..6], next(&six));
    // 7個以上あれば何もしない。
    assert_eq!(*low.run(0), Changes::default());
    assert_eq!(low.next().len(), 13);
    let mut full = Game::new(refill_system);
    full.spawn(board(), spawned(MinoKind::T), next(&seven), vec![]);
    full.run(0);
    assert_eq!(full.next(), next(&seven));
}

#[test]
fn game_over_system_marks_only_invalid_mino_and_stops_gravity() {
    let queue = next(&[MinoKind::O]);
    let mut blocked = Game::new((game_over_system, gravity_system).chain());
    let blocked_player = blocked.spawn(
        board_with_bottom_six(),
        mino_at(MinoKind::I, BOTTOM - 1, 3),
        queue.clone(),
        vec![],
    );
    let mut playing = Game::new((game_over_system, gravity_system).chain());
    let playing_player = playing.spawn(board(), spawned(MinoKind::T), queue, vec![]);
    blocked.run(0);
    playing.run(0);
    assert!(blocked.world.get::<GameOver>(blocked_player).is_some());
    assert!(playing.world.get::<GameOver>(playing_player).is_none());
    // ゲームオーバーの Entity は、タイマーが満了しても動かない。
    let before = blocked.mino();
    blocked.run(1000);
    assert_eq!(blocked.mino(), before);
    playing.run(1000);
    assert_eq!(playing.mino().index().i, spawned(MinoKind::T).index().i + 1);
}

/// ロックダウンを確定させた(固定できる)ミノ。
fn confirmed(mino: Mino) -> Mino {
    Mino::lock_down(mino)
}

#[test]
fn lock_system_locks_clears_unlocks_and_spawns() {
    let mut game = Game::new(lock_system);
    let entity = game.spawn(
        board_with_bottom_six(),
        confirmed(bottom_i()),
        next(&[MinoKind::T, MinoKind::O]),
        vec![held(MinoKind::L, true)],
    );
    game.run(0);
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(game.board(), board());
    assert_eq!(game.hold(), [held(MinoKind::L, false)]);
    assert_eq!(game.mino(), spawned(MinoKind::T));
    // 固定したミノの Entity はなくなり、操作中のミノは1つだけ。
    assert_eq!(
        game.minos(|state| matches!(state, MinoState::Move { .. }))
            .len(),
        1
    );
    // Next は、補充して1個出したので、残りの O と1巡分になり、カウントが詰まっている。
    let waiting = game.next();
    assert_eq!(waiting.len(), 1 + MinoKind::ALL.len());
    assert_eq!(waiting[0], next(&[MinoKind::O])[0]);
    assert_eq!(
        waiting.iter().map(|mino| mino.state()).collect::<Vec<_>>(),
        (0..8)
            .map(|count| MinoState::Next { count })
            .collect::<Vec<_>>()
    );
    // 1ライン消去(レベル 1 の 100 点)で盤面が空になったので、パーフェクトクリア(800 点)も入る。
    let score_board = *game.world.get::<ScoreBoard>(entity).unwrap();
    assert_eq!(
        (
            score_board.score(),
            score_board.lines(),
            score_board.perfect_clear()
        ),
        (900, 1, true)
    );
    assert!(game.world.get::<GameOver>(entity).is_none());
}

#[test]
fn lock_system_does_nothing_until_lock_down_is_confirmed() {
    // 回数が残っているミノは固定しない。何も変えない。
    let unconfirmed = with_lock_down(bottom_i(), 1, Duration::from_millis(100));
    let mut game = Game::new(lock_system);
    let entity = game.spawn(
        board_with_bottom_six(),
        unconfirmed,
        next(&[MinoKind::T, MinoKind::O]),
        vec![held(MinoKind::L, true)],
    );
    assert_eq!(
        *game.run(0),
        Changes {
            board: true,
            mino: true,
            next: true,
            hold: true,
        }
    );
    // 最初の実行は追加のため、すべて Changed。2回目は何も変わらない。
    assert_eq!(*game.run(0), Changes::default());
    assert_eq!(game.board(), board_with_bottom_six());
    assert_eq!(game.mino(), unconfirmed);
    assert_eq!(game.hold(), [held(MinoKind::L, true)]);
    assert_eq!(game.next(), next(&[MinoKind::T, MinoKind::O]));
    assert_eq!(
        *game.world.get::<ScoreBoard>(entity).unwrap(),
        ScoreBoard::default()
    );
}

/// `t_at(37, 3)` の4マスだけを空けて、その上下2行(行 37・38)を埋め、
/// 行 39 の真下の3マスにも置いて、その T が動けないようにした盤面。
fn board_with_tight_slot() -> Board {
    let slot = t_at(37, 3).cells();
    edited(&board(), |i, j, cell| {
        let at = Index { i, j };
        let filled = ((37..=38).contains(&i) && !slot.contains(&at))
            || (i == BOTTOM && (3..=5).contains(&j));
        if filled { block(MinoKind::Z) } else { cell }
    })
}

#[test]
fn lock_system_passes_spin_of_rotated_mino_to_the_score() {
    let score = |mino: Mino| {
        let mut game = Game::new(lock_system);
        let entity = game.spawn(
            board_with_tight_slot(),
            confirmed(mino),
            next(&[MinoKind::O]),
            vec![],
        );
        game.run(0);
        *game.world.get::<ScoreBoard>(entity).unwrap()
    };
    let t = t_at(37, 3);
    // 動けない位置で、直前の操作が回転なら、スピンとして 2 ライン分(スピンの表の 1200 点)が入る。
    let rotated = score(Mino::rotate_cw(Mino::rotate_ccw(t)));
    assert_eq!(
        (rotated.score(), rotated.lines(), rotated.spin()),
        (1200, 2, true)
    );
    // 回転でなければ、通常の 2 ライン(300 点)。
    let plain = score(t);
    assert_eq!(
        (plain.score(), plain.lines(), plain.spin()),
        (300, 2, false)
    );
}

#[test]
fn lock_system_game_over_only_above_the_visible_rows() {
    // 接地するように、ミノの真下を1行埋める。
    let grounded = |mino: Mino| {
        let cells = mino.cells();
        edited(&board(), |i, j, cell| {
            let below = cells.iter().any(|at| at.i + 1 == i && at.j == j);
            if below && !cells.contains(&Index { i, j }) {
                block(MinoKind::Z)
            } else {
                cell
            }
        })
    };
    let locked_out = |mino: Mino| {
        let mut game = Game::new(lock_system);
        let entity = game.spawn(
            grounded(mino),
            confirmed(mino),
            next(&[MinoKind::O]),
            vec![],
        );
        game.run(0);
        game.world.get::<GameOver>(entity).is_some()
    };
    // 隠し行(上から20行)に収まる O は、ロックアウト。
    assert!(locked_out(mino_at(MinoKind::O, 18, 3)));
    assert!(!locked_out(mino_at(MinoKind::O, 19, 3)));
}

#[test]
fn lock_system_does_not_lock_confirmed_mino_in_the_air() {
    let mut game = Game::new(lock_system);
    game.spawn(
        board(),
        confirmed(mino_at(MinoKind::T, 5, 3)),
        next(&[MinoKind::O]),
        vec![],
    );
    game.run(0);
    assert!(!game.run(0).board);
    assert_eq!(game.board(), board());
}

#[test]
fn lock_system_sends_locked_with_cells_rows_and_result() {
    let mut game = Game::new(lock_system);
    let locking = confirmed(bottom_i());
    game.spawn(
        board_with_bottom_six(),
        locking,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    // 最下段が揃って消え、盤面が空になる。レベル 1 の 1 ライン消去(100 点)と Perfect Clear(800 点)。
    assert_eq!(
        game.locked(),
        [Locked {
            mino: locking,
            cells: locking.cells(),
            rows: vec![BOTTOM as usize],
            result: LockResult {
                spin: false,
                lines: 1,
                back_to_back: false,
                ren: 0,
                perfect_clear: true,
                points: 900,
            },
        }]
    );
    // 1回の固定につき1度だけ。
    game.run(0);
    assert_eq!(game.locked(), []);
}

#[test]
fn lock_system_sends_locked_without_clear_when_no_row_is_completed() {
    let mut game = Game::new(lock_system);
    let locking = confirmed(mino_at(MinoKind::T, BOTTOM - 1, 3));
    game.spawn(board(), locking, next(&[MinoKind::O]), vec![]);
    game.run(0);
    assert_eq!(
        game.locked(),
        [Locked {
            mino: locking,
            cells: locking.cells(),
            rows: vec![],
            result: LockResult::default(),
        }]
    );
}

#[test]
fn lock_system_sends_spin_and_rows_of_the_cleared_lines() {
    let mut game = Game::new(lock_system);
    let t = t_at(37, 3);
    let locking = confirmed(Mino::rotate_cw(Mino::rotate_ccw(t)));
    game.spawn(
        board_with_tight_slot(),
        locking,
        next(&[MinoKind::O]),
        vec![],
    );
    game.run(0);
    let locked = game.locked();
    assert_eq!(locked.len(), 1);
    // 隠し行も数えた、消去前の盤面での番号。
    assert_eq!(locked[0].rows, [37, 38]);
    assert_eq!(
        locked[0].result,
        LockResult {
            spin: true,
            lines: 2,
            back_to_back: false,
            ren: 0,
            perfect_clear: false,
            points: 1200,
        }
    );
}

#[test]
fn lock_system_sends_nothing_until_lock_down_is_confirmed() {
    let mut game = Game::new(lock_system);
    let unconfirmed = with_lock_down(bottom_i(), 1, Duration::from_millis(100));
    game.spawn(
        board_with_bottom_six(),
        unconfirmed,
        next(&[MinoKind::T, MinoKind::O]),
        vec![],
    );
    game.run(0);
    assert_eq!(game.locked(), []);
}
