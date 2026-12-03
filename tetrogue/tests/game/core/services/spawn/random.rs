use crate::fixtures::next_mino;
use tetris_core::services::spawn::SpawnService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::spawn::random::{NEXT_LEN, RandomSpawn, SUPPLY_LEN};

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
fn next_は先頭を古典ルールのロックダウンで出現させ_残りのカウントを減らす() {
    let board = Board::new(10, 4, 2);
    let minos = vec![
        next_mino(MinoKind::T, MinoKind::T.spawn_index(&board), 0),
        next_mino(MinoKind::I, MinoKind::I.spawn_index(&board), 1),
    ];
    let result = <RandomSpawn as SpawnService>::next(minos);
    assert_eq!(result[0].kind(), MinoKind::T);
    assert_eq!(result[0].index(), Index { i: 1, j: 3 });
    assert_eq!(result[0].direction(), Direction::North);
    assert_eq!(
        result[0].state(),
        MinoState::Move {
            count: 0,
            timer: std::time::Duration::ZERO,
            lock_time: std::time::Duration::ZERO,
            last_rotation: None,
        }
    );
    assert_eq!(result[1].state(), MinoState::Next { count: 0 });
    assert_eq!(result[1].kind(), MinoKind::I);
}

#[test]
fn next_は盤面の幅から決まる出現位置を使う() {
    let spawn = |width: usize| {
        let board = Board::new(width, 4, 2);
        let result = <RandomSpawn as SpawnService>::next(vec![next_mino(
            MinoKind::T,
            MinoKind::T.spawn_index(&board),
            0,
        )]);
        result[0].index()
    };
    assert_eq!(spawn(6), Index { i: 1, j: 1 });
    assert_eq!(spawn(10), Index { i: 1, j: 3 });
    assert_eq!(spawn(14), Index { i: 1, j: 5 });
}

#[test]
fn next_は_move_状態のミノがあれば何もしない() {
    let minos = vec![
        crate::fixtures::mino(MinoKind::T, 5, 5, Direction::North),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0),
    ];
    assert_eq!(<RandomSpawn as SpawnService>::next(minos.clone()), minos);
}

#[test]
fn next_は先頭のミノがなければ何もしない() {
    let minos = vec![next_mino(MinoKind::I, Index { i: 0, j: 0 }, 1)];
    assert_eq!(<RandomSpawn as SpawnService>::next(minos.clone()), minos);
    assert_eq!(<RandomSpawn as SpawnService>::next(vec![]), vec![]);
}
