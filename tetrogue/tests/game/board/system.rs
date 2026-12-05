use crate::fixtures::{
    app, battle_app_with, block, block_spawn, board_of, edited, empty_board, frame, frame_held, go,
    grant_cards, is_defeated, moving, player, remove_moving, score_of, set_board, table_of, wait,
};
use bevy::prelude::{ChildOf, Entity, With};
use num_complex::Complex;
use tetrogue::game::core::models::board::{Board, GARBAGE};
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::shared::component::Card;
use tetrogue::game::shared::config::BoardConfig;
use tetrogue::game::shared::schedule::AppState;

#[test]
fn 戦闘の盤面の_entity_に盤面が付く() {
    let mut app = app();
    let world = app.world_mut();
    let config = BoardConfig::load();
    let board = world.query::<&Board>().single(world).unwrap();
    assert_eq!(board.width(), config.width);
    assert_eq!(board.hidden_rows(), config.hidden_rows);
    assert_eq!(board.rows().len(), config.hidden_rows + config.visible_rows);
}

#[test]
fn 得点板は盤面とは別の_entity_で_戦闘ごとに新しく作られる() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(
        *world.query::<&ScoreBoard>().single(world).unwrap(),
        ScoreBoard::default()
    );
    assert_eq!(
        world.query::<(&Board, &ScoreBoard)>().iter(world).count(),
        0
    );
}

#[test]
fn 戦闘の開始時に_プレイヤーの点数表から得点板を作り直す() {
    let table = ScoreTable::new(
        [0, 200, 400, 600, 900],
        [400, 800, 1200, 1600],
        [800, 1200, 1800, 2000],
        3200,
        50,
        150,
    );
    let mut app = battle_app_with(&[], |player| {
        player.insert(table);
    });
    assert_eq!(score_of(&mut app).table(), table);
    assert_eq!(score_of(&mut app), ScoreBoard::default().with_table(table));
}

#[test]
fn プレイヤーは1人だけ() {
    let mut app = app();
    (0..3).for_each(|_| frame(&mut app, 16, &[], &[]));
    let world = app.world_mut();
    assert_eq!(world.query::<&Board>().iter(world).count(), 1);
}

#[test]
fn 出たミノが盤面と重なるとブロックアウト() {
    let mut app = app();
    // 出現位置(行 19〜20、列 3〜5)に固定済みのブロックを置いて、次のミノを出す。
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
    assert!(!is_defeated(&mut app));
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
}

#[test]
fn 空の盤面に出たミノはブロックアウトではない() {
    let mut app = app();
    set_board(&mut app, empty_board());
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app));
    let _ = moving(&mut app);
}

#[test]
fn 敗北したら操作中のミノは動かない() {
    let mut app = app();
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
    frame_held(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    let before = moving(&mut app);
    frame_held(&mut app, 2000, &[bevy::input::keyboard::KeyCode::KeyA], &[]);
    assert_eq!(moving(&mut app), before);
}

#[test]
fn ブロックアウトの原因が敗北に残る() {
    use tetrogue::game::board::component::{DefeatCause, Defeated};
    let mut app = app();
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let defeated = world.query::<&Defeated>().single(world).unwrap();
    assert_eq!(defeated.cause(), DefeatCause::BlockOut);
}

#[test]
fn board_size_は盤面の大きさを持つ() {
    use tetrogue::game::shared::component::BoardSize;
    let size = BoardSize::new(12, 22, 20);
    assert_eq!(
        (size.width(), size.visible_rows(), size.hidden_rows()),
        (12, 22, 20)
    );
}

#[test]
#[should_panic(expected = "盤面の幅")]
fn board_size_は出現できない幅を拒否する() {
    tetrogue::game::shared::component::BoardSize::new(3, 20, 20);
}

#[test]
#[should_panic(expected = "表示する行")]
fn board_size_は表示行_0_を拒否する() {
    tetrogue::game::shared::component::BoardSize::new(10, 0, 20);
}

#[test]
#[should_panic(expected = "隠し行")]
fn board_size_は隠し行_0_を拒否する() {
    tetrogue::game::shared::component::BoardSize::new(10, 20, 0);
}

// 代償つき強化カード(開始時ラインの代償)

/// 下から `lines` 段が穴1つのおじゃま行で、それより上がすべて空であることを確かめる。
fn assert_bottom_garbage(board: &Board, lines: usize) {
    let total = board.rows().len();
    let width = board.width();
    let garbage = Complex::new(GARBAGE, 0);
    for (i, row) in board.rows().iter().enumerate() {
        if i < total - lines {
            assert!(
                row.iter().all(|&c| c == Complex::ZERO),
                "行 {i} は空のはず: {row:?}"
            );
        } else {
            let holes = row.iter().filter(|&&c| c == Complex::ZERO).count();
            let blocks = row.iter().filter(|&&c| c == garbage).count();
            assert_eq!(
                (holes, blocks),
                (1, width - 1),
                "行 {i} は穴1つのおじゃま行のはず: {row:?}"
            );
        }
    }
}

#[test]
fn 開始時ラインの代償カードは_定義があるだけでは盤面は空のまま() {
    let mut app = app();
    assert_bottom_garbage(&board_of(&mut app), 0);
}

#[test]
fn 開始時ラインの代償カードは_レベルごとに下から2段ずつおじゃま行を積み_消去スコア倍率を25パーセントずつ上げる()
 {
    let mut app = app();
    grant_cards(&mut app, &[("tradeoff_start_lines", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 125);
    assert_bottom_garbage(&board_of(&mut app), 2);

    // 戦闘を作り直しても同じ2段(冪等)。
    go(&mut app, AppState::Battle);
    assert_bottom_garbage(&board_of(&mut app), 2);

    // Lv2 で 4 段・消去スコア 150%。
    grant_cards(&mut app, &[("tradeoff_start_lines", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 150);
    assert_bottom_garbage(&board_of(&mut app), 4);

    // 手放して戦闘を作り直すと、空の盤面と 100% に戻る。
    let p = player(&mut app);
    let world = app.world_mut();
    let owned = world
        .query_filtered::<(Entity, &ChildOf), With<Card>>()
        .iter(world)
        .filter(|(_, child_of)| child_of.parent() == p)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in owned {
        world.despawn(entity);
    }
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 100);
    assert_bottom_garbage(&board_of(&mut app), 0);
}

#[test]
fn 開始時ラインの代償カードを持っていても_ミスからの復活時は空の盤面になる() {
    let mut app = app();
    grant_cards(&mut app, &[("tradeoff_start_lines", 2)]);
    go(&mut app, AppState::Battle);
    assert_bottom_garbage(&board_of(&mut app), 4);

    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));

    // 1.5 秒の停止後に復活すると、空の盤面から再開する。
    wait(&mut app, 1600);
    assert!(!is_defeated(&mut app));
    assert_bottom_garbage(&board_of(&mut app), 0);
}
