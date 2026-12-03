use crate::fixtures::{MOVE, facing};
use classic::core::models::board::Board;
use classic::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState, SPAWN_ROW,
};
use classic::core::services::BevyHoldService;
use std::time::Duration;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::hold::HoldService;

/// 出現位置(北向き)のミノ。
fn spawned(kind: MinoKind, state: MinoState) -> Mino {
    // 幅 10 の盤面の中央(I は 4x4、ほかは 3x3 の行列の左端)。
    let j = (10 - kind.shape().len() as i32) / 2;
    Mino::new(kind, Index { i: SPAWN_ROW, j }, Direction::North, state)
}

/// 動かしたあと(回転して、ロックダウンも進んだ)のミノ。
fn moving(kind: MinoKind) -> Mino {
    let mino = Mino::rotate_cw(Mino::soft_drop(facing(kind, 5, 4, Direction::North)));
    Mino::tick_lock_down(Mino::reset_lock_down(mino), Duration::from_millis(100))
}

fn held(kind: MinoKind, locked: bool) -> Mino {
    spawned(kind, MinoState::Hold { locked })
}

fn waiting(kind: MinoKind, count: u32) -> Mino {
    spawned(kind, MinoState::Next { count })
}

fn board() -> Board {
    Board::new(10, 20, 20)
}

#[test]
fn first_hold_locks_the_moving_mino_and_leaves_no_moving_mino() {
    let queue = vec![moving(MinoKind::T), waiting(MinoKind::I, 0)];
    let expected = vec![held(MinoKind::T, true), waiting(MinoKind::I, 0)];
    assert_eq!(BevyHoldService::hold(queue, &board()), expected);
}

#[test]
fn hold_swaps_with_the_held_mino_and_starts_the_lock_down_fresh() {
    let queue = vec![
        held(MinoKind::S, false),
        moving(MinoKind::T),
        waiting(MinoKind::I, 0),
    ];
    let swapped = BevyHoldService::hold(queue, &board());
    assert_eq!(
        swapped,
        vec![
            spawned(MinoKind::S, MOVE),
            held(MinoKind::T, true),
            waiting(MinoKind::I, 0),
        ]
    );
    assert_eq!(
        swapped[0].state(),
        MinoState::Move {
            count: LOCK_DOWN_COUNT,
            timer: LOCK_DOWN_TIME,
            last_rotation: None,
        }
    );
}

#[test]
fn hold_changes_nothing_while_locked() {
    let queue = vec![held(MinoKind::S, true), moving(MinoKind::T)];
    assert_eq!(BevyHoldService::hold(queue.clone(), &board()), queue);
}

#[test]
fn hold_changes_nothing_without_a_moving_mino() {
    let queue = vec![held(MinoKind::S, false), waiting(MinoKind::I, 0)];
    assert_eq!(BevyHoldService::hold(queue.clone(), &board()), queue);
}

#[test]
fn held_mino_returns_to_the_spawn_position_unrotated() {
    let hold = BevyHoldService::hold(vec![moving(MinoKind::T)], &board());
    assert_eq!(hold[0], held(MinoKind::T, true));
    assert_eq!(hold[0].direction(), Direction::North);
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
    let first = BevyHoldService::hold(vec![moving(MinoKind::T)], &board());
    // 次のミノが出ても、解除するまでは続けてホールドできない。
    let with_next = [first, vec![moving(MinoKind::I)]].concat();
    assert_eq!(
        BevyHoldService::hold(with_next.clone(), &board()),
        with_next
    );
    let again = BevyHoldService::hold(BevyHoldService::unlock_hold(with_next), &board());
    assert_eq!(again[0].state(), MOVE);
    assert_eq!(again[0].kind(), MinoKind::T);
    assert_eq!(again[1], held(MinoKind::I, true));
}
