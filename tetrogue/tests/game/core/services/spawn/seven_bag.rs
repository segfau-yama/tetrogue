use crate::fixtures::{empty_board, next_mino};
use tetris_core::services::spawn::SpawnService;
use tetrogue::game::core::models::mino::{Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::spawn::NEXT_LEN;
use tetrogue::game::core::services::spawn::seven_bag::SevenBagSpawn;

fn kinds(minos: &[Mino]) -> Vec<MinoKind> {
    minos.iter().map(|mino| mino.kind()).collect()
}

fn is_all(kinds: &[MinoKind]) -> bool {
    kinds.len() == MinoKind::ALL.len() && MinoKind::ALL.iter().all(|kind| kinds.contains(kind))
}

#[test]
fn supply_は7種を1つずつ_順番のカウントつきで返す() {
    for _ in 0..50 {
        let supplied = <SevenBagSpawn as SpawnService>::supply();
        assert!(is_all(&kinds(&supplied)));
        assert_eq!(
            supplied.iter().map(|mino| mino.state()).collect::<Vec<_>>(),
            (0..7)
                .map(|count| MinoState::Next { count })
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn supply_は順番が毎回同じではない() {
    let first = kinds(&<SevenBagSpawn as SpawnService>::supply());
    assert!(
        (0..50).any(|_| kinds(&<SevenBagSpawn as SpawnService>::supply()) != first),
        "50回とも同じ順番"
    );
}

#[test]
fn fill_next_は空の配列に袋を補充する() {
    let filled = <SevenBagSpawn as SpawnService>::fill_next(vec![]);
    assert_eq!(filled.len(), 7);
    assert!(is_all(&kinds(&filled)));
}

#[test]
fn fill_next_は足りるときは補充しない() {
    let full = (0..NEXT_LEN as u32)
        .map(|count| next_mino(MinoKind::T, Index { i: 0, j: 0 }, count))
        .collect::<Vec<_>>();
    assert_eq!(
        <SevenBagSpawn as SpawnService>::fill_next(full.clone()),
        full
    );
}

#[test]
fn 最初から7個ごとに全種がそろう() {
    let board = empty_board();
    // 出して、補充して、を繰り返して、出た順の種類を集める。
    let (_, spawned) = (0..35).fold(
        (vec![], vec![]),
        |(minos, spawned): (Vec<Mino>, Vec<MinoKind>), _| {
            let minos = <SevenBagSpawn as SpawnService>::fill_next(minos);
            let minos = <SevenBagSpawn as SpawnService>::next(minos, &board);
            let (moving, waiting): (Vec<_>, Vec<_>) = minos
                .into_iter()
                .partition(|mino| matches!(mino.state(), MinoState::Move { .. }));
            (waiting, spawned.into_iter().chain(kinds(&moving)).collect())
        },
    );
    assert_eq!(spawned.len(), 35);
    for bag in spawned.chunks(7) {
        assert!(is_all(bag), "{bag:?}");
    }
}
