//! 複数のテストで使うヘルパー。
use num_complex::Complex;
use std::time::Duration;
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
};

pub const E: Complex<i32> = Complex::ZERO;

/// 盤面のセル(実数)。`id` は `MinoKind::id` か `GARBAGE`。
pub const fn block(id: i32) -> Complex<i32> {
    Complex::new(id, 0)
}

/// 生まれたばかりの、操作中の状態。
pub const MOVE: MinoState = MinoState::Move {
    count: LOCK_DOWN_COUNT,
    timer: LOCK_DOWN_TIME,
    last_rotation: None,
};

/// 回転の記録だけが違う、操作中の状態。
pub const fn rotated_from(direction: Direction) -> MinoState {
    MinoState::Move {
        count: LOCK_DOWN_COUNT,
        timer: LOCK_DOWN_TIME,
        last_rotation: Some(direction),
    }
}

/// ロックダウンが確定した(回数が 0 の)、操作中の状態。
pub const CONFIRMED: MinoState = MinoState::Move {
    count: 0,
    timer: LOCK_DOWN_TIME,
    last_rotation: None,
};

/// 操作中の状態の、(回数, タイマー, 回転の記録)。
pub fn lock_down_of(mino: &Mino) -> (u32, Duration, Option<Direction>) {
    match mino.state() {
        MinoState::Move {
            count,
            timer,
            last_rotation,
        } => (count, timer, last_rotation),
        state => panic!("操作中のミノではない: {state:?}"),
    }
}

/// 北向きの、操作中のミノ。
pub fn mino(kind: MinoKind, i: i32, j: i32) -> Mino {
    facing(kind, i, j, Direction::North)
}

pub fn facing(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino::new(kind, Index { i, j }, direction, MOVE)
}

/// 行(上から順)の並びで盤面を作る。隠し行はない。
pub fn board<const W: usize, const H: usize>(rows: [[Complex<i32>; W]; H]) -> Board {
    Board::from_rows(rows.map(Vec::from).to_vec(), 0)
}

/// `open` のマス以外をすべて固定済みにした盤面。隠し行はない。
pub fn filled_except(width: usize, height: usize, open: &[Index]) -> Board {
    let rows = (0..height as i32)
        .map(|i| {
            (0..width as i32)
                .map(|j| {
                    if open.contains(&Index { i, j }) {
                        E
                    } else {
                        block(6)
                    }
                })
                .collect()
        })
        .collect();
    Board::from_rows(rows, 0)
}
