use crate::fixtures::{MOVE, mino};
use classic::core::models::board::Board;
use classic::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState, SPAWN_ROW};
use classic::core::services::{BevyCollisionService, BevySpawnService, NEXT_LEN};
use std::collections::HashSet;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::spawn::SpawnService;
use tetris_core::services::supply::SupplyService;

fn kinds(minos: &[Mino]) -> Vec<MinoKind> {
    minos.iter().map(|mino| mino.kind()).collect()
}

/// 待ち行列の順番。
fn counts(minos: &[Mino]) -> Vec<u32> {
    minos
        .iter()
        .map(|mino| match mino.state() {
            MinoState::Next { count } => count,
            state => panic!("next 状態ではない: {state:?}"),
        })
        .collect()
}

fn is_one_of_each(kinds: &[MinoKind]) -> bool {
    kinds.len() == MinoKind::ALL.len() && kinds.iter().collect::<HashSet<_>>().len() == kinds.len()
}

fn waiting(kind: MinoKind, count: u32) -> Mino {
    Mino::new(
        kind,
        Index {
            i: SPAWN_ROW,
            j: (10 - kind.shape().len() as i32) / 2,
        },
        Direction::North,
        MinoState::Next { count },
    )
}

fn board() -> Board {
    Board::new(10, 20, 20)
}

#[test]
fn seven_bag_has_each_kind_once_in_next_state_with_counts_from_zero() {
    for _ in 0..20 {
        let bag = BevySpawnService::supply();
        assert!(is_one_of_each(&kinds(&bag)));
        assert_eq!(counts(&bag), (0..7).collect::<Vec<_>>());
    }
}

#[test]
fn seven_bag_shuffles_order() {
    // 20回とも同じ順番になる確率は、無視できるほど小さい。
    let first = kinds(&BevySpawnService::supply());
    assert!((1..20).any(|_| kinds(&BevySpawnService::supply()) != first));
}

#[test]
fn fill_next_adds_a_bag_when_fewer_than_the_display_count() {
    let queue = vec![waiting(MinoKind::I, 0), waiting(MinoKind::O, 1)];
    let filled = BevySpawnService::fill_next(queue.clone());
    assert_eq!(filled.len(), 9);
    assert_eq!(filled[..2], queue);
    assert!(is_one_of_each(&kinds(&filled[2..])));
    assert_eq!(counts(&filled), (0..9).collect::<Vec<_>>());
}

#[test]
fn fill_next_does_nothing_when_enough_are_waiting() {
    let full = BevySpawnService::fill_next(Vec::new());
    assert_eq!(full.len(), NEXT_LEN);
    assert_eq!(BevySpawnService::fill_next(full.clone()), full);
}

#[test]
fn fill_next_counts_only_next_state_minos() {
    let moving = mino(MinoKind::T, 19, 3);
    let filled = BevySpawnService::fill_next(vec![moving]);
    assert_eq!(filled.len(), 8);
    assert_eq!(filled[0], moving);
    assert_eq!(counts(&filled[1..]), (0..7).collect::<Vec<_>>());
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
        Mino::new(MinoKind::T, Index { i: 19, j: 3 }, Direction::North, MOVE),
        waiting(MinoKind::I, 1),
    ];
    assert_eq!(BevySpawnService::next(queue, &board()), expected);
}

#[test]
fn spawn_position_aligns_the_top_of_the_shape_with_the_bottom_hidden_row() {
    for kind in MinoKind::ALL {
        let spawned = &BevySpawnService::next(vec![waiting(kind, 0)], &board())[0];
        assert_eq!(spawned.index().i, 19, "{kind:?}");
        assert_eq!(spawned.index().j, (10 - kind.shape().len() as i32) / 2);
        assert_eq!(spawned.direction(), Direction::North);
        // 行列の上端の行が 19、その下が 20(見える最上段)。I は行列の 2 行目にだけセルがある。
        let top = spawned.cells().iter().map(|c| c.i).min().unwrap();
        assert_eq!(top, if kind == MinoKind::I { 20 } else { 19 }, "{kind:?}");
    }
}

#[test]
fn next_does_nothing_while_a_mino_is_moving() {
    let queue = vec![mino(MinoKind::S, 24, 4), waiting(MinoKind::T, 0)];
    assert_eq!(BevySpawnService::next(queue.clone(), &board()), queue);
}

#[test]
fn next_does_nothing_without_a_head() {
    assert_eq!(BevySpawnService::next(Vec::new(), &board()), Vec::new());
    let queue = vec![waiting(MinoKind::T, 1)];
    assert_eq!(BevySpawnService::next(queue.clone(), &board()), queue);
}

#[test]
fn spawned_mino_fits_empty_board() {
    let board = Board::new(10, 20, 20);
    for kind in MinoKind::ALL {
        let spawned = BevySpawnService::next(vec![waiting(kind, 0)], &board);
        assert!(
            !BevyCollisionService::check_collide(&spawned[0], &board),
            "{kind:?}"
        );
    }
}
