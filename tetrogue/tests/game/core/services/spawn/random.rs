use crate::fixtures::next_mino;
use std::time::Duration;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::spawn::SpawnService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::collision::Collision;
use tetrogue::game::core::services::spawn::NEXT_LEN;
use tetrogue::game::core::services::spawn::random::{RandomSpawn, SUPPLY_LEN};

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
fn supply_は_next_状態のミノを順番のカウントつきで返す() {
    let supplied = <RandomSpawn as SpawnService>::supply();
    assert_eq!(supplied.len(), SUPPLY_LEN);
    assert_eq!(
        counts(&supplied),
        (0..SUPPLY_LEN as u32).collect::<Vec<_>>()
    );
    assert!(
        supplied
            .iter()
            .all(|mino| MinoKind::ALL.contains(&mino.kind()))
    );
    assert!(
        supplied
            .iter()
            .all(|mino| mino.direction() == Direction::North)
    );
}

#[test]
fn supply_は種類が偏ってよい完全ランダム() {
    // 7種1巡ではない: 十分な回数を引けば、1回の供給の中で同じ種類が重なることがある。
    let any_duplicate = (0..200).any(|_| {
        let kinds: Vec<_> = <RandomSpawn as SpawnService>::supply()
            .iter()
            .map(|mino| mino.kind())
            .collect();
        kinds
            .iter()
            .any(|kind| kinds.iter().filter(|k| *k == kind).count() > 1)
    });
    assert!(any_duplicate);
}

#[test]
fn fill_next_は空の配列に_next_を補充する() {
    let filled = <RandomSpawn as SpawnService>::fill_next(vec![]);
    assert!(filled.len() >= NEXT_LEN);
    assert_eq!(
        counts(&filled),
        (0..filled.len() as u32).collect::<Vec<_>>()
    );
}

#[test]
fn fill_next_は足りないときカウントを続けて補充する() {
    let existing = vec![
        next_mino(MinoKind::T, Index { i: 0, j: 0 }, 0),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 1),
        next_mino(MinoKind::O, Index { i: 0, j: 0 }, 2),
    ];
    let filled = <RandomSpawn as SpawnService>::fill_next(existing.clone());
    assert_eq!(filled[..3], existing[..]);
    assert_eq!(
        counts(&filled),
        (0..filled.len() as u32).collect::<Vec<_>>()
    );
    assert!(filled.len() >= NEXT_LEN);
}

#[test]
fn fill_next_は足りていれば変えない() {
    let full = (0..NEXT_LEN as u32)
        .map(|count| next_mino(MinoKind::T, Index { i: 0, j: 0 }, count))
        .collect::<Vec<_>>();
    assert_eq!(<RandomSpawn as SpawnService>::fill_next(full.clone()), full);
}

#[test]
fn fill_next_は_move_状態のミノを数えない() {
    let moving = crate::fixtures::mino(MinoKind::T, 0, 0, Direction::North);
    let filled = <RandomSpawn as SpawnService>::fill_next(vec![moving]);
    assert_eq!(filled[0], moving);
    assert_eq!(counts(&filled).len(), filled.len() - 1);
    assert!(counts(&filled).len() >= NEXT_LEN);
}

#[test]
fn next_は先頭を古典ルールのロックダウンで正しい位置に出現させ_残りのカウントを減らす() {
    let board = Board::new(10, 4, 2);
    // `supply` が返すミノと同じく、位置は仮の原点。
    let minos = vec![
        next_mino(MinoKind::T, Index { i: 0, j: 0 }, 0),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 1),
    ];
    let result = <RandomSpawn as SpawnService>::next(minos, &board);
    assert_eq!(result[0].kind(), MinoKind::T);
    assert_eq!(result[0].index(), Index { i: 1, j: 3 });
    assert_eq!(result[0].direction(), Direction::North);
    assert_eq!(
        result[0].state(),
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: None,
            lowest: 1,
            count_max: 0,
        }
    );
    assert_eq!(result[1].state(), MinoState::Next { count: 0 });
    assert_eq!(result[1].kind(), MinoKind::I);
}

#[test]
fn next_は盤面の幅と隠し行から決まる出現位置を使う() {
    let spawn = |width: usize, hidden: usize| {
        let board = Board::new(width, 4, hidden);
        let result = <RandomSpawn as SpawnService>::next(
            vec![next_mino(MinoKind::T, Index { i: 0, j: 0 }, 0)],
            &board,
        );
        result[0].index()
    };
    assert_eq!(spawn(6, 2), Index { i: 1, j: 1 });
    assert_eq!(spawn(10, 2), Index { i: 1, j: 3 });
    assert_eq!(spawn(14, 2), Index { i: 1, j: 5 });
    assert_eq!(spawn(10, 5), Index { i: 4, j: 3 });
}

#[test]
fn next_で出したすべての種類が空の盤面に収まる() {
    [4, 6, 10, 15].iter().for_each(|&width| {
        let board = Board::new(width, 4, 2);
        MinoKind::ALL.iter().for_each(|&kind| {
            let result = <RandomSpawn as SpawnService>::next(
                vec![next_mino(kind, Index { i: 0, j: 0 }, 0)],
                &board,
            );
            assert!(!<Collision as CollisionService>::check_collide(
                &result[0], &board
            ));
        });
    });
}

#[test]
fn supply_で補充したミノを_next_で出せる() {
    let board = Board::new(10, 4, 2);
    let result =
        <RandomSpawn as SpawnService>::next(<RandomSpawn as SpawnService>::supply(), &board);
    assert_eq!(result[0].index(), result[0].kind().spawn_index(&board));
    assert!(matches!(result[0].state(), MinoState::Move { .. }));
}

#[test]
fn next_は_move_状態のミノがあれば何もしない() {
    let board = Board::new(10, 4, 2);
    let minos = vec![
        crate::fixtures::mino(MinoKind::T, 5, 5, Direction::North),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0),
    ];
    assert_eq!(
        <RandomSpawn as SpawnService>::next(minos.clone(), &board),
        minos
    );
}

#[test]
fn next_は先頭のミノがなければ何もしない() {
    let board = Board::new(10, 4, 2);
    let minos = vec![next_mino(MinoKind::I, Index { i: 0, j: 0 }, 1)];
    assert_eq!(
        <RandomSpawn as SpawnService>::next(minos.clone(), &board),
        minos
    );
    assert_eq!(<RandomSpawn as SpawnService>::next(vec![], &board), vec![]);
}
