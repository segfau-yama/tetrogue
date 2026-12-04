use crate::fixtures::{
    app, battle_app_with, block, block_spawn, edited, empty_board, frame, frame_held, is_defeated,
    moving, remove_moving, score_of, set_board,
};
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::Mino;
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::shared::config::BoardConfig;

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
fn プレイヤーに点数表の既定値が付く() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(
        *world.query::<&ScoreTable>().single(world).unwrap(),
        ScoreTable::default()
    );
}

#[test]
fn 戦闘の開始時に_プレイヤーの点数表から得点板を作り直す() {
    let table = ScoreTable::new(
        [0, 200, 400, 600, 900],
        [400, 800, 1200, 1600],
        [800, 1200, 1800, 2000],
        3200,
        80,
        200,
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
    let world = app.world_mut();
    let after = world
        .query::<&Mino>()
        .iter(world)
        .copied()
        .find(|m| m.index() == before.index());
    assert_eq!(after, Some(before));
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
