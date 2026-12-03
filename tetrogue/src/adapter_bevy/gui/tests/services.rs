use super::fixtures::{board, board_with_bottom_six, bottom_i, held, next, spawned};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyGameOverService, BevyPlacementService, BevySpawnService,
    BevySpinService,
};
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext, GuiScore, LockResult};
use crate::adapter_bevy::gui::services::{GuiServices, finish_turn};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;
use crate::tetris_core::services::spin::SpinService;

// --- GuiServices ---

#[test]
fn placement_matches_core_services() {
    let board = board_with_bottom_six();
    let inside = bottom_i();
    let overlapped = Mino::new(MinoKind::I, Index { i: 20, j: 3 });
    for mino in [inside, overlapped] {
        assert_eq!(
            GuiServices::is_valid(&GuiBoard(board.clone()), &GuiMino(mino)),
            !BevyCollisionService::check_collide(&mino, &board)
        );
        assert_eq!(
            GuiServices::check_collide(&GuiMino(mino), &GuiBoard(board.clone())),
            BevyCollisionService::check_collide(&mino, &board)
        );
    }
    // ロックダウンが確定していないミノは固定できない。
    assert_eq!(
        GuiServices::lock(&GuiMino(inside), GuiBoard(board.clone())),
        None
    );
    let confirmed = <Mino as MinoModel>::lock_down(inside);
    assert_eq!(
        GuiServices::lock(&GuiMino(confirmed), GuiBoard(board.clone())).map(|board| board.0),
        BevyPlacementService::lock(&confirmed, board.clone())
    );
    let high = Mino::new(MinoKind::T, Index { i: 2, j: 3 });
    assert_eq!(
        GuiServices::ghost(GuiMino(high), &GuiBoard(board.clone())).0,
        BevyPlacementService::ghost(high, &board)
    );
    let score = ScoreBoard::default();
    let (dropped, dropped_score) =
        GuiServices::hard_drop(GuiMino(high), &GuiBoard(board.clone()), GuiScore(score));
    let (expected, expected_score) = BevyPlacementService::hard_drop(high, &board, score);
    assert_eq!((dropped.0, dropped_score.0), (expected, expected_score));
    // 落ちたぶん、1 マスにつき 2 点が入り、ロックダウンは確定する。
    assert_eq!(dropped.count, 0);
    assert_eq!(
        dropped_score.0.score,
        2 * (dropped.index.i - high.index.i) as u64
    );
}

#[test]
fn clear_spin_and_game_over_match_core_services() {
    let board = GuiBoard(board_with_bottom_six());
    let mino = GuiMino(bottom_i());
    let (cleared, score) = GuiServices::clear(
        GuiServices::lock(&GuiMino::lock_down(mino), board.clone()).unwrap(),
        GuiScore::default(),
        true,
    );
    let locked =
        BevyPlacementService::lock(&<Mino as MinoModel>::lock_down(mino.0), board.0.clone())
            .unwrap();
    let (expected, expected_score) =
        BevyPlacementService::clear(locked, ScoreBoard::default(), true);
    assert_eq!((cleared.0, score.0), (expected, expected_score));
    assert_eq!(
        GuiServices::check_spin(&mino, &board),
        BevySpinService::check_spin(&mino.0, &board.0)
    );
    assert_eq!(
        GuiServices::check_block_out(&mino, &board),
        BevyGameOverService::check_block_out(&mino.0, &board.0)
    );
    assert_eq!(
        GuiServices::check_lock_out(&mino, &board),
        BevyGameOverService::check_lock_out(&mino.0, &board.0)
    );
}

#[test]
fn spawn_matches_core_services() {
    let kinds = [MinoKind::T, MinoKind::I, MinoKind::O];
    let (gui_next, gui_mino) = GuiServices::spawn(GuiNext(next(&kinds)));
    let expected = BevySpawnService::next(next(&kinds));
    // 先頭が操作中のミノになり、残りのカウントが 1 減る。
    assert_eq!(gui_mino.map(|mino| mino.0), Some(spawned(MinoKind::T)));
    assert_eq!(gui_next.0, next(&[MinoKind::I, MinoKind::O]));
    assert_eq!(
        gui_next
            .0
            .iter()
            .chain(gui_mino.iter().map(|mino| &mino.0))
            .count(),
        expected.len()
    );
    // 空なら、ミノは出ない。
    assert_eq!(
        GuiServices::spawn(GuiNext::default()),
        (GuiNext::default(), None)
    );
}

#[test]
fn fill_next_appends_one_round() {
    let queue = next(&[MinoKind::T, MinoKind::O]);
    let filled = GuiServices::fill_next(GuiNext(queue.clone())).0;
    assert_eq!(filled.len(), 2 + MinoKind::ALL.len());
    assert_eq!(filled[..2], queue[..]);
    assert!(
        MinoKind::ALL
            .iter()
            .all(|kind| filled[2..].iter().any(|mino| mino.kind == *kind))
    );
    // 補った分のカウントは、続きの順番になる。
    assert!(
        filled
            .iter()
            .zip(0..)
            .all(|(mino, count)| mino.count == count)
    );
}

#[test]
fn hold_swaps_with_held_mino_or_takes_next() {
    let mino = spawned(MinoKind::S);
    let queue = next(&[MinoKind::T, MinoKind::I]);
    // ホールドが空なら、Next の先頭が出る。
    let (hold, new_next, new_mino) =
        GuiServices::hold(GuiHold(None), GuiNext(queue.clone()), GuiMino(mino));
    assert_eq!(hold.0, held(MinoKind::S, true));
    assert_eq!(new_next.0, next(&[MinoKind::I]));
    assert_eq!(new_mino.0, spawned(MinoKind::T));
    // ホールドがあれば、入れ替わる。Next は変わらない。
    let (hold, new_next, new_mino) = GuiServices::hold(
        GuiHold(held(MinoKind::L, false)),
        GuiNext(queue.clone()),
        GuiMino(mino),
    );
    assert_eq!(hold.0, held(MinoKind::S, true));
    assert_eq!(new_next.0, queue);
    assert_eq!(new_mino.0, spawned(MinoKind::L));
    // 固定するまでホールドできない。
    let locked = GuiHold(held(MinoKind::L, true));
    assert_eq!(
        GuiServices::hold(locked, GuiNext(queue.clone()), GuiMino(mino)),
        (locked, GuiNext(queue), GuiMino(mino))
    );
}

#[test]
fn unlock_hold_clears_lock() {
    assert_eq!(
        GuiServices::unlock_hold(GuiHold(held(MinoKind::J, true))),
        GuiHold(held(MinoKind::J, false))
    );
    assert_eq!(GuiServices::unlock_hold(GuiHold(None)), GuiHold(None));
}

#[test]
fn finish_turn_locks_clears_unlocks_and_spawns() {
    let queue = [
        MinoKind::T,
        MinoKind::O,
        MinoKind::I,
        MinoKind::S,
        MinoKind::Z,
        MinoKind::J,
        MinoKind::L,
    ];
    let finished = finish_turn(
        &GuiBoard(board_with_bottom_six()),
        GuiHold(held(MinoKind::L, true)),
        GuiNext(next(&queue)),
        &GuiMino(bottom_i()),
        GuiScore::default(),
    );
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(finished.board.0, board());
    assert_eq!(finished.hold.0, held(MinoKind::L, false));
    assert_eq!(finished.next.0, next(&queue[1..]));
    assert_eq!(finished.mino.0, spawned(MinoKind::T));
    assert!(!finished.lock_out);
    assert_eq!(finished.rows, vec![21]);
    assert_eq!(finished.cells, bottom_i().cells());
    // 1 ライン消しの 100 点に、Perfect Clear の 800 点。
    assert_eq!(finished.score.0.score, 900);
    assert_eq!(finished.score.0.lines, 1);
    assert_eq!(
        finished.result,
        LockResult {
            lines: 1,
            perfect_clear: true,
            points: 900,
            ..LockResult::default()
        }
    );
}

#[test]
fn finish_turn_refills_next_before_spawning() {
    let finished = finish_turn(
        &GuiBoard(board()),
        GuiHold(None),
        GuiNext(next(&[MinoKind::T])),
        &GuiMino(Mino::new(MinoKind::O, Index { i: 20, j: 3 })),
        GuiScore::default(),
    );
    // 1 個だけでも、足してから出すので、次のミノが出て、Next は表示数を保つ。
    assert_eq!(finished.mino.0, spawned(MinoKind::T));
    assert_eq!(finished.next.0.len(), MinoKind::ALL.len());
}

#[test]
fn finish_turn_marks_lock_out_when_mino_is_above_visible_rows() {
    let finished = finish_turn(
        &GuiBoard(board()),
        GuiHold(None),
        GuiNext(next(&[MinoKind::T])),
        &GuiMino(Mino::new(MinoKind::O, Index { i: 0, j: 3 })),
        GuiScore::default(),
    );
    assert!(finished.lock_out);
}

#[test]
fn finish_turn_judges_spin_before_locking() {
    // 回転で入り、上下左右に動けない位置に置くと、スピンになる。
    let rotated = GuiMino(<Mino as MinoModel>::rotate_cw(super::fixtures::t_at(5, 3)));
    let enclosed = GuiBoard(super::fixtures::board_filled_except(rotated.0));
    let finished = finish_turn(
        &enclosed,
        GuiHold(None),
        GuiNext(next(&[MinoKind::T])),
        &rotated,
        GuiScore::default(),
    );
    assert!(finished.result.spin);
    assert!(finished.score.0.spin);
    // 回転の記録がないミノは、同じ位置でもスピンにならない。
    let plain = finish_turn(
        &enclosed,
        GuiHold(None),
        GuiNext(next(&[MinoKind::T])),
        &GuiMino(Mino {
            last_rotation: None,
            ..rotated.0
        }),
        GuiScore::default(),
    );
    assert!(!plain.result.spin);
}
