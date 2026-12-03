use super::fixtures::{
    BOTTOM, MOVE, block, board, board_with_bottom_six, bottom_i, edited, held, mino_at, next,
    spawned, t_at,
};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyGameOverService, BevyHoldService, BevyPlacementService,
    BevySpawnService, BevySpinService, BevySuperRotationService,
};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiHold, CuiMino, CuiNext, CuiScoreBoard};
use crate::adapter_bevy::cui_new::services::{CuiServices, finish_turn, join, split};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;
use crate::tetris_core::services::spawn::SpawnService;
use crate::tetris_core::services::spin::SpinService;
use num_complex::Complex;

/// ロックダウンを確定させた(固定できる)ミノ。
fn confirmed(mino: Mino) -> Mino {
    Mino::lock_down(mino)
}

/// `Move` 状態の回数。
fn count_of(mino: &Mino) -> u32 {
    match mino.state() {
        MinoState::Move { count, .. } => count,
        state => panic!("操作中のミノではない: {state:?}"),
    }
}

// --- CuiServices ---

#[test]
fn collision_matches_core_services() {
    let board = board_with_bottom_six();
    let overlapped = mino_at(MinoKind::I, BOTTOM - 1, 3);
    for mino in [bottom_i(), overlapped] {
        assert_eq!(
            CuiServices::check_collide(&CuiMino(mino), &CuiBoard(board.clone())),
            BevyCollisionService::check_collide(&mino, &board)
        );
    }
    assert!(!CuiServices::check_collide(
        &CuiMino(bottom_i()),
        &CuiBoard(board)
    ));
}

#[test]
fn placement_matches_core_services() {
    let board = board_with_bottom_six();
    let inside = confirmed(bottom_i());
    assert_eq!(
        CuiServices::lock(&CuiMino(inside), CuiBoard(board.clone())).map(|locked| locked.0),
        BevyPlacementService::lock(&inside, board.clone())
    );
    // ロックダウンが確定していないミノは、固定しない。
    assert_eq!(
        CuiServices::lock(&CuiMino(bottom_i()), CuiBoard(board.clone())),
        None
    );
    let high = t_at(2, 3);
    assert_eq!(
        CuiServices::ghost(CuiMino(high), &CuiBoard(board.clone())).0,
        BevyPlacementService::ghost(high, &board)
    );
    let (mino, score_board) = CuiServices::hard_drop(
        CuiMino(high),
        &CuiBoard(board.clone()),
        CuiScoreBoard::default(),
    );
    let (bevy_mino, bevy_score_board) =
        BevyPlacementService::hard_drop(high, &board, ScoreBoard::default());
    assert_eq!((mino.0, score_board.0), (bevy_mino, bevy_score_board));
    // ハードドロップは、ロックダウンを確定させ、落ちたセルごとに2点を加える。
    assert_eq!(count_of(&mino), 0);
    assert_eq!(
        score_board.score(),
        2 * (mino.index().i - high.index().i) as u64
    );
}

#[test]
fn clear_matches_core_services() {
    let board = board_with_bottom_six();
    let locked = BevyPlacementService::lock(&confirmed(bottom_i()), board).unwrap();
    for spin in [false, true] {
        let (cui_board, cui_score_board) =
            CuiServices::clear(CuiBoard(locked.clone()), CuiScoreBoard::default(), spin);
        let (bevy_board, bevy_score_board) =
            BevyPlacementService::clear(locked.clone(), ScoreBoard::default(), spin);
        assert_eq!(
            (cui_board.0, cui_score_board.0),
            (bevy_board, bevy_score_board)
        );
    }
}

#[test]
fn spin_and_game_over_match_core_services() {
    let board = board_with_bottom_six();
    // 回転の記録が付いた(直前の操作が回転だった)ミノ。
    let rotated = Mino::rotate_cw(Mino::rotate_ccw(bottom_i()));
    for mino in [bottom_i(), rotated] {
        assert_eq!(
            CuiServices::check_spin(&CuiMino(mino), &CuiBoard(board.clone())),
            BevySpinService::check_spin(&mino, &board)
        );
        assert_eq!(
            CuiServices::check_block_out(&CuiMino(mino), &CuiBoard(board.clone())),
            BevyGameOverService::check_block_out(&mino, &board)
        );
        assert_eq!(
            CuiServices::check_lock_out(&CuiMino(mino), &CuiBoard(board.clone())),
            BevyGameOverService::check_lock_out(&mino, &board)
        );
    }
}

#[test]
fn spawn_matches_core_services() {
    let minos = next(&[MinoKind::T, MinoKind::I, MinoKind::O]);
    assert_eq!(
        CuiServices::next(minos.clone()),
        BevySpawnService::next(minos)
    );
}

#[test]
fn fill_next_appends_one_round() {
    let waiting = next(&[MinoKind::T, MinoKind::O]);
    let filled = CuiServices::fill_next(waiting.clone());
    assert_eq!(filled.len(), 2 + MinoKind::ALL.len());
    assert_eq!(filled[..2], waiting);
    assert!(
        MinoKind::ALL
            .iter()
            .all(|&kind| filled[2..].iter().any(|mino| mino.kind() == kind))
    );
}

#[test]
fn rotation_matches_super_rotation_service() {
    // 左端の縦向きの I は、そのままでは回転できないが、SRS の壁蹴りで置ける。
    let board = board();
    let vertical = Mino::new(MinoKind::I, Index { i: 25, j: -2 }, Direction::East, MOVE);
    let (cw, ccw, half) = (
        CuiServices::rotate_cw(CuiMino(vertical), &CuiBoard(board.clone())),
        CuiServices::rotate_ccw(CuiMino(vertical), &CuiBoard(board.clone())),
        CuiServices::rotate_half(CuiMino(vertical), &CuiBoard(board.clone())),
    );
    assert_eq!(cw.0, BevySuperRotationService::rotate_cw(vertical, &board));
    assert_eq!(
        ccw.0,
        BevySuperRotationService::rotate_ccw(vertical, &board)
    );
    assert_eq!(
        half.0,
        BevySuperRotationService::rotate_half(vertical, &board)
    );
    assert_ne!(cw.0, vertical);
    assert!(!BevyCollisionService::check_collide(&cw.0, &board));
    // 回転できなければ、受け取ったミノをそのまま返す。
    let stuck = t_at(25, 3);
    let full = edited(&board, |i, j, cell| {
        if stuck.cells().contains(&Index { i, j }) {
            Complex::ZERO
        } else if i >= 24 {
            block(MinoKind::Z)
        } else {
            cell
        }
    });
    assert_eq!(
        CuiServices::rotate_cw(CuiMino(stuck), &CuiBoard(full)).0,
        stuck
    );
}

#[test]
fn hold_matches_core_services() {
    let minos = [
        vec![spawned(MinoKind::S)],
        vec![spawned(MinoKind::S), held(MinoKind::L, false)],
        vec![spawned(MinoKind::S), held(MinoKind::L, true)],
    ];
    for minos in minos {
        let minos = [minos, next(&[MinoKind::T, MinoKind::I])].concat();
        assert_eq!(
            CuiServices::hold(minos.clone()),
            BevyHoldService::hold(minos.clone())
        );
        assert_eq!(
            CuiServices::unlock_hold(minos.clone()),
            BevyHoldService::unlock_hold(minos)
        );
    }
}

#[test]
fn join_and_split_are_inverse_by_state() {
    let mino = CuiMino(spawned(MinoKind::S));
    let queue = CuiNext(next(&[MinoKind::T, MinoKind::I]));
    let hold = CuiHold(vec![held(MinoKind::L, true)]);
    let minos = join(Some(&mino), &queue, &hold);
    assert_eq!(minos.len(), 4);
    assert_eq!(split(minos), (Some(mino), queue.clone(), hold.clone()));
    // 操作中のミノがなければ、split も None を返す。
    assert_eq!(split(join(None, &queue, &hold)), (None, queue, hold));
}

#[test]
fn finish_turn_locks_clears_unlocks_and_spawns() {
    let turn = finish_turn(
        CuiBoard(board_with_bottom_six()),
        CuiScoreBoard::default(),
        CuiHold(vec![held(MinoKind::L, true)]),
        CuiNext(next(&[MinoKind::T, MinoKind::O])),
        &CuiMino(confirmed(bottom_i())),
    );
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(turn.board.0, board());
    assert_eq!(turn.hold.0, [held(MinoKind::L, false)]);
    assert_eq!(turn.mino.0, spawned(MinoKind::T));
    // Next は、補充して1個出したので、残りの O と1巡分になり、カウントが詰まっている。
    assert_eq!(turn.next.0.len(), 1 + MinoKind::ALL.len());
    assert_eq!(turn.next.0[0], next(&[MinoKind::O])[0]);
    assert!(
        turn.next
            .0
            .iter()
            .all(|mino| matches!(mino.state(), MinoState::Next { .. }))
    );
    assert_eq!(
        turn.next
            .0
            .iter()
            .map(|mino| mino.state())
            .collect::<Vec<_>>(),
        (0..8)
            .map(|count| MinoState::Next { count })
            .collect::<Vec<_>>()
    );
    // 1ライン消去(レベル 1 の 100 点)で盤面が空になったので、パーフェクトクリア(800 点)も入る。
    assert_eq!(
        (
            turn.score_board.score(),
            turn.score_board.lines(),
            turn.score_board.perfect_clear()
        ),
        (900, 1, true)
    );
    assert!(!turn.locked_out);
}

#[test]
fn finish_turn_does_nothing_until_lock_down_is_confirmed() {
    // 回数が残っているミノは固定しない。何も変えず、ミノもそのまま。
    let mino = Mino::new(
        MinoKind::I,
        bottom_i().index(),
        bottom_i().direction(),
        MinoState::Move {
            count: 1,
            timer: std::time::Duration::from_millis(100),
            last_rotation: None,
        },
    );
    let turn = finish_turn(
        CuiBoard(board_with_bottom_six()),
        CuiScoreBoard::default(),
        CuiHold(vec![held(MinoKind::L, true)]),
        CuiNext(next(&[MinoKind::T, MinoKind::O])),
        &CuiMino(mino),
    );
    assert_eq!(turn.board.0, board_with_bottom_six());
    assert_eq!(turn.mino.0, mino);
    assert_eq!(turn.hold.0, [held(MinoKind::L, true)]);
    assert_eq!(turn.next.0, next(&[MinoKind::T, MinoKind::O]));
    assert_eq!(turn.score_board, CuiScoreBoard::default());
    assert!(!turn.locked_out);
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
fn finish_turn_passes_spin_of_rotated_mino_to_the_score() {
    let score = |mino: Mino| {
        finish_turn(
            CuiBoard(board_with_tight_slot()),
            CuiScoreBoard::default(),
            CuiHold::default(),
            CuiNext(next(&[MinoKind::O])),
            &CuiMino(confirmed(mino)),
        )
        .score_board
    };
    // 動けない位置で、直前の操作が回転なら、スピンとして 2 ライン分(スピンの表の 1200 点)が入る。
    let rotated = score(Mino::rotate_cw(Mino::rotate_ccw(t_at(37, 3))));
    assert_eq!(
        (rotated.score(), rotated.lines(), rotated.spin()),
        (1200, 2, true)
    );
    // 回転でなければ、通常の 2 ライン(300 点)。
    let plain = score(t_at(37, 3));
    assert_eq!(
        (plain.score(), plain.lines(), plain.spin()),
        (300, 2, false)
    );
}

#[test]
fn finish_turn_reports_lock_out_only_above_the_visible_rows() {
    let turn = |mino: Mino| {
        finish_turn(
            CuiBoard(board()),
            CuiScoreBoard::default(),
            CuiHold::default(),
            CuiNext(next(&[MinoKind::O])),
            &CuiMino(confirmed(mino)),
        )
    };
    // 隠し行(上から20行)に収まる O は、ロックアウト。
    assert!(turn(mino_at(MinoKind::O, 18, 3)).locked_out);
    assert!(!turn(mino_at(MinoKind::O, 19, 3)).locked_out);
}
