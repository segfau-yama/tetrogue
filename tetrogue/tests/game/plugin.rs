//! プラグイン全体を、手で進めた時間とキーで動かす。
use crate::fixtures::{
    app, board_of, frame, frame_held, is_defeated, locked, moving, next_count, score_of,
};
use bevy::input::keyboard::KeyCode;
use tetrogue::game::core::models::mino::{Mino, MinoState};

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
        let world = app.world_mut();
        let moving_count = world
            .query::<&Mino>()
            .iter(world)
            .filter(|mino| matches!(mino.state(), MinoState::Move { .. }))
            .count();
        assert!(moving_count <= 1);
    });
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
        battle_app, block_spawn, count, frame, go, kill_enemy, run_of, state_of, tap, texts,
        title_app,
    };
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::*;
    use tetrogue::game::battle::component::{AttackQueue, DueFill, PendingFill};
    use tetrogue::game::board::component::{Cell, DefeatedCover};
    use tetrogue::game::core::models::board::Board;
    use tetrogue::game::core::models::mino::Mino;
    use tetrogue::game::core::models::score_board::ScoreBoard;
    use tetrogue::game::core::services::spawn::random::NEXT_LEN;
    use tetrogue::game::enemy::component::{AttackFill, Enemy, EnemyPanel, HealthFill};
    use tetrogue::game::mino::component::Ghost;
    use tetrogue::game::next::component::NextPanel;
    use tetrogue::game::shared::schedule::AppState;
    use tetrogue::game::title::component::{Menu, MenuItem};

    /// 戦闘の Entity の数。階が変わっても、同じ数になる。
    fn battle_entities(app: &mut App) -> [usize; 14] {
        [
            count::<Board>(app),
            count::<ScoreBoard>(app),
            count::<AttackQueue>(app),
            count::<Enemy>(app),
            count::<EnemyPanel>(app),
            count::<AttackFill>(app),
            count::<HealthFill>(app),
            count::<DueFill>(app),
            count::<PendingFill>(app),
            count::<Cell>(app),
            count::<Mino>(app),
            count::<Ghost>(app),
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
        assert_eq!(count::<MenuItem>(&mut app), 2);
        assert_eq!(battle_entities(&mut app), [0; 14]);
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn 戦闘に入るとタイトルが消え_戦闘の_entity_が作られる() {
        let mut app = title_app();
        go(&mut app, AppState::Battle);
        assert_eq!(count::<Menu>(&mut app), 0);
        assert_eq!(count::<MenuItem>(&mut app), 0);
        let entities = battle_entities(&mut app);
        assert_eq!(&entities[..9], &[1, 1, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(entities[9], 200);
        // 操作中のミノ 1 つと、Next の待ち行列(合わせて `NEXT_LEN`)。
        assert_eq!(entities[10], NEXT_LEN);
        assert_eq!(&entities[11..], &[1, 2, 1]);
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn 次の階の戦闘に入っても_戦闘の_entity_は同じ数で_重複しない() {
        let mut app = battle_app(1);
        let first = battle_entities(&mut app);
        let texts_first = texts(&mut app).len();
        for _ in 0..3 {
            kill_enemy(&mut app, 100);
            frame(&mut app, 16, &[], &[]);
            frame(&mut app, 16, &[], &[]);
            assert_eq!(battle_entities(&mut app), first);
            assert_eq!(texts(&mut app).len(), texts_first);
            assert_eq!(camera(&mut app), 1);
        }
        assert_eq!(run_of(&app).floor(), 4);
    }

    #[test]
    fn ラン終了に入ると_戦闘の_entity_が消え_結果が出る() {
        let mut app = battle_app(1);
        block_spawn(&mut app);
        frame(&mut app, 16, &[], &[]);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::RunEnd);
        assert_eq!(battle_entities(&mut app), [0; 14]);
        assert!(texts(&mut app).contains(&"RUN OVER".to_string()));
        assert_eq!(camera(&mut app), 1);
    }

    #[test]
    fn タイトルから戦闘_敗北_ラン終了_タイトルと一巡できる() {
        let mut app = title_app();
        // ラン開始を決定する。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        // 1階の敵を倒して、2階へ。
        kill_enemy(&mut app, 100);
        frame(&mut app, 16, &[], &[]);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(run_of(&app).floor(), 2);
        // 2階で敗北する。
        block_spawn(&mut app);
        frame(&mut app, 16, &[], &[]);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::RunEnd);
        let shown = texts(&mut app);
        assert!(shown.contains(&"CAUSE  BLOCK OUT".to_string()));
        assert!(shown.contains(&"FLOOR REACHED  2".to_string()));
        assert!(shown.contains(&"ENEMIES DEFEATED  1".to_string()));
        assert!(shown.contains(&"TOTAL SCORE  100".to_string()));
        // タイトルへ戻る。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Title);
        assert_eq!(count::<Menu>(&mut app), 1);
        assert_eq!(count::<MenuItem>(&mut app), 2);
        assert_eq!(battle_entities(&mut app), [0; 14]);
        // もう一度ラン開始すると、1階から。
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(run_of(&app).floor(), 1);
        assert_eq!(run_of(&app).total_score(), 0);
        assert_eq!(battle_entities(&mut app)[0], 1);
    }
}
