use crate::game::core::models::mino::{Direction, Index, Mino, MinoState};
use std::time::Duration;
use tetris_core::logic::mino::MinoLogic;

/// ミノの動き(移動・回転・ロックダウン)。状態は持たない。
pub struct MinoService;

impl MinoLogic for MinoService {
    type Mino = Mino;

    fn left_shift(mino: Mino) -> Mino {
        Self::shifted(mino, 0, -1)
    }

    fn right_shift(mino: Mino) -> Mino {
        Self::shifted(mino, 0, 1)
    }

    /// 1マス下げる。これまでの最下行より下の行に着いたら、ロックダウンの回数と猶予を出現時の値に戻す(`shifted`)。
    fn soft_drop(mino: Mino) -> Mino {
        Self::shifted(mino, 1, 0)
    }

    /// 1マス下げる。これまでの最下行より下の行に着いたら、ロックダウンの回数と猶予を出現時の値に戻す(`shifted`)。
    fn fall(mino: Mino) -> Mino {
        Self::shifted(mino, 1, 0)
    }

    fn rotate_cw(mino: Mino) -> Mino {
        Self::rotated(
            mino,
            match mino.direction() {
                Direction::North => Direction::East,
                Direction::East => Direction::South,
                Direction::South => Direction::West,
                Direction::West => Direction::North,
            },
        )
    }

    fn rotate_ccw(mino: Mino) -> Mino {
        Self::rotated(
            mino,
            match mino.direction() {
                Direction::North => Direction::West,
                Direction::East => Direction::North,
                Direction::South => Direction::East,
                Direction::West => Direction::South,
            },
        )
    }

    fn lock_down(mino: Mino) -> Mino {
        match mino.state() {
            MinoState::Move {
                timer,
                lock_time,
                last_rotation,
                lowest,
                count_max,
                ..
            } => Mino::new(
                mino.kind(),
                mino.index(),
                mino.direction(),
                MinoState::Move {
                    count: 0,
                    timer,
                    lock_time,
                    last_rotation,
                    lowest,
                    count_max,
                },
            ),
            _ => mino,
        }
    }

    /// 猶予時間は、ミノが持つ `lock_time` に戻す。
    fn reset_lock_down(mino: Mino) -> Mino {
        match mino.state() {
            MinoState::Move {
                count,
                lock_time,
                last_rotation,
                lowest,
                count_max,
                ..
            } => Mino::new(
                mino.kind(),
                mino.index(),
                mino.direction(),
                MinoState::Move {
                    count: count.saturating_sub(1),
                    timer: lock_time,
                    lock_time,
                    last_rotation,
                    lowest,
                    count_max,
                },
            ),
            _ => mino,
        }
    }

    fn tick_lock_down(mino: Mino, delta: Duration) -> Mino {
        match mino.state() {
            MinoState::Move {
                count,
                timer,
                lock_time,
                last_rotation,
                lowest,
                count_max,
            } => {
                let timer = timer.saturating_sub(delta);
                Mino::new(
                    mino.kind(),
                    mino.index(),
                    mino.direction(),
                    MinoState::Move {
                        count: if timer.is_zero() { 0 } else { count },
                        timer,
                        lock_time,
                        last_rotation,
                        lowest,
                        count_max,
                    },
                )
            }
            _ => mino,
        }
    }
}

impl MinoService {
    /// 位置を動かす。操作中のミノは、回転の記録を解除する。
    /// 下へ動いて、これまでの最下行(`lowest`)より下の行に着いたら、最下行を更新し、ロックダウンの回数(`count_max`)と猶予(`lock_time`)を戻す(ガイドラインの、最下行を更新したらやり直しが戻る規則)。
    /// 下へ動く操作は、`fall` と `soft_drop` で、どちらもここを通る。ロックダウンなし(回数 0・猶予 0)なら、戻す値が同じなので、何も変わらない。
    fn shifted(mino: Mino, di: i32, dj: i32) -> Mino {
        let index = Index {
            i: mino.index().i + di,
            j: mino.index().j + dj,
        };
        let state = match mino.state() {
            MinoState::Move {
                lock_time,
                lowest,
                count_max,
                ..
            } if di > 0 && index.i > lowest => MinoState::Move {
                count: count_max,
                timer: lock_time,
                lock_time,
                last_rotation: None,
                lowest: index.i,
                count_max,
            },
            MinoState::Move {
                count,
                timer,
                lock_time,
                lowest,
                count_max,
                ..
            } => MinoState::Move {
                count,
                timer,
                lock_time,
                last_rotation: None,
                lowest,
                count_max,
            },
            state => state,
        };
        Mino::new(mino.kind(), index, mino.direction(), state)
    }

    /// 向きを変える。操作中のミノは、回転前の向きを記録する。
    fn rotated(mino: Mino, direction: Direction) -> Mino {
        let state = match mino.state() {
            MinoState::Move {
                count,
                timer,
                lock_time,
                lowest,
                count_max,
                ..
            } => MinoState::Move {
                count,
                timer,
                lock_time,
                last_rotation: Some(mino.direction()),
                lowest,
                count_max,
            },
            state => state,
        };
        Mino::new(mino.kind(), mino.index(), direction, state)
    }
}
