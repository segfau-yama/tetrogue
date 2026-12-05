//! プラグイン全体を、手で進めた時間とキーで動かす。
use crate::fixtures::{
    app, assert_mino_invariants, battle_app_with_relics, block_spawn, board_of, count, frame,
    frame_held, is_defeated, locked, moving, next_count, score_of, set_life, tap, wait,
};
use bevy::input::keyboard::KeyCode;
use tetrogue::game::board::component::MISS_PAUSE;
use tetrogue::game::core::adapter::Active;

#[test]
fn 起動すると操作中のミノが出て_盤面は空() {
    let mut app = app();
    let spawned = moving(&mut app);
    assert_eq!(spawned.index().i, 19);
    assert!(
        board_of(&mut app)
            .rows()
            .iter()
            .all(|line| line.iter().all(|c| c.re == 0))
    );
    assert_eq!(score_of(&mut app).score(), 0);
    assert!(!is_defeated(&mut app));
}

#[test]
fn ハードドロップを続けると固定と出現を繰り返し_最後は敗北する() {
    let mut app = app();
    let mut locks = 0;
    for _ in 0..200 {
        if is_defeated(&mut app) {
            break;
        }
        frame(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]);
        locks += locked(&mut app).len();
    }
    assert!(is_defeated(&mut app));
    // 同じ列に積むので、10 個前後で天井に届く。
    assert!((5..=60).contains(&locks), "{locks}");
    assert!(score_of(&mut app).score() > 0);
}

#[test]
fn 敗北のあとは待ち行列も操作も進まない() {
    let mut app = app();
    // 最後のライフ(ミスのあとに続かない)で止める。
    set_life(&mut app, 1);
    (0..200).for_each(|_| frame_held(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]));
    assert!(is_defeated(&mut app));
    let board = board_of(&mut app);
    let score = score_of(&mut app);
    let next = next_count(&mut app);
    (0..10).for_each(|_| frame_held(&mut app, 1000, &[KeyCode::KeyW], &[KeyCode::KeyW]));
    assert_eq!(board_of(&mut app), board);
    assert_eq!(score_of(&mut app), score);
    assert_eq!(next_count(&mut app), next);
}

#[test]
fn ミノは1つずつしか操作中にならない() {
    let mut app = app();
    (0..30).for_each(|_| {
        frame(&mut app, 300, &[KeyCode::KeyK], &[KeyCode::KeyK]);
        assert!(count::<Active>(&mut app) <= 1);
    });
}

#[test]
fn ミノの役割の不変条件は戦闘開始_移動_固定_ホールド_ミス復旧を通じて保たれる() {
    let mut app = battle_app_with_relics(&[("hold", 1), ("next", 3)]);
    // 戦闘開始直後。
    assert_mino_invariants(&mut app);
    // 移動・回転・ソフトドロップ。
    tap(&mut app, KeyCode::KeyA);
    assert_mino_invariants(&mut app);
    tap(&mut app, KeyCode::KeyK);
    assert_mino_invariants(&mut app);
    frame(&mut app, 100, &[KeyCode::KeyS], &[KeyCode::KeyS]);
    assert_mino_invariants(&mut app);
    // 初回ホールドと、ロック中の再ホールド。
    tap(&mut app, KeyCode::KeyC);
    assert_mino_invariants(&mut app);
    tap(&mut app, KeyCode::KeyC);
    assert_mino_invariants(&mut app);
    // 固定(ロック解除)とホールド入れ替え。
    tap(&mut app, KeyCode::Space);
    assert_mino_invariants(&mut app);
    tap(&mut app, KeyCode::KeyC);
    assert_mino_invariants(&mut app);
    // もう一度固定してロック解除。
    tap(&mut app, KeyCode::Space);
    assert_mino_invariants(&mut app);
    // ミスから盤面クリアによる復旧まで。
    set_life(&mut app, 2);
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    assert_mino_invariants(&mut app);
    wait(&mut app, MISS_PAUSE.as_millis() as u64 + 100);
    frame(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app));
    assert_mino_invariants(&mut app);
}

#[test]
fn 重力で落ち続けると接地して固定され_次のミノが出る() {
    let mut app = app();
    let mut fell = false;
    for _ in 0..200 {
        frame(&mut app, 1000, &[], &[]);
        if !locked(&mut app).is_empty() {
            fell = true;
            break;
        }
    }
    assert!(fell);
    assert_eq!(moving(&mut app).index().i, 19);
}

// 画面の State の遷移と、State ごとの Entity

mod states {
    use crate::fixtures::{
        LIMITS, battle_app, battle_app_with, battle_app_with_relics, block_spawn, board_of, count,
        definition, drop_relics, frame, go, grounded_t, is_defeated, kill_enemy, leave_shop,
        lose_run, player, queue_of, run_end_to_title, run_of, score_of, set_queue, state_of, tap,
        texts, title_app, win_and_skip,
    };
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::*;
    use std::time::Duration;
    use tetrogue::game::battle::component::OffsetRate;
    use tetrogue::game::battle::component::{AttackQueue, Bout, IncomingDue, IncomingPending};
    use tetrogue::game::board::component::{Cell, DefeatedCover, Field};
    use tetrogue::game::board::component::{DefeatCause, Defeated};
    use tetrogue::game::core::models::board::Board;
    use tetrogue::game::core::models::mino::MinoKind;
    use tetrogue::game::core::models::score_board::ScoreBoard;
    use tetrogue::game::enemy::component::{AttackGauge, Enemy, HealthGauge};
    use tetrogue::game::mino::component::Controller;
    use tetrogue::game::mino::component::GhostMino;
    use tetrogue::game::mino::component::{Gravity, GravityInterval, LockDownRule};
    use tetrogue::game::next::component::{NEXT_LEN, NextCount, NextPanel};
    use tetrogue::game::run::component::Banner;
    use tetrogue::game::score::component::Scorer;
    use tetrogue::game::shared::component::BoardSize;
    use tetrogue::game::shared::component::Player;
    use tetrogue::game::shared::message::{Attacked, LockResult, Locked};
    use tetrogue::game::shared::schedule::AppState;
    use tetrogue::game::shared::ui::component::{Menu, MenuItem};

    /// 戦闘の Entity の数。階が変わっても、同じ数になる。
    fn battle_entities(app: &mut App) -> [usize; 18] {
        [
            count::<Field>(app),
            count::<Board>(app),
            count::<Scorer>(app),
            count::<ScoreBoard>(app),
            count::<Bout>(app),
            count::<AttackQueue>(app),
            count::<Controller>(app),
            count::<Banner>(app),
            count::<Enemy>(app),
            count::<AttackGauge>(app),
            count::<HealthGauge>(app),
            count::<IncomingDue>(app),
            count::<IncomingPending>(app),
            count::<Cell>(app),
            count::<MinoKind>(app),
            count::<GhostMino>(app),
            count::<NextPanel>(app),
            count::<DefeatedCover>(app),
        ]
    }

    fn camera(app: &mut App) -> usize {
        count::<Camera2d>(app)
    }

    #[test]
    fn 起動時はタイトルで_戦闘の_entity_はない() {
        let mut app = title_app();
        assert_eq!(state_of(&app), AppState::Title);
        assert_eq!(count::<Menu>(&mut app), 1);
        assert_eq!(count::<MenuItem>(&mut app), 4);
        assert_eq!(battle_entities(&mut app), [0; 18]);
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn 戦闘に入るとタイトルが消え_戦闘の_entity_が作られる() {
        let mut app = title_app();
        go(&mut app, AppState::Battle);
        assert_eq!(count::<Menu>(&mut app), 0);
        assert_eq!(count::<MenuItem>(&mut app), 0);
        let entities = battle_entities(&mut app);
        assert_eq!(&entities[..13], &[1; 13]);
        assert_eq!(entities[13], 200);
        // 操作中のミノ 1 つと、Next の待ち行列(合わせて `NEXT_LEN`)。
        assert_eq!(entities[14], NEXT_LEN);
        assert_eq!(&entities[15..], &[1, 1, 1]);
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn 次の階の戦闘に入っても_戦闘の_entity_は同じ数で_重複しない() {
        // レリックをすべて持っていれば、獲得画面でレリックが増えない(増えると、帯の下の行の文字が変わる)。
        let mut app = battle_app_with_relics(&LIMITS);
        let first = battle_entities(&mut app);
        let texts_first = texts(&mut app).len();
        for _ in 0..3 {
            win_and_skip(&mut app, 100);
            assert_eq!(battle_entities(&mut app), first);
            assert_eq!(texts(&mut app).len(), texts_first);
            assert_eq!(camera(&mut app), 1);
        }
        assert_eq!(run_of(&mut app).floor(), 4);
    }

    #[test]
    fn ラン終了に入ると_戦闘の_entity_が消え_結果が出る() {
        let mut app = battle_app(1);
        lose_run(&mut app);
        assert_eq!(state_of(&app), AppState::RunEnd);
        // 戦闘の Entity は、戦闘を出るときにすべて消える(プレイヤーはラン終了画面まで残るが、戦闘の値は持たない)。
        assert_eq!(battle_entities(&mut app), [0; 18]);
        assert!(texts(&mut app).contains(&"ラン終了".to_string()));
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn タイトルから戦闘_敗北_ラン終了_タイトルと一巡できる() {
        let mut app = title_app();
        // ラン開始を決定する。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        // 1階の敵を倒して、レリックを取らずに2階へ。
        win_and_skip(&mut app, 100);
        assert_eq!(run_of(&mut app).floor(), 2);
        // 2階で敗北する。
        lose_run(&mut app);
        assert_eq!(state_of(&app), AppState::RunEnd);
        let shown = texts(&mut app);
        assert!(shown.contains(&"敗因  ブロックアウト".to_string()));
        assert!(shown.contains(&"到達した階  2".to_string()));
        assert!(shown.contains(&"倒した敵  1".to_string()));
        assert!(shown.contains(&"合計スコア  100".to_string()));
        // ショップへ進み、タイトルへ戻る。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Shop);
        leave_shop(&mut app);
        assert_eq!(state_of(&app), AppState::Title);
        assert_eq!(count::<Menu>(&mut app), 1);
        assert_eq!(count::<MenuItem>(&mut app), 4);
        assert_eq!(battle_entities(&mut app), [0; 18]);
        // もう一度ラン開始すると、1階から。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(run_of(&mut app).floor(), 1);
        assert_eq!(run_of(&mut app).total_score(), 0);
        assert_eq!(battle_entities(&mut app)[0], 1);
    }

    // プレイヤーの寿命とルールの値

    /// 勝って、レリックを取らずに、次の階の戦闘に入る。
    fn win(app: &mut App) {
        win_and_skip(app, 100);
    }

    /// `EnterSet::Run` で動いた回数と、そのときプレイヤーがいたか。
    #[derive(Resource, Default)]
    struct RunStarts {
        times: u32,
        player_existed: bool,
    }

    fn count_run_start(mut starts: ResMut<RunStarts>, players: Query<&Player>) {
        starts.times += 1;
        starts.player_existed = players.iter().count() == 1;
    }

    #[test]
    fn run_のセットの_system_は_ランの最初の戦闘にだけ動き_プレイヤーの作成のあとに動く() {
        use tetrogue::game::run::system::player_spawn_system;
        use tetrogue::game::shared::schedule::EnterSet;
        let mut app = title_app();
        app.init_resource::<RunStarts>().add_systems(
            OnEnter(AppState::Battle),
            count_run_start
                .in_set(EnterSet::Run)
                .after(player_spawn_system),
        );
        go(&mut app, AppState::Battle);
        let starts = |app: &App| {
            let starts = app.world().resource::<RunStarts>();
            (starts.times, starts.player_existed)
        };
        assert_eq!(starts(&app), (1, true));
        win(&mut app);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(starts(&app), (1, true), "次の階では動かない");
        // ランを終えて新しいランを始めると、また動く。
        go(&mut app, AppState::RunEnd);
        go(&mut app, AppState::Title);
        go(&mut app, AppState::Battle);
        assert_eq!(starts(&app), (2, true));
    }

    fn insert_on_player<B: Bundle>(app: &mut App, bundle: B) {
        let entity = player(app);
        app.world_mut().entity_mut(entity).insert(bundle);
    }

    fn cell_entities(app: &mut App) -> Vec<Entity> {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Cell>>()
            .iter(world)
            .collect()
    }

    fn mino_entities(app: &mut App) -> Vec<Entity> {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<MinoKind>>()
            .iter(world)
            .collect()
    }

    #[test]
    fn プレイヤーの_entity_は_次の階の戦闘に進んでも同じで_ルールの値は持ち物から作り直されて残る()
    {
        // すべてのレリックを上限まで(獲得画面で増えない)。ロックダウン 5 つ(機会 16、猶予 500ms)と Next 6 つ。相殺の基準は、レリックが持ち主ではない値。
        let mut app = battle_app_with(&LIMITS, |player| {
            player.insert(OffsetRate::new(321));
        });
        let first = player(&mut app);
        win(&mut app);
        win(&mut app);
        assert_eq!(run_of(&mut app).floor(), 3);
        assert_eq!(player(&mut app), first);
        assert_eq!(count::<Player>(&mut app), 1);
        let world = app.world_mut();
        let (lock, visible, rate) = world
            .query_filtered::<(&LockDownRule, &NextCount, &OffsetRate), With<Player>>()
            .single(world)
            .unwrap();
        assert_eq!(*lock, LockDownRule::new(16, Duration::from_millis(500)));
        assert_eq!(visible.count(), 6);
        assert_eq!(rate.points(), 321);
    }

    #[test]
    fn 戦闘中に変えたレリックのルールの値は_次の戦闘の開始時に持ち物から作り直される() {
        let mut app = battle_app_with_relics(&LIMITS);
        insert_on_player(
            &mut app,
            (
                NextCount::new(5),
                LockDownRule::new(9, Duration::from_millis(100)),
            ),
        );
        win(&mut app);
        let world = app.world_mut();
        let (lock, visible) = world
            .query_filtered::<(&LockDownRule, &NextCount), With<Player>>()
            .single(world)
            .unwrap();
        assert_eq!(*lock, LockDownRule::new(16, Duration::from_millis(500)));
        assert_eq!(visible.count(), 6);
    }

    #[test]
    fn 盤面とスコアとキューとミノと描画は_戦闘ごとに作り直される() {
        let mut app = battle_app(1);
        let cells = cell_entities(&mut app);
        let minos = mino_entities(&mut app);
        set_queue(
            &mut app,
            AttackQueue::default().push(5, Duration::from_secs(9)),
        );
        win_and_skip(&mut app, 3000);
        let new_cells = cell_entities(&mut app);
        let new_minos = mino_entities(&mut app);
        assert_eq!(new_cells.len(), cells.len());
        assert!(new_cells.iter().all(|cell| !cells.contains(cell)));
        assert_eq!(new_minos.len(), minos.len());
        assert!(new_minos.iter().all(|mino| !minos.contains(mino)));
        assert!(queue_of(&mut app).is_empty());
        assert_eq!(score_of(&mut app).score(), 0);
        assert!(
            board_of(&mut app)
                .rows()
                .iter()
                .all(|row| row.iter().all(|cell| cell.re == 0))
        );
    }

    #[test]
    fn ラン終了でプレイヤーが消える() {
        let mut app = battle_app(1);
        assert_eq!(count::<Player>(&mut app), 1);
        lose_run(&mut app);
        // ラン終了画面の間は、プレイヤーが残る(結果を読むため)。
        assert_eq!(state_of(&app), AppState::RunEnd);
        assert_eq!(count::<Player>(&mut app), 1);
        // ショップへ進むと消える。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Shop);
        assert_eq!(count::<Player>(&mut app), 0);
        leave_shop(&mut app);
        assert_eq!(state_of(&app), AppState::Title);
        assert_eq!(count::<Player>(&mut app), 0);
        assert_eq!(count::<BoardSize>(&mut app), 0);
        assert_eq!(count::<LockDownRule>(&mut app), 0);
    }

    #[test]
    fn 新しいランでは_ルールの値が既定値に戻る() {
        let mut app = battle_app(1);
        let old = player(&mut app);
        insert_on_player(
            &mut app,
            (
                LockDownRule::new(15, Duration::from_millis(500)),
                NextCount::new(4),
                OffsetRate::new(999),
                BoardSize::new(12, 22, 20),
            ),
        );
        lose_run(&mut app);
        run_end_to_title(&mut app);
        assert_eq!(state_of(&app), AppState::Title);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_ne!(player(&mut app), old);
        let world = app.world_mut();
        let (lock, visible, rate, size) = world
            .query_filtered::<(&LockDownRule, &NextCount, &OffsetRate, &BoardSize), With<Player>>()
            .single(world)
            .unwrap();
        assert_eq!(*lock, LockDownRule::default());
        assert_eq!(visible.count(), 0);
        assert_eq!(rate.points(), 200);
        assert_eq!(
            (size.width(), size.visible_rows(), size.hidden_rows()),
            (10, 20, 20)
        );
    }

    #[test]
    fn 盤面の大きさを変えると_次の戦闘の盤面に反映される() {
        let mut app = battle_app(1);
        insert_on_player(&mut app, BoardSize::new(12, 18, 20));
        // いまの戦闘の盤面は、そのまま。
        assert_eq!(board_of(&mut app).width(), 10);
        win(&mut app);
        let board = board_of(&mut app);
        assert_eq!(board.width(), 12);
        assert_eq!(board.rows().len(), 18 + 20);
        assert_eq!(board.hidden_rows(), 20);
        // 描画のセルも、新しい大きさで作り直される。
        assert_eq!(count::<Cell>(&mut app), 12 * 18);
        crate::fixtures::moving(&mut app);
    }

    #[test]
    fn 前の戦闘の郵便受けは_戦闘の開始時に空になる() {
        let mut app = battle_app(1);
        app.world_mut().write_message(Attacked {
            lines: 4,
            delay: Duration::ZERO,
        });
        app.world_mut().write_message(Locked {
            mino: grounded_t(),
            cells: vec![],
            rows: vec![],
            result: LockResult::default(),
        });
        // 同じ更新の中で、戦闘が始まり直す。
        go(&mut app, AppState::Battle);
        let world = app.world();
        assert_eq!(
            world
                .resource::<Messages<Attacked>>()
                .iter_current_update_messages()
                .count(),
            0
        );
        assert_eq!(
            world
                .resource::<Messages<Locked>>()
                .iter_current_update_messages()
                .count(),
            0
        );
        assert!(queue_of(&mut app).is_empty());
    }

    #[test]
    fn 戦闘の開始時に_前の敗北は残らない() {
        let mut app = battle_app(1);
        let field = crate::fixtures::field(&mut app);
        app.world_mut()
            .entity_mut(field)
            .insert(Defeated::new(DefeatCause::TopOut));
        assert!(is_defeated(&mut app));
        go(&mut app, AppState::Battle);
        assert_ne!(crate::fixtures::field(&mut app), field);
        assert!(!is_defeated(&mut app));
        crate::fixtures::moving(&mut app);
    }

    #[test]
    fn 勝ちと敗北が重なっても_次の階の戦闘は敗北のまま始まらない() {
        let mut app = battle_app(1);
        block_spawn(&mut app);
        kill_enemy(&mut app, 100);
        frame(&mut app, 16, &[], &[]);
        // この更新で、勝ちが優先されて `Defeated` は外され、余韻のあと獲得画面へ進む。
        assert!(!is_defeated(&mut app));
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Reward);
        // 戦闘を出たので、盤面の Entity ごと `Defeated` も消える。
        assert!(!is_defeated(&mut app));
        // 獲得画面で決めると、次の戦闘が始まる。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(run_of(&mut app).floor(), 2);
        assert!(!is_defeated(&mut app));
        crate::fixtures::moving(&mut app);
        // そのあとも、敗北にならない。
        (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
        assert!(!is_defeated(&mut app));
        assert_eq!(state_of(&app), AppState::Battle);
    }

    fn next_panels_shown(app: &mut App) -> Vec<bool> {
        let world = app.world_mut();
        world
            .query_filtered::<&Visibility, With<NextPanel>>()
            .iter(world)
            .map(|visibility| *visibility != Visibility::Hidden)
            .collect()
    }

    #[test]
    fn 二回目の戦闘でも_next_のレリックを持っていれば_next_の枠が出る() {
        let mut app = battle_app(1);
        assert_eq!(next_panels_shown(&mut app), vec![false]);
        let mut app = battle_app_with_relics(&[("next", 2)]);
        assert_eq!(next_panels_shown(&mut app), vec![true]);
        win(&mut app);
        // 作り直した枠も、作るときに表示数を読んで出る。
        assert_eq!(next_panels_shown(&mut app), vec![true]);
        // 持ち物から Next がなくなれば、次の戦闘では出ない(獲得画面で自動で取ることがないように、定義も消す)。
        drop_relics(&mut app);
        let next = definition(&mut app, "next");
        app.world_mut().despawn(next);
        win(&mut app);
        assert_eq!(next_panels_shown(&mut app), vec![false]);
    }

    #[test]
    fn 重力の基準を変えると_次の戦闘の重力のタイマーに反映される() {
        let mut app = battle_app(1);
        let timer_seconds = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&Gravity>().single(world).unwrap().seconds()
        };
        assert_eq!(timer_seconds(&mut app), 1.0);
        insert_on_player(&mut app, GravityInterval::new(0.25));
        assert_eq!(timer_seconds(&mut app), 1.0);
        win(&mut app);
        assert_eq!(timer_seconds(&mut app), 0.25);
    }
}

// フォルダごとの Entity(`Field`、`Controller`、`Scorer`、`NextPanel`、`HoldPanel`、`Bout`、`Enemy`、`Banner`)

mod entities {
    use crate::fixtures::{
        battle_app, battle_app_with_relics, board_of, count, field, frame_held, go, held, moving,
        next_count, queue_of, remove_moving, run_of, score_of, state_of, win_and_skip,
    };
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::*;
    use std::time::Duration;
    use tetrogue::game::battle::component::{
        AttackQueue, BattleJudged, Bout, CountedScore, IncomingDue, IncomingPending,
    };
    use tetrogue::game::board::component::{DefeatCause, Defeated, Field};
    use tetrogue::game::core::adapter::Active;
    use tetrogue::game::core::models::board::Board;
    use tetrogue::game::core::models::score_board::ScoreBoard;
    use tetrogue::game::hold::component::HoldPanel;
    use tetrogue::game::mino::component::{Controller, Gravity, Shift, SoftDrop};
    use tetrogue::game::next::component::{NextPanel, Queued};
    use tetrogue::game::run::component::Banner;
    use tetrogue::game::score::component::Scorer;
    use tetrogue::game::shared::message::Attacked;
    use tetrogue::game::shared::schedule::AppState;

    /// Hold のレリックを持つ戦闘中のアプリ。`defeated` なら、盤面の Entity(`Defeated` はここにだけ付く)を敗北にする。
    fn hold_app(defeated: bool) -> App {
        let mut app = battle_app_with_relics(&[("hold", 1)]);
        if defeated {
            let entity = field(&mut app);
            app.world_mut()
                .entity_mut(entity)
                .insert(Defeated::new(DefeatCause::TopOut));
        }
        app
    }

    /// 同じ操作を、敗北していない戦闘と敗北した戦闘で行い、前者では起き、後者では起きないことを確かめる。
    fn stops_after_defeat(effect: impl Fn(&mut App) -> bool) {
        assert!(effect(&mut hold_app(false)), "敗北していなければ動く");
        assert!(!effect(&mut hold_app(true)), "敗北したら止まる");
    }

    fn has_moving(app: &mut App) -> bool {
        count::<Active>(app) > 0
    }

    fn press(app: &mut App, key: KeyCode) {
        frame_held(app, 16, &[key], &[key]);
    }

    #[test]
    fn 戦闘に入った直後に_hold_next_の枠と被弾予定のゲージがある() {
        let mut app = battle_app_with_relics(&[("hold", 1), ("next", 3)]);
        assert_eq!(count::<HoldPanel>(&mut app), 1);
        assert_eq!(count::<NextPanel>(&mut app), 1);
        assert_eq!(count::<Bout>(&mut app), 1);
        assert_eq!(count::<IncomingDue>(&mut app), 1);
        assert_eq!(count::<IncomingPending>(&mut app), 1);
        let world = app.world_mut();
        let shown = world
            .query_filtered::<&Visibility, With<NextPanel>>()
            .single(world)
            .unwrap();
        assert_ne!(*shown, Visibility::Hidden);
    }

    #[test]
    fn フォルダごとの_entity_は_印とデータを1つの_entity_に持つ() {
        let mut app = battle_app(1);
        let world = app.world_mut();
        assert_eq!(world.query::<(&Field, &Board)>().iter(world).count(), 1);
        assert_eq!(
            world.query::<(&Scorer, &ScoreBoard)>().iter(world).count(),
            1
        );
        assert_eq!(
            world
                .query::<(&Bout, &AttackQueue, &CountedScore, &Sprite)>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world
                .query::<(&Controller, &Gravity, &Shift, &SoftDrop)>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(count::<Banner>(&mut app), 1);
    }

    #[test]
    fn 敗北したら_キューは進まず攻撃も積まれない() {
        stops_after_defeat(|app| {
            app.world_mut().write_message(Attacked {
                lines: 2,
                delay: Duration::from_secs(9),
            });
            frame_held(app, 16, &[], &[]);
            queue_of(app).total_lines() == 2
        });
    }

    #[test]
    fn 敗北したら_左右移動_回転_ハードドロップが効かない() {
        stops_after_defeat(|app| {
            let before = moving(app);
            press(app, KeyCode::KeyA);
            moving(app).index().j != before.index().j
        });
        stops_after_defeat(|app| {
            let before = moving(app);
            press(app, KeyCode::KeyK);
            moving(app).direction() != before.direction()
        });
        stops_after_defeat(|app| {
            press(app, KeyCode::Space);
            score_of(app).score() > 0
        });
    }

    #[test]
    fn 敗北したら_重力もソフトドロップも止まる() {
        stops_after_defeat(|app| {
            let before = moving(app).index().i;
            (0..4).for_each(|_| frame_held(app, 250, &[], &[]));
            moving(app).index().i > before
        });
        stops_after_defeat(|app| {
            let before = moving(app).index().i;
            frame_held(app, 100, &[KeyCode::KeyS], &[]);
            moving(app).index().i > before && score_of(app).score() > 0
        });
    }

    #[test]
    fn 敗北したら_ホールドが効かない() {
        stops_after_defeat(|app| {
            press(app, KeyCode::KeyC);
            held(app).is_some()
        });
    }

    #[test]
    fn 敗北したら_次のミノが出ず_next_も補充されない() {
        stops_after_defeat(|app| {
            remove_moving(app);
            frame_held(app, 16, &[], &[]);
            has_moving(app)
        });
        stops_after_defeat(|app| {
            let world = app.world_mut();
            let next = world
                .query::<(Entity, &Queued)>()
                .iter(world)
                .find(|(_, queued)| queued.count() == 3)
                .map(|(entity, _)| entity)
                .unwrap();
            world.despawn(next);
            let before = next_count(app);
            frame_held(app, 16, &[], &[]);
            next_count(app) > before
        });
    }

    #[test]
    fn 勝って次の階の戦闘に入っても_前の戦闘の判定は残らない() {
        let mut app = battle_app(1);
        win_and_skip(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(count::<Defeated>(&mut app), 0);
        assert_eq!(count::<BattleJudged>(&mut app), 0);
        assert_eq!(count::<Bout>(&mut app), 1);
        // 点数表は、持っているカードで変わりうる。得点などは新しい。
        let table = crate::fixtures::table_of(&mut app);
        assert_eq!(score_of(&mut app), ScoreBoard::default().with_table(table));
        // 次の戦闘も、勝てば判定される(判定済みのまま始まらない)。
        win_and_skip(&mut app, 100);
        assert_eq!(run_of(&mut app).floor(), 3);
    }

    #[test]
    fn 戦闘を始め直すと_敗北_判定_キュー_ダメージにしたスコアは残らない() {
        let mut app = battle_app(1);
        let bout = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Bout>>()
                .single(world)
                .unwrap()
        };
        let entity = field(&mut app);
        app.world_mut()
            .entity_mut(entity)
            .insert(Defeated::new(DefeatCause::TopOut));
        app.world_mut().entity_mut(bout).insert((
            BattleJudged,
            CountedScore::new(700),
            AttackQueue::default().push(3, Duration::from_secs(9)),
        ));
        go(&mut app, AppState::Battle);
        assert_eq!(count::<Defeated>(&mut app), 0);
        assert_eq!(count::<BattleJudged>(&mut app), 0);
        assert_eq!(count::<Bout>(&mut app), 1);
        assert!(queue_of(&mut app).is_empty());
        let world = app.world_mut();
        let counted = *world.query::<&CountedScore>().single(world).unwrap();
        assert_eq!(counted, CountedScore::default());
        assert_eq!(
            board_of(&mut app)
                .rows()
                .iter()
                .flatten()
                .filter(|cell| cell.re != 0)
                .count(),
            0
        );
    }
}
