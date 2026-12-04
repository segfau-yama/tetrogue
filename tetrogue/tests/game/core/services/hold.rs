use crate::fixtures::{empty_board, mino, next_mino};
use std::time::Duration;
use tetris_core::services::hold::HoldService;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::hold::HoldSwap;

fn held(kind: MinoKind, locked: bool) -> Mino {
    Mino::new(
        kind,
        Index { i: 0, j: 0 },
        Direction::North,
        MinoState::Hold { locked },
    )
}

fn hold(minos: Vec<Mino>) -> Vec<Mino> {
    <HoldSwap as HoldService>::hold(minos, &empty_board())
}

fn states(minos: &[Mino]) -> Vec<(MinoKind, MinoState)> {
    minos
        .iter()
        .map(|mino| (mino.kind(), mino.state()))
        .collect()
}

#[test]
fn 初回は操作中のミノが_lock_つきで_hold_になる() {
    let moving = mino(MinoKind::T, 25, 2, Direction::East);
    let next = next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0);
    let result = hold(vec![moving, next]);
    assert_eq!(
        states(&result),
        vec![
            (MinoKind::T, MinoState::Hold { locked: true }),
            (MinoKind::I, MinoState::Next { count: 0 }),
        ]
    );
    // ホールドした向きは北に戻る。
    assert_eq!(result[0].direction(), Direction::North);
}

#[test]
fn lock_中は何もしない() {
    let minos = vec![
        mino(MinoKind::T, 25, 2, Direction::East),
        held(MinoKind::S, true),
    ];
    assert_eq!(hold(minos.clone()), minos);
}

#[test]
fn hold_があれば入れ替えて_出たミノは出現位置の北向き() {
    let board = empty_board();
    let minos = vec![
        mino(MinoKind::T, 25, 2, Direction::East),
        held(MinoKind::S, false),
    ];
    let result = <HoldSwap as HoldService>::hold(minos, &board);
    assert_eq!(
        result[0].state(),
        MinoState::Hold { locked: true },
        "操作中だった T が hold になる"
    );
    assert_eq!(result[0].kind(), MinoKind::T);
    assert_eq!(result[1].kind(), MinoKind::S);
    assert_eq!(result[1].index(), MinoKind::S.spawn_index(&board));
    assert_eq!(result[1].direction(), Direction::North);
    assert_eq!(
        result[1].state(),
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: None,
            lowest: MinoKind::S.spawn_index(&board).i,
            count_max: 0,
        }
    );
}

#[test]
fn 操作中のミノがなければ何もしない() {
    let minos = vec![
        held(MinoKind::S, false),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0),
    ];
    assert_eq!(hold(minos.clone()), minos);
    assert_eq!(hold(vec![]), vec![]);
}

#[test]
fn unlock_hold_は_lock_を解除する() {
    let minos = vec![
        held(MinoKind::S, true),
        mino(MinoKind::T, 25, 2, Direction::North),
    ];
    let result = <HoldSwap as HoldService>::unlock_hold(minos);
    assert_eq!(result[0].state(), MinoState::Hold { locked: false });
    assert_eq!(result[1], mino(MinoKind::T, 25, 2, Direction::North));
}

#[test]
fn unlock_hold_は_hold_がなければ何もしない() {
    let minos = vec![mino(MinoKind::T, 25, 2, Direction::North)];
    assert_eq!(<HoldSwap as HoldService>::unlock_hold(minos.clone()), minos);
}

#[test]
fn 入れ替えたあとはもう一度ホールドできない() {
    let minos = vec![
        mino(MinoKind::T, 25, 2, Direction::East),
        held(MinoKind::S, false),
    ];
    let once = hold(minos);
    assert_eq!(hold(once.clone()), once);
}

#[test]
fn ホールドしたミノは出現位置の北向きに戻る() {
    let board = empty_board();
    let result = hold(vec![mino(MinoKind::T, 25, 2, Direction::East)]);
    assert_eq!(
        result[0],
        Mino::new(
            MinoKind::T,
            MinoKind::T.spawn_index(&board),
            Direction::North,
            MinoState::Hold { locked: true }
        )
    );
}

#[test]
fn 解除すればもう一度ホールドできる() {
    // 入れ替えたあと、次のミノが出ても、解除するまでは続けてホールドできない。
    let first = hold(vec![mino(MinoKind::T, 25, 2, Direction::East)]);
    let with_next = [first, vec![mino(MinoKind::I, 25, 3, Direction::North)]].concat();
    assert_eq!(hold(with_next.clone()), with_next);
    let again = hold(<HoldSwap as HoldService>::unlock_hold(with_next));
    let spawn = |kind: MinoKind| kind.spawn_index(&empty_board());
    assert_eq!(
        again[0],
        mino(
            MinoKind::T,
            spawn(MinoKind::T).i,
            spawn(MinoKind::T).j,
            Direction::North
        )
    );
    assert_eq!(
        again[1],
        Mino::new(
            MinoKind::I,
            spawn(MinoKind::I),
            Direction::North,
            MinoState::Hold { locked: true }
        )
    );
}

#[test]
fn unlock_hold_は_hold_以外のミノを変えない() {
    let queue = vec![
        held(MinoKind::S, true),
        mino(MinoKind::T, 25, 2, Direction::North),
        next_mino(MinoKind::I, Index { i: 0, j: 0 }, 0),
    ];
    let result = <HoldSwap as HoldService>::unlock_hold(queue.clone());
    assert_eq!(result[0], held(MinoKind::S, false));
    assert_eq!(result[1..], queue[1..]);
}
