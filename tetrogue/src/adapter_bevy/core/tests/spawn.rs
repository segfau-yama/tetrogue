use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::core::services::{BevyPlacementService, BevySpawnService};
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;
use std::collections::HashSet;

fn is_one_of_each(kinds: &[MinoKind]) -> bool {
    kinds.len() == MinoKind::ALL.len() && kinds.iter().collect::<HashSet<_>>().len() == kinds.len()
}

#[test]
fn fill_next_adds_each_kind_once() {
    assert!((0..20).all(|_| is_one_of_each(&BevySpawnService::fill_next(Next::default()).0)));
}

#[test]
fn fill_next_shuffles_order() {
    // 20回とも同じ順番になる確率は、無視できるほど小さい。
    let first = BevySpawnService::fill_next(Next::default());
    assert!((1..20).any(|_| BevySpawnService::fill_next(Next::default()) != first));
}

#[test]
fn fill_next_appends_to_existing_queue() {
    let queue = Next(vec![MinoKind::I, MinoKind::O]);
    let next = BevySpawnService::fill_next(BevySpawnService::fill_next(queue));
    assert_eq!(next.0.len(), 16);
    assert_eq!(next.0[..2], [MinoKind::I, MinoKind::O]);
    // 追加した7個ごとに、7種が1つずつ入る。
    assert!(next.0[2..].chunks(7).all(is_one_of_each));
}

#[test]
fn spawn_takes_head_and_places_mino_at_top_center() {
    let queue = Next(vec![MinoKind::T, MinoKind::I]);
    let expected = (
        Next(vec![MinoKind::I]),
        Mino::new(MinoKind::T, Index { i: 1, j: 3 }),
    );
    assert_eq!(
        BevySpawnService::spawn(&Board::new(10, 20, 2), queue),
        expected
    );
}

#[test]
fn spawned_mino_fits_empty_board() {
    let board = Board::new(10, 20, 2);
    for kind in MinoKind::ALL {
        let (_, mino) = BevySpawnService::spawn(&board, Next(vec![kind]));
        assert!(BevyPlacementService::is_valid(&board, &mino), "{kind:?}");
    }
}

#[test]
#[should_panic(expected = "Next が空")]
fn spawn_panics_when_next_is_empty() {
    BevySpawnService::spawn(&Board::new(10, 20, 2), Next::default());
}
