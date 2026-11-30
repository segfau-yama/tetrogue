use super::fixtures::{board, board_with_bottom_six, bottom_i, next, spawned};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::{
    BevyHoldService, BevyPlacementService, BevySpawnService,
};
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext};
use crate::adapter_bevy::gui::services::{GuiServices, finish_turn};
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;

// --- GuiServices ---

#[test]
fn placement_matches_core_services() {
    let board = board_with_bottom_six();
    let inside = bottom_i();
    let overlapped = Mino::new(MinoKind::I, Index { i: 20, j: 3 });
    for mino in [inside, overlapped] {
        assert_eq!(
            GuiServices::is_valid(&GuiBoard(board.clone()), &GuiMino(mino)),
            BevyPlacementService::is_valid(&board, &mino)
        );
    }
    assert_eq!(
        GuiServices::lock(GuiBoard(board.clone()), &GuiMino(inside)).0,
        BevyPlacementService::lock(board.clone(), &inside)
    );
    let high = Mino::new(MinoKind::T, Index { i: 2, j: 3 });
    assert_eq!(
        GuiServices::hard_drop(&GuiBoard(board.clone()), GuiMino(high)).0,
        BevyPlacementService::hard_drop(&board, high)
    );
}

#[test]
fn spawn_matches_core_services() {
    let kinds = [MinoKind::T, MinoKind::I, MinoKind::O];
    let (gui_next, gui_mino) = GuiServices::spawn(&GuiBoard(board()), GuiNext(next(&kinds)));
    let (bevy_next, bevy_mino) = BevySpawnService::spawn(&board(), next(&kinds));
    assert_eq!((gui_next.0, gui_mino.0), (bevy_next, bevy_mino));
}

#[test]
fn fill_next_appends_one_round() {
    let filled = GuiServices::fill_next(GuiNext(next(&[MinoKind::T, MinoKind::O]))).0;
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
        let (gui_hold, gui_next, gui_mino) = GuiServices::hold(
            &GuiBoard(board()),
            GuiHold(hold),
            GuiNext(queue.clone()),
            GuiMino(mino),
        );
        let (bevy_hold, bevy_next, bevy_mino) = BevyHoldService::hold(&board(), hold, queue, mino);
        assert_eq!(
            (gui_hold.0, gui_next.0, gui_mino.0),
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
        GuiServices::unlock_hold(GuiHold(hold)).0,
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
        GuiBoard(board_with_bottom_six()),
        GuiHold(hold),
        GuiNext(next(&[MinoKind::T, MinoKind::O])),
        &GuiMino(bottom_i()),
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
