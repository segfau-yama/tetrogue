use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::core::services::BevyHoldService;
use crate::tetris_core::services::hold::HoldService;

const ACTIVE_T: Mino = Mino {
    kind: MinoKind::T,
    index: Index { i: 10, j: 4 },
    direction: Direction::East,
};

const HOLDING_T: Hold = Hold {
    kind: Some(MinoKind::T),
    used: true,
};

/// T を操作していて、Next に I と O がある状態でホールドする。
fn hold_t(hold: Hold) -> (Hold, Next, Mino) {
    let next = Next(vec![MinoKind::I, MinoKind::O]);
    BevyHoldService::hold(&Board::new(10, 20, 2), hold, next, ACTIVE_T)
}

#[test]
fn first_hold_takes_next_head() {
    let expected = (
        HOLDING_T,
        Next(vec![MinoKind::O]),
        Mino::new(MinoKind::I, Index { i: 1, j: 3 }),
    );
    assert_eq!(hold_t(Hold::default()), expected);
}

#[test]
fn hold_swaps_with_held_mino_and_keeps_next() {
    let held = Hold {
        kind: Some(MinoKind::S),
        used: false,
    };
    let expected = (
        HOLDING_T,
        Next(vec![MinoKind::I, MinoKind::O]),
        Mino::new(MinoKind::S, Index { i: 1, j: 3 }),
    );
    assert_eq!(hold_t(held), expected);
}

#[test]
fn hold_changes_nothing_when_used() {
    let used = Hold {
        kind: Some(MinoKind::S),
        used: true,
    };
    let expected = (used, Next(vec![MinoKind::I, MinoKind::O]), ACTIVE_T);
    assert_eq!(hold_t(used), expected);
}

#[test]
fn unlock_hold_resets_only_used() {
    let expected = Hold {
        used: false,
        ..HOLDING_T
    };
    assert_eq!(BevyHoldService::unlock_hold(HOLDING_T), expected);
}
