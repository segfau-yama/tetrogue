use crate::fixtures::{empty_board, mino, next_mino};
use tetris_core::services::spawn::SpawnService;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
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

fn counts(minos: &[Mino]) -> Vec<u32> {
    minos
        .iter()
        .filter_map(|mino| match mino.state() {
            MinoState::Next { count } => Some(count),
            _ => None,
        })
        .collect()
}

#[test]
fn fill_next_は足りないとき袋を後ろに足してカウントを続ける() {
    let queue = vec![
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0),
        next_mino(MinoKind::O, Index { i: 0, j: 0 }, 1),
    ];
    let filled = <SevenBagSpawn as SpawnService>::fill_next(queue.clone());
    assert_eq!(filled.len(), 9);
    assert_eq!(filled[..2], queue);
    assert!(is_all(&kinds(&filled[2..])));
    assert_eq!(counts(&filled), (0..9).collect::<Vec<_>>());
}

#[test]
fn fill_next_は_next_状態のミノだけを数える() {
    let moving = mino(MinoKind::T, 25, 3, Direction::North);
    let filled = <SevenBagSpawn as SpawnService>::fill_next(vec![moving]);
    assert_eq!(filled.len(), 8);
    assert_eq!(filled[0], moving);
    assert!(is_all(&kinds(&filled[1..])));
    assert_eq!(counts(&filled[1..]), (0..7).collect::<Vec<_>>());
}

#[test]
fn next_は先頭を出現位置に出して待ち行列を進める() {
    let board = empty_board();
    let waiting = |kind, count| next_mino(kind, kind.spawn_index(&board), count);
    let queue = vec![
        waiting(MinoKind::O, 1),
        waiting(MinoKind::T, 0),
        waiting(MinoKind::I, 2),
    ];
    let result = <SevenBagSpawn as SpawnService>::next(queue, &board);
    assert_eq!(result[0], waiting(MinoKind::O, 0));
    assert_eq!(result[1].kind(), MinoKind::T);
    assert_eq!(result[1].index(), Index { i: 19, j: 3 });
    assert!(matches!(result[1].state(), MinoState::Move { .. }));
    assert_eq!(result[2], waiting(MinoKind::I, 1));
}

#[test]
fn next_は操作中のミノがあるあいだと先頭がないときは何もしない() {
    let board = empty_board();
    let queue = vec![
        mino(MinoKind::S, 24, 4, Direction::North),
        next_mino(MinoKind::T, Index { i: 0, j: 0 }, 0),
    ];
    assert_eq!(
        <SevenBagSpawn as SpawnService>::next(queue.clone(), &board),
        queue
    );
    assert_eq!(
        <SevenBagSpawn as SpawnService>::next(vec![], &board),
        vec![]
    );
    let no_head = vec![next_mino(MinoKind::T, Index { i: 0, j: 0 }, 1)];
    assert_eq!(
        <SevenBagSpawn as SpawnService>::next(no_head.clone(), &board),
        no_head
    );
}

#[test]
fn 出現したミノは空の盤面に収まり_形の上端が隠し行の最下段に合う() {
    use tetris_core::services::collision::CollisionService;
    use tetrogue::game::core::services::collision::Collision;
    let board = empty_board();
    for kind in MinoKind::ALL {
        let spawned = &<SevenBagSpawn as SpawnService>::next(
            vec![next_mino(kind, Index { i: 0, j: 0 }, 0)],
            &board,
        )[0];
        assert_eq!(spawned.index().i, 19, "{kind:?}");
        assert_eq!(spawned.direction(), Direction::North);
        assert!(!<Collision as CollisionService>::check_collide(
            spawned, &board
        ));
        // I は行列の 2 行目にだけセルがある。
        let top = spawned.cells().iter().map(|c| c.i).min().unwrap();
        assert_eq!(top, if kind == MinoKind::I { 20 } else { 19 }, "{kind:?}");
    }
}
