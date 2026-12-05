use crate::fixtures::{
    app, battle_app, battle_app_with_relics, block, block_spawn, board_of, bout_of, cells, edited,
    empty_board, enemy_of, frame, frame_held, go, grounded_t, health_of, is_defeated, kill_enemy,
    life_of, locked, player, put, queue_of, remove_moving, run_of, score_of, set_bar, set_board,
    set_life, set_queue, set_score, state_of, tap, wait, win_and_skip,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::battle::component::{AttackQueue, CountedScore, VICTORY_PAUSE};
use tetrogue::game::board::component::{DefeatCause, Defeated};
use tetrogue::game::core::models::board::{Board, GARBAGE};
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::enemy::component::{AttackBar, EnemyStats};
use tetrogue::game::shared::message::{Attacked, BattleWon, LockResult, Locked, RunEnded};
use tetrogue::game::shared::schedule::AppState;

const POINTS: u64 = 200;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn garbage_in_row(board: &Board, row: usize) -> usize {
    board.rows()[row]
        .iter()
        .filter(|cell| cell.re == GARBAGE)
        .count()
}

fn garbage_total(board: &Board) -> usize {
    (0..board.rows().len())
        .map(|row| garbage_in_row(board, row))
        .sum()
}

fn defeat_cause(app: &mut App) -> Option<DefeatCause> {
    let world = app.world_mut();
    world
        .query::<&Defeated>()
        .iter(world)
        .next()
        .map(Defeated::cause)
}

// 攻撃バーとキュー

#[test]
fn プレイヤーにキューと反映済みのスコアが付く() {
    let mut app = app();
    assert!(queue_of(&mut app).is_empty());
    let world = app.world_mut();
    assert_eq!(
        world
            .query::<&CountedScore>()
            .single(world)
            .unwrap()
            .score(),
        0
    );
}

#[test]
fn 攻撃バーが満ちると_攻撃がキューの末尾に積まれる() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(100), 2, ms(6000)));
    frame(&mut app, 100, &[], &[]);
    let queue = queue_of(&mut app);
    assert_eq!(queue.entries().len(), 1);
    assert_eq!(queue.entries()[0].lines(), 2);
    assert_eq!(queue.entries()[0].remaining(), ms(6000));
    // 次に満ちたとき、前の攻撃は時間が進み、新しい攻撃が末尾に積まれる。
    frame(&mut app, 100, &[], &[]);
    let queue = queue_of(&mut app);
    assert_eq!(queue.entries().len(), 2);
    assert_eq!(queue.entries()[0].remaining(), ms(5900));
    assert_eq!(queue.entries()[1].remaining(), ms(6000));
}

#[test]
fn 攻撃バーが満ちていなければ_キューは空のまま() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(1000), 2, ms(6000)));
    frame(&mut app, 100, &[], &[]);
    assert!(queue_of(&mut app).is_empty());
}

#[test]
fn キューの攻撃は時間とともに残り時間が減る() {
    let mut app = app();
    set_queue(&mut app, AttackQueue::default().push(1, ms(1000)));
    frame(&mut app, 100, &[], &[]);
    assert_eq!(queue_of(&mut app).entries()[0].remaining(), ms(900));
}

#[test]
fn 敵の攻撃は_attacked_として知らされる() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(100), 3, ms(4000)));
    frame(&mut app, 100, &[], &[]);
    let attacked = app
        .world()
        .resource::<Messages<Attacked>>()
        .iter_current_update_messages()
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(
        attacked,
        vec![Attacked {
            lines: 3,
            delay: ms(4000)
        }]
    );
}

// ダメージと相殺

#[test]
fn スコアの増分が敵の_hp_へのダメージになる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    set_score(&mut app, 120);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(health_of(&mut app).current(), max - 120);
    // 同じスコアを、二重に数えない。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(health_of(&mut app).current(), max - 120);
    // 増えた分だけが、次のダメージになる。
    set_score(&mut app, 200);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(health_of(&mut app).current(), max - 200);
}

#[test]
fn ドロップの点もダメージになる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    // ハードドロップで固定する。ライン消去はないので、固定の得点(`LockResult::points`)は 0。
    frame(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]);
    let locks = locked(&mut app);
    assert_eq!(locks.len(), 1);
    assert_eq!(locks[0].result.points, 0);
    let score = score_of(&mut app).score();
    assert!(score > 0, "ハードドロップの点が入る");
    assert_eq!(health_of(&mut app).current(), max - score);
}

#[test]
fn ソフトドロップの点もダメージになる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    frame(&mut app, 250, &[KeyCode::KeyS], &[]);
    frame(&mut app, 250, &[], &[]);
    let score = score_of(&mut app).score();
    assert!(score > 0, "ソフトドロップの点が入る");
    assert_eq!(health_of(&mut app).current(), max - score);
}

#[test]
fn ちょうど打ち消す点数では_ダメージは入らずキューが空になる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    set_queue(&mut app, AttackQueue::default().push(2, ms(9000)));
    set_score(&mut app, 2 * POINTS);
    frame(&mut app, 16, &[], &[]);
    assert!(queue_of(&mut app).is_empty());
    assert_eq!(health_of(&mut app).current(), max);
}

#[test]
fn 打ち消しの余りが敵へのダメージになる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    set_queue(&mut app, AttackQueue::default().push(2, ms(9000)));
    set_score(&mut app, 2 * POINTS + 75);
    frame(&mut app, 16, &[], &[]);
    assert!(queue_of(&mut app).is_empty());
    assert_eq!(health_of(&mut app).current(), max - 75);
}

#[test]
fn 打ち消しきれないときは_ダメージが入らず_キューが減る() {
    let mut app = app();
    let max = health_of(&mut app).max();
    set_queue(&mut app, AttackQueue::default().push(3, ms(9000)));
    set_score(&mut app, POINTS);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(queue_of(&mut app).total_lines(), 2);
    assert_eq!(health_of(&mut app).current(), max);
}

#[test]
fn キューが空なら_点数はすべてダメージになる() {
    let mut app = app();
    let max = health_of(&mut app).max();
    set_score(&mut app, 90);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(health_of(&mut app).current(), max - 90);
}

// せり上がり

#[test]
fn 時間が来た攻撃は_消去のない固定でせり上がる() {
    let mut app = app();
    let t_cells = cells(&grounded_t());
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(2, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    let board = board_of(&mut app);
    let last = board.rows().len() - 1;
    // 下の 2 行が、穴が 1 つだけのせり上がりの行になる。
    for row in [last, last - 1] {
        assert_eq!(garbage_in_row(&board, row), board.width() - 1);
        assert_eq!(
            board.rows()[row].iter().filter(|cell| cell.re == 0).count(),
            1
        );
    }
    assert_eq!(garbage_total(&board), 2 * (board.width() - 1));
    // 固定したブロックは、2 行上へ上がる。
    let kind = MinoKind::T.id();
    let mut risen = (0..board.rows().len())
        .flat_map(|i| (0..board.width()).map(move |j| (i, j)))
        .filter(|&(i, j)| board.rows()[i][j].re == kind)
        .map(|(i, j)| (i as i32, j as i32))
        .collect::<Vec<_>>();
    risen.sort();
    let expected = t_cells.iter().map(|&(i, j)| (i - 2, j)).collect::<Vec<_>>();
    assert_eq!(risen, expected);
    assert!(queue_of(&mut app).is_empty());
    assert!(defeat_cause(&mut app).is_none());
}

#[test]
fn 時間が来た攻撃から順にせり上がり_来ていない攻撃は残る() {
    let mut app = app();
    put(&mut app, grounded_t());
    set_queue(
        &mut app,
        AttackQueue::default()
            .push(1, Duration::ZERO)
            .push(2, ms(5000)),
    );
    frame(&mut app, 16, &[], &[]);
    let board = board_of(&mut app);
    assert_eq!(garbage_total(&board), board.width() - 1);
    let queue = queue_of(&mut app);
    assert_eq!(queue.total_lines(), 2);
    assert!(queue.entries()[0].remaining() < ms(5000));
}

#[test]
fn 時間が来ていない攻撃は_消去のない固定でもせり上がらない() {
    let mut app = app();
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(2, ms(1000)));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(locked(&mut app).len(), 1);
    assert_eq!(garbage_total(&board_of(&mut app)), 0);
    assert_eq!(queue_of(&mut app).total_lines(), 2);
}

#[test]
fn ライン消去のある固定では_せり上がらない() {
    let mut app = app();
    // 最下段を、T の底(列 3〜5)以外で埋める。T を置くと 1 ライン消える。
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 39 && !(3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(2, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    let locks = locked(&mut app);
    assert_eq!(locks.len(), 1);
    assert_eq!(locks[0].result.lines, 1);
    assert_eq!(garbage_total(&board_of(&mut app)), 0);
    // 時間が来た攻撃は、消去のない固定まで残る。
    assert_eq!(queue_of(&mut app).due_lines(), 2);
}

#[test]
fn 固定がないフレームでは_時間が来ていてもせり上がらない() {
    let mut app = app();
    set_queue(&mut app, AttackQueue::default().push(2, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(garbage_total(&board_of(&mut app)), 0);
    assert_eq!(queue_of(&mut app).due_lines(), 2);
}

/// ライン消去のない `Locked` を出して、時間が来た攻撃がある状態にし、`defeated` なら敗北させてから、1フレーム進める。
fn lock_with_due_attack(defeated: bool) -> (Board, Board) {
    let mut app = app();
    set_queue(&mut app, AttackQueue::default().push(2, Duration::ZERO));
    if defeated {
        let world = app.world_mut();
        let field = world
            .query_filtered::<Entity, With<Board>>()
            .single(world)
            .unwrap();
        world
            .entity_mut(field)
            .insert(Defeated::new(DefeatCause::TopOut));
    }
    let before = board_of(&mut app);
    app.world_mut().write_message(Locked {
        mino: grounded_t(),
        cells: Vec::new(),
        rows: Vec::new(),
        result: LockResult::default(),
    });
    frame_held(&mut app, 16, &[], &[]);
    (before, board_of(&mut app))
}

#[test]
fn 敗北のあとは_せり上がらない() {
    let (before, after) = lock_with_due_attack(true);
    assert_eq!(after, before, "敗北のあとは、せり上がらない");
    let (before, after) = lock_with_due_attack(false);
    assert_ne!(after, before, "敗北していなければ、せり上がる");
}

#[test]
fn せり上がりで上端に届くと_トップアウトで敗北する() {
    let mut app = app();
    // 上から 2 行目のブロックは、1 ライン上がると、最上段に届く。
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 1 && j == 0 { block() } else { cell }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(1, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::TopOut));
}

#[test]
fn せり上がりで最上段のブロックが押し出されても_トップアウト() {
    let mut app = app();
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 0 && j == 0 { block() } else { cell }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(1, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::TopOut));
}

#[test]
fn 上端に届かなければ_せり上がっても敗北しない() {
    let mut app = app();
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 2 && j == 0 { block() } else { cell }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(1, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), None);
    assert_eq!(garbage_total(&board_of(&mut app)), 9);
}

#[test]
fn せり上がりのあとに出たミノが置けなければ_ブロックアウト() {
    let mut app = app();
    // 出現位置(行 19〜20)の 1 行下までブロックがあり、1 ライン上がると出現位置に届く。
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 21 && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(1, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::BlockOut));
}

// 勝敗

#[test]
fn 敵の_hp_が_0_になると_レリック獲得画面を経て次の階の戦闘に進む() {
    let mut app = app();
    let before = player(&mut app);
    kill_enemy(&mut app, 100);
    frame(&mut app, 16, &[], &[]);
    // 階とスコアは、すぐに記録される。獲得画面への遷移は、次の更新で行われる。
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(run_of(&mut app).defeated_enemies(), 1);
    assert_eq!(run_of(&mut app).total_score(), 100);
    assert_eq!(state_of(&app), AppState::Battle);
    // 余韻の間は戦闘画面に留まり、時間経過で獲得画面へ進む。
    wait(&mut app, VICTORY_PAUSE.as_millis() as u64 - 100);
    assert_eq!(state_of(&app), AppState::Battle);
    wait(&mut app, 200);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    // 獲得画面の間も、プレイヤーの Entity は同じ。決定すると、次の階の戦闘に入る。
    assert_eq!(player(&mut app), before);
    crate::fixtures::tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    crate::fixtures::tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(player(&mut app), before);
}

#[test]
fn 取れるレリックがなければ_獲得画面を作らずに_次の階の戦闘に進む() {
    // 取れるものがすべて上限(判定の更新から数えて、獲得画面を経由して、スキップを決めた次の更新で戦闘に入る)。
    let mut app = battle_app_with_relics(&[
        ("srs", 1),
        ("lock_down", 6),
        ("hold", 1),
        ("next", 6),
        ("seven_bag", 1),
        ("ghost", 1),
        ("color", 1),
    ]);
    // カードもないので、獲得画面にはスキップだけが並ぶ。
    crate::fixtures::set_cards(&mut app, &[]);
    let before = player(&mut app);
    kill_enemy(&mut app, 100);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(run_of(&mut app).floor(), 2);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    crate::fixtures::tap(&mut app, bevy::input::keyboard::KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(enemy_of(&mut app).floor(), 2);
    assert_eq!(player(&mut app), before);
}

#[test]
fn 次の階の戦闘では_盤面とスコアと敵が新しくなる() {
    let mut app = app();
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 39 && j < 5 { block() } else { cell }
        }),
    );
    set_queue(&mut app, AttackQueue::default().push(2, ms(9000)));
    win_and_skip(&mut app, 1000);
    let board = board_of(&mut app);
    assert!(board.rows().iter().all(|row| row.iter().all(|c| c.re == 0)));
    assert_eq!(score_of(&mut app).score(), 0);
    assert!(queue_of(&mut app).is_empty());
    let enemy = enemy_of(&mut app);
    assert_eq!(enemy.floor(), 2);
    assert!(!enemy.is_boss());
    let stats = stats(2, false);
    assert_eq!(health_of(&mut app).max(), stats.hp);
    assert_eq!(health_of(&mut app).current(), stats.hp);
    // 新しい盤面で、ミノが出ている。反映済みのスコアも 0 から数え直す。
    let world = app.world_mut();
    assert_eq!(
        world
            .query::<&CountedScore>()
            .single(world)
            .unwrap()
            .score(),
        0
    );
    crate::fixtures::moving(&mut app);
}

#[test]
fn 次の階のスコアは前の階のダメージに数えない() {
    let mut app = app();
    win_and_skip(&mut app, 500);
    let max = health_of(&mut app).max();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(health_of(&mut app).current(), max);
}

#[test]
fn 最後のミスは原因とスコアを記録して確認待ちになり_決定キーでラン終了に進む() {
    let mut app = app();
    set_life(&mut app, 1);
    block_spawn(&mut app);
    set_score(&mut app, 70);
    frame(&mut app, 16, &[], &[]);
    // 最後のミスでライフ 0 になり、原因とスコアは記録されるが、決定キーを押すまで戦闘画面に留まる。
    assert_eq!(life_of(&mut app).get(), 0);
    assert_eq!(run_of(&mut app).cause(), Some(DefeatCause::BlockOut));
    assert_eq!(run_of(&mut app).total_score(), 70);
    assert_eq!(run_of(&mut app).floor(), 1);
    wait(&mut app, 3000);
    assert_eq!(state_of(&app), AppState::Battle);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
}

#[test]
fn 最後のミスの通知は一度だけ出る() {
    #[derive(Resource, Default)]
    struct Ended(usize);

    let mut app = app();
    app.init_resource::<Ended>();
    app.add_observer(|_: On<RunEnded>, mut ended: ResMut<Ended>| ended.0 += 1);
    set_life(&mut app, 1);
    block_spawn(&mut app);
    wait(&mut app, 1700);
    (0..5).for_each(|_| frame_held(&mut app, 16, &[], &[]));
    assert_eq!(app.world().resource::<Ended>().0, 1);
}

#[test]
fn ライフが残っているミスは_ライフを1減らして止まり_ラン終了にならない() {
    let mut app = app();
    assert_eq!(life_of(&mut app).get(), 3);
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    // ミスした更新で、すぐにライフが減る。
    assert_eq!(life_of(&mut app).get(), 2);
    assert!(is_defeated(&mut app));
    wait(&mut app, 1000);
    assert!(is_defeated(&mut app));
    assert_eq!(life_of(&mut app).get(), 2);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&mut app).cause(), None);
}

#[test]
fn 止まる時間のあと_盤面とキューだけが作り直されて続く() {
    let mut app = app();
    // 先に、敵に少しダメージを入れて、スコアを積む。
    set_score(&mut app, 120);
    frame(&mut app, 16, &[], &[]);
    let health = health_of(&mut app);
    assert!(health.current() < health.max());
    let score = score_of(&mut app);
    let bar = crate::fixtures::bar_of(&mut app);
    set_queue(&mut app, AttackQueue::default().push(2, ms(6000)));
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    // 止まっている間は、盤面もキューも、そのまま見せる。
    assert_ne!(board_of(&mut app), empty_board());
    assert!(!queue_of(&mut app).is_empty());
    wait(&mut app, 1600);
    assert!(!is_defeated(&mut app));
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(board_of(&mut app), empty_board());
    assert!(queue_of(&mut app).is_empty());
    // 敵の HP、スコア、攻撃バー(の設定)、ライフ以外の記録は、引き継ぐ。
    assert_eq!(health_of(&mut app), health);
    assert_eq!(score_of(&mut app), score);
    assert_eq!(crate::fixtures::bar_of(&mut app).interval(), bar.interval());
    assert_eq!(run_of(&mut app).floor(), 1);
    // ミノが、自分で出て、また操作できる。
    frame(&mut app, 16, &[], &[]);
    crate::fixtures::moving(&mut app);
    assert_eq!(life_of(&mut app).get(), 2);
}

#[test]
fn ブロックアウトもロックアウトもトップアウトも_ライフを1つ減らす() {
    // ブロックアウト。
    let mut app = app();
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::BlockOut));
    assert_eq!(life_of(&mut app).get(), 2);
    // ロックアウト。
    let mut app = app_with_lockout();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::LockOut));
    assert_eq!(life_of(&mut app).get(), 2);
    // トップアウト。
    let mut app = app_with_topout();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(defeat_cause(&mut app), Some(DefeatCause::TopOut));
    assert_eq!(life_of(&mut app).get(), 2);
}

#[test]
fn ミスのあとにまたミスをすると_そのたびにライフが減り_最後にラン終了になる() {
    let mut app = app();
    for expected in [2, 1] {
        block_spawn(&mut app);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(life_of(&mut app).get(), expected);
        wait(&mut app, 1600);
        assert!(!is_defeated(&mut app));
        frame(&mut app, 16, &[], &[]);
    }
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(life_of(&mut app).get(), 0);
    assert_eq!(state_of(&app), AppState::Battle);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
}

#[test]
fn ロックアウトの原因も残る() {
    let mut app = app_with_lockout();
    set_life(&mut app, 1);
    wait(&mut app, 1700);
    assert_eq!(run_of(&mut app).cause(), Some(DefeatCause::LockOut));
}

/// 隠し行の中だけで固定する、ロックアウト直前のアプリ(次の更新でミスになる)。
fn app_with_lockout() -> App {
    let mut app = app();
    put(
        &mut app,
        crate::fixtures::mino(MinoKind::T, 0, 3, Direction::North),
    );
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 2 && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    app
}

/// 1 ライン上がると最上段に届く、トップアウト直前のアプリ(次の更新でミスになる)。
fn app_with_topout() -> App {
    let mut app = app();
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if i == 1 && j == 0 { block() } else { cell }
        }),
    );
    put(&mut app, grounded_t());
    set_queue(&mut app, AttackQueue::default().push(1, Duration::ZERO));
    app
}

#[test]
fn 敵を倒したのと敗北が同時なら_敵を倒したほうを優先する() {
    let mut app = app();
    block_spawn(&mut app);
    kill_enemy(&mut app, 100);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(run_of(&mut app).cause(), None);
    assert_eq!(life_of(&mut app).get(), 3);
    // 同時ミスで付いた `Defeated` は外され、余韻中にミス覆いが出ない。
    assert!(!is_defeated(&mut app));
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
}

#[test]
fn ミスで止まっている間は_重力とソフトドロップを続けても得点板が変わらない() {
    let mut app = app();
    set_life(&mut app, 1);
    block_spawn(&mut app);
    frame_held(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    let score = score_of(&mut app);
    (0..10).for_each(|_| frame_held(&mut app, 250, &[KeyCode::KeyS], &[]));
    (0..10).for_each(|_| frame_held(&mut app, 250, &[], &[]));
    assert_eq!(score_of(&mut app), score);
}

#[test]
fn 敵を倒すロックアウトの固定は_勝ちになり_ライフは減らない() {
    let mut app = app_with_lockout();
    // `kill_enemy` が、スコアを先に入れておく。ダメージは、スコアと反映済みのスコアの差だけで決まる(止まっている間も計算する)。
    kill_enemy(&mut app, 100);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(life_of(&mut app).get(), 3);
    assert!(!is_defeated(&mut app));
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
}

#[test]
fn 勝つたびに階とスコアの合計が積み上がる() {
    let mut app = battle_app(1);
    for expected in 2..=4 {
        win_and_skip(&mut app, 100);
        assert_eq!(run_of(&mut app).floor(), expected);
    }
    assert_eq!(run_of(&mut app).defeated_enemies(), 3);
    assert_eq!(run_of(&mut app).total_score(), 300);
    assert_eq!(state_of(&app), AppState::Battle);
    go(&mut app, AppState::Battle);
}

#[test]
fn 勝利確定後に_battle_に留まって追加フレームを進めても二重に勝敗判定されない() {
    #[derive(Resource, Default)]
    struct WonCount(usize);

    let mut app = app();
    app.init_resource::<WonCount>();
    app.add_observer(|_: On<BattleWon>, mut count: ResMut<WonCount>| {
        count.0 += 1;
    });
    kill_enemy(&mut app, 100);
    frame_held(&mut app, 16, &[], &[]);
    frame_held(&mut app, 16, &[], &[]);
    frame_held(&mut app, 16, &[], &[]);
    assert_eq!(app.world().resource::<WonCount>().0, 1);
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(run_of(&mut app).defeated_enemies(), 1);
    assert_eq!(run_of(&mut app).total_score(), 100);
    go(&mut app, AppState::Battle);
    kill_enemy(&mut app, 200);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(app.world().resource::<WonCount>().0, 2);
    assert_eq!(run_of(&mut app).floor(), 3);
    assert_eq!(run_of(&mut app).defeated_enemies(), 2);
}

fn stats(floor: u32, boss: bool) -> EnemyStats {
    EnemyStats::of(
        &tetrogue::game::shared::config::EnemyConfig::load(),
        floor,
        boss,
    )
}

fn ren_locked(ren: u32) -> Locked {
    Locked {
        mino: grounded_t(),
        cells: Vec::new(),
        rows: Vec::new(),
        result: LockResult {
            ren,
            ..LockResult::default()
        },
    }
}

#[test]
fn 経過時間は_盤面が止まっていない間だけ進む() {
    let mut app = battle_app(1);
    let start = bout_of(&mut app).elapsed();
    wait(&mut app, 160);
    assert_eq!(bout_of(&mut app).elapsed() - start, ms(160));
    // ミスで止まっている間は進まない。
    let field = crate::fixtures::field(&mut app);
    app.world_mut()
        .entity_mut(field)
        .insert(Defeated::new(DefeatCause::TopOut));
    let stopped = bout_of(&mut app).elapsed();
    wait(&mut app, 160);
    assert_eq!(bout_of(&mut app).elapsed(), stopped);
    // 止まる時間が終わって続けると、また進む。
    wait(&mut app, 1600);
    assert!(!is_defeated(&mut app));
    let resumed = bout_of(&mut app).elapsed();
    wait(&mut app, 160);
    assert_eq!(bout_of(&mut app).elapsed() - resumed, ms(160));
}

#[test]
fn 最大の_ren_は_固定の通知から取り_下がらない() {
    let mut app = battle_app(1);
    assert_eq!(bout_of(&mut app).max_ren(), 0);
    for ren in [2, 5, 1] {
        app.world_mut().write_message(ren_locked(ren));
        frame(&mut app, 16, &[], &[]);
    }
    assert_eq!(bout_of(&mut app).max_ren(), 5);
}

#[test]
fn 勝つと_戦闘の記録が_ランに足され_次の戦闘は0から始まる() {
    let mut app = battle_app(1);
    app.world_mut().write_message(ren_locked(4));
    wait(&mut app, 500);
    let elapsed = bout_of(&mut app).elapsed();
    win_and_skip(&mut app, 100);
    let run = run_of(&mut app);
    assert!(
        run.play_time() >= elapsed,
        "{:?} {:?}",
        run.play_time(),
        elapsed
    );
    assert_eq!(run.max_ren(), 4);
    // 次の戦闘の記録は新しい。獲得画面の間は、ランの時間は進まない。
    assert_eq!(bout_of(&mut app).max_ren(), 0);
    assert!(bout_of(&mut app).elapsed() < run.play_time());
    let before = run.play_time();
    win_and_skip(&mut app, 100);
    let run = run_of(&mut app);
    assert!(run.play_time() > before);
    assert_eq!(run.max_ren(), 4);
}

#[test]
fn 敗北でも_戦闘の記録が_ランに足される() {
    let mut app = battle_app(1);
    app.world_mut().write_message(ren_locked(3));
    crate::fixtures::lose_run(&mut app);
    assert_eq!(state_of(&app), AppState::RunEnd);
    let run = run_of(&mut app);
    assert_eq!(run.max_ren(), 3);
    assert!(run.play_time() > Duration::ZERO);
}

#[test]
fn 勝利の余韻中は進行が止まり_スペースではスキップされず_enterで即獲得画面に進む() {
    let mut app = app();
    kill_enemy(&mut app, 100);
    // 決着フレームで Enter を押していても、そのフレームではスキップしない。
    frame(&mut app, 16, &[KeyCode::Enter], &[KeyCode::Enter]);
    assert!(health_of(&mut app).is_dead());
    assert_eq!(state_of(&app), AppState::Battle);
    set_bar(&mut app, AttackBar::new(ms(100), 1, ms(1000)));
    set_queue(&mut app, AttackQueue::default().push(2, ms(5000)));
    let elapsed = bout_of(&mut app).elapsed();
    let bar = crate::fixtures::bar_of(&mut app);
    let queue = queue_of(&mut app);
    let active = crate::fixtures::moving(&mut app);
    // Space(ハードドロップ)や時間経過(余韻未満)ではスキップされず、盤面・敵・経過時間も止まったまま。
    frame(&mut app, 200, &[KeyCode::Space], &[KeyCode::Space]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(bout_of(&mut app).elapsed(), elapsed);
    assert_eq!(crate::fixtures::bar_of(&mut app), bar);
    assert_eq!(queue_of(&mut app), queue);
    assert_eq!(crate::fixtures::moving(&mut app), active);
    // 次フレーム以降に Enter を押すと即座に獲得画面へ遷移する。
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
}

#[test]
fn 最後のミスの決着フレームの_enter_ではラン終了に飛ばず_次フレーム以降の_enter_で進む() {
    let mut app = app();
    set_life(&mut app, 1);
    block_spawn(&mut app);
    frame(&mut app, 16, &[KeyCode::Enter], &[KeyCode::Enter]);
    assert_eq!(state_of(&app), AppState::Battle);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
}
