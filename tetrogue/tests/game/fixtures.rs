use num_complex::Complex;
use std::collections::BTreeSet;
use std::time::Duration;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};

/// 古典ルールの操作中のミノ(ロックダウンの回数・猶予とも 0)。
pub fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    mino_with_lock(kind, i, j, direction, 0, 0, 0)
}

/// ロックダウンの回数・猶予時間(ミリ秒)を指定した、操作中のミノ。
pub fn mino_with_lock(
    kind: MinoKind,
    i: i32,
    j: i32,
    direction: Direction,
    count: u32,
    timer_ms: u64,
    lock_ms: u64,
) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        MinoState::Move {
            count,
            timer: Duration::from_millis(timer_ms),
            lock_time: Duration::from_millis(lock_ms),
            last_rotation: None,
        },
    )
}

/// 直前の操作が回転だった、操作中のミノ。
pub fn rotated_mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino::new(
        kind,
        Index { i, j },
        direction,
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: Some(Direction::North),
        },
    )
}

pub fn next_mino(kind: MinoKind, index: Index, count: u32) -> Mino {
    Mino::new(kind, index, Direction::North, MinoState::Next { count })
}

/// 文字列の行から盤面を作る。`#` が固定済みのブロック、`.` が空き。
pub fn board(rows: &[&str], hidden_rows: usize) -> Board {
    Board::from_rows(
        rows.iter()
            .map(|line| {
                line.chars()
                    .map(|c| Complex::new(if c == '#' { 1 } else { 0 }, 0))
                    .collect()
            })
            .collect(),
        hidden_rows,
    )
}

/// ミノの座標を、`(i, j)` の昇順に並べて返す。
pub fn cells(mino: &Mino) -> Vec<(i32, i32)> {
    mino.cells()
        .into_iter()
        .map(|c| (c.i, c.j))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
