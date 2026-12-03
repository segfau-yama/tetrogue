use crate::adapter_bevy::core::models::mino::{LOCK_DOWN_RESETS, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::services::BevyHoldService;
use crate::tetris_core::services::hold::HoldService;

fn moving(kind: MinoKind) -> Mino {
    // 動かしたあとのミノ。
    Mino {
        count: 3,
        direction: crate::adapter_bevy::core::models::mino::Direction::East,
        ..Mino::spawned(kind, MinoState::Move, 0)
    }
}

fn held(kind: MinoKind, locked: bool) -> Mino {
    Mino {
        locked,
        ..Mino::spawned(kind, MinoState::Hold, 0)
    }
}

fn waiting(kind: MinoKind, count: u32) -> Mino {
    Mino::spawned(kind, MinoState::Next, count)
}

#[test]
fn first_hold_locks_the_moving_mino_and_leaves_no_moving_mino() {
    let queue = vec![moving(MinoKind::T), waiting(MinoKind::I, 0)];
    let expected = vec![held(MinoKind::T, true), waiting(MinoKind::I, 0)];
    assert_eq!(BevyHoldService::hold(queue), expected);
}

#[test]
fn hold_swaps_with_the_held_mino_and_locks() {
    let queue = vec![
        held(MinoKind::S, false),
        moving(MinoKind::T),
        waiting(MinoKind::I, 0),
    ];
    let expected = vec![
        Mino::spawned(MinoKind::S, MinoState::Move, LOCK_DOWN_RESETS),
        held(MinoKind::T, true),
        waiting(MinoKind::I, 0),
    ];
    assert_eq!(BevyHoldService::hold(queue), expected);
}

#[test]
fn hold_changes_nothing_while_locked() {
    let queue = vec![held(MinoKind::S, true), moving(MinoKind::T)];
    assert_eq!(BevyHoldService::hold(queue.clone()), queue);
}

#[test]
fn hold_changes_nothing_without_a_moving_mino() {
    let queue = vec![held(MinoKind::S, false), waiting(MinoKind::I, 0)];
    assert_eq!(BevyHoldService::hold(queue.clone()), queue);
}

#[test]
fn held_mino_returns_to_the_spawn_position_unrotated() {
    let hold = BevyHoldService::hold(vec![moving(MinoKind::T)]);
    assert_eq!(hold[0], held(MinoKind::T, true));
    assert_eq!(hold[0].last_rotation, None);
}

#[test]
fn unlock_hold_unlocks_only_the_held_mino() {
    let queue = vec![
        held(MinoKind::S, true),
        moving(MinoKind::T),
        waiting(MinoKind::I, 0),
    ];
    let expected = vec![
        held(MinoKind::S, false),
        moving(MinoKind::T),
        waiting(MinoKind::I, 0),
    ];
    assert_eq!(BevyHoldService::unlock_hold(queue), expected);
}

#[test]
fn hold_is_possible_once_per_lock_and_again_after_unlock() {
    let first = BevyHoldService::hold(vec![moving(MinoKind::T)]);
    // 次のミノが出ても、解除するまでは続けてホールドできない。
    let with_next = [first, vec![moving(MinoKind::I)]].concat();
    assert_eq!(BevyHoldService::hold(with_next.clone()), with_next);
    let again = BevyHoldService::hold(BevyHoldService::unlock_hold(with_next));
    assert_eq!(again[0].state, MinoState::Move);
    assert_eq!(again[0].kind, MinoKind::T);
    assert_eq!(again[1], held(MinoKind::I, true));
}
