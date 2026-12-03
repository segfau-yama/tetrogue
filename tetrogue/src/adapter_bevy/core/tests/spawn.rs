use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, LOCK_DOWN_RESETS, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::services::{BevyCollisionService, BevySpawnService, NEXT_LEN};
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::spawn::SpawnService;
use std::collections::HashSet;

fn kinds(minos: &[Mino]) -> Vec<MinoKind> {
    minos.iter().map(|mino| mino.kind).collect()
}

fn is_one_of_each(kinds: &[MinoKind]) -> bool {
    kinds.len() == MinoKind::ALL.len() && kinds.iter().collect::<HashSet<_>>().len() == kinds.len()
}

fn waiting(kind: MinoKind, count: u32) -> Mino {
    Mino::spawned(kind, MinoState::Next, count)
}

#[test]
fn seven_bag_has_each_kind_once_in_next_state_with_counts_from_zero() {
    for _ in 0..20 {
        let bag = BevySpawnService::seven_bag();
        assert!(is_one_of_each(&kinds(&bag)));
        assert!(bag.iter().all(|mino| mino.state == MinoState::Next));
        assert_eq!(
            bag.iter().map(|mino| mino.count).collect::<Vec<_>>(),
            (0..7).collect::<Vec<_>>()
        );
    }
}

#[test]
fn seven_bag_shuffles_order() {
    // 20回とも同じ順番になる確率は、無視できるほど小さい。
    let first = kinds(&BevySpawnService::seven_bag());
    assert!((1..20).any(|_| kinds(&BevySpawnService::seven_bag()) != first));
}

#[test]
fn fill_next_adds_a_bag_when_fewer_than_the_display_count() {
    let queue = vec![waiting(MinoKind::I, 0), waiting(MinoKind::O, 1)];
    let filled = BevySpawnService::fill_next(queue.clone());
    assert_eq!(filled.len(), 9);
    assert_eq!(filled[..2], queue);
    assert!(is_one_of_each(&kinds(&filled[2..])));
    assert_eq!(
        filled.iter().map(|mino| mino.count).collect::<Vec<_>>(),
        (0..9).collect::<Vec<_>>()
    );
}

#[test]
fn fill_next_does_nothing_when_enough_are_waiting() {
    let full = BevySpawnService::fill_next(Vec::new());
    assert_eq!(full.len(), NEXT_LEN);
    assert_eq!(BevySpawnService::fill_next(full.clone()), full);
}

#[test]
fn fill_next_counts_only_next_state_minos() {
    let moving = Mino::new(MinoKind::T, Index { i: 1, j: 3 });
    let filled = BevySpawnService::fill_next(vec![moving]);
    assert_eq!(filled.len(), 8);
    assert_eq!(filled[0], moving);
    assert_eq!(filled[1].count, 0);
}

#[test]
fn next_moves_the_head_to_the_spawn_position_and_advances_the_queue() {
    let queue = vec![
        waiting(MinoKind::O, 1),
        waiting(MinoKind::T, 0),
        waiting(MinoKind::I, 2),
    ];
    let expected = vec![
        waiting(MinoKind::O, 0),
        Mino::spawned(MinoKind::T, MinoState::Move, LOCK_DOWN_RESETS),
        waiting(MinoKind::I, 1),
    ];
    assert_eq!(BevySpawnService::next(queue), expected);
    let spawned = Mino::spawned(MinoKind::T, MinoState::Move, LOCK_DOWN_RESETS);
    assert_eq!(spawned.index, Index { i: 1, j: 3 });
}

#[test]
fn next_does_nothing_while_a_mino_is_moving() {
    let queue = vec![
        Mino::new(MinoKind::S, Index { i: 4, j: 4 }),
        waiting(MinoKind::T, 0),
    ];
    assert_eq!(BevySpawnService::next(queue.clone()), queue);
}

#[test]
fn next_does_nothing_without_a_head() {
    assert_eq!(BevySpawnService::next(Vec::new()), Vec::new());
}

#[test]
fn spawned_mino_fits_empty_board() {
    let board = Board::new(10, 20, 2);
    for kind in MinoKind::ALL {
        let spawned = BevySpawnService::next(vec![waiting(kind, 0)]);
        assert!(
            !BevyCollisionService::check_collide(&spawned[0], &board),
            "{kind:?}"
        );
    }
}
