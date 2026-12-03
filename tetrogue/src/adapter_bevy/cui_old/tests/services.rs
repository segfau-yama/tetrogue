use super::fixtures::{board, board_with_bottom_six, bottom_i, next, spawned};
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::services::{
    BevyHoldService, BevyPlacementService, BevySpawnService,
};
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_old::services::{CuiServices, finish_turn};
use crate::adapter_bevy::cui_old::legacy::traits::HoldService;
use crate::adapter_bevy::cui_old::legacy::traits::PlacementService;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;

// --- CuiServices ---

#[test]
fn placement_matches_core_services() {
    let board = board_with_bottom_six();
    let inside = bottom_i();
    let overlapped = Mino::new(MinoKind::I, Index { i: 20, j: 3 });
    for mino in [inside, overlapped] {
        assert_eq!(
            CuiServices::is_valid(&CuiBoard(board.clone()), &CuiMino(mino)),
            BevyPlacementService::is_valid(&board, &mino)
        );
    }
    assert_eq!(
        CuiServices::lock(CuiBoard(board.clone()), &CuiMino(inside)).0,
        BevyPlacementService::lock(board.clone(), &inside)
    );
    let high = Mino::new(MinoKind::T, Index { i: 2, j: 3 });
    assert_eq!(
        CuiServices::hard_drop(&CuiBoard(board.clone()), CuiMino(high)).0,
        BevyPlacementService::hard_drop(&board, high)
    );
}

#[test]
fn spawn_matches_core_services() {
    let kinds = [MinoKind::T, MinoKind::I, MinoKind::O];
    let (cui_next, cui_mino) = CuiServices::spawn(&CuiBoard(board()), CuiNext(next(&kinds)));
    let (bevy_next, bevy_mino) = BevySpawnService::spawn(&board(), next(&kinds));
    assert_eq!((cui_next.0, cui_mino.0), (bevy_next, bevy_mino));
}

#[test]
fn fill_next_appends_one_round() {
    let filled = CuiServices::fill_next(CuiNext(next(&[MinoKind::T, MinoKind::O]))).0;
    assert_eq!(filled.0.len(), 2 + MinoKind::ALL.len());
    assert_eq!(filled.0[..2], [MinoKind::T, MinoKind::O]);
    assert!(
        MinoKind::ALL
            .iter()
            .all(|kind| filled.0[2..].contains(kind))
    );
}

#[test]
fn hold_matches_core_services() {
    let holds = [
        Hold::default(),
        Hold {
            kind: Some(MinoKind::L),
            used: false,
        },
        Hold {
            kind: Some(MinoKind::L),
            used: true,
        },
    ];
    let mino = spawned(MinoKind::S);
    for hold in holds {
        let queue = next(&[MinoKind::T, MinoKind::I]);
        let (cui_hold, cui_next, cui_mino) = CuiServices::hold(
            &CuiBoard(board()),
            CuiHold(hold),
            CuiNext(queue.clone()),
            CuiMino(mino),
        );
        let (bevy_hold, bevy_next, bevy_mino) = BevyHoldService::hold(&board(), hold, queue, mino);
        assert_eq!(
            (cui_hold.0, cui_next.0, cui_mino.0),
            (bevy_hold, bevy_next, bevy_mino)
        );
    }
}

#[test]
fn unlock_hold_matches_core_services() {
    let hold = Hold {
        kind: Some(MinoKind::J),
        used: true,
    };
    assert_eq!(
        CuiServices::unlock_hold(CuiHold(hold)).0,
        BevyHoldService::unlock_hold(hold)
    );
}

#[test]
fn finish_turn_locks_clears_unlocks_and_spawns() {
    let hold = Hold {
        kind: Some(MinoKind::L),
        used: true,
    };
    let (board, hold, next, mino) = finish_turn(
        CuiBoard(board_with_bottom_six()),
        CuiHold(hold),
        CuiNext(next(&[MinoKind::T, MinoKind::O])),
        &CuiMino(bottom_i()),
    );
    // 最下段が揃って消え、盤面は空に戻る。
    assert_eq!(board.0, self::board());
    assert_eq!(
        hold.0,
        Hold {
            kind: Some(MinoKind::L),
            used: false
        }
    );
    assert_eq!(next.0, self::next(&[MinoKind::O]));
    assert_eq!(mino.0, spawned(MinoKind::T));
}
