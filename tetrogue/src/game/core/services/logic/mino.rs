use crate::game::core::models::mino::{Direction, Index, LockDownState, Mino};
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
        let ld = mino.lock_down();
        Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            LockDownState::new(
                0,
                ld.timer(),
                ld.lock_time(),
                ld.last_rotation(),
                ld.lowest(),
                ld.count_max(),
            ),
        )
    }

    /// 猶予時間は、ミノが持つ `lock_time` に戻す。
    fn reset_lock_down(mino: Mino) -> Mino {
        let ld = mino.lock_down();
        Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            LockDownState::new(
                ld.count().saturating_sub(1),
                ld.lock_time(),
                ld.lock_time(),
                ld.last_rotation(),
                ld.lowest(),
                ld.count_max(),
            ),
        )
    }

    fn tick_lock_down(mino: Mino, delta: Duration) -> Mino {
        let ld = mino.lock_down();
        let timer = ld.timer().saturating_sub(delta);
        Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            LockDownState::new(
                if timer.is_zero() { 0 } else { ld.count() },
                timer,
                ld.lock_time(),
                ld.last_rotation(),
                ld.lowest(),
                ld.count_max(),
            ),
        )
    }
}

impl MinoService {
    /// 位置を動かす。回転の記録を解除する。
    /// 下へ動いて、これまでの最下行(`lowest`)より下の行に着いたら、最下行を更新し、ロックダウンの回数(`count_max`)と猶予(`lock_time`)を戻す(ガイドラインの、最下行を更新したらやり直しが戻る規則)。
    /// 下へ動く操作は、`fall` と `soft_drop` で、どちらもここを通る。ロックダウンなし(回数 0・猶予 0)なら、戻す値が同じなので、何も変わらない。
    fn shifted(mino: Mino, di: i32, dj: i32) -> Mino {
        let index = Index {
            i: mino.index().i + di,
            j: mino.index().j + dj,
        };
        let ld = mino.lock_down();
        let lock_down = if di > 0 && index.i > ld.lowest() {
            LockDownState::new(
                ld.count_max(),
                ld.lock_time(),
                ld.lock_time(),
                None,
                index.i,
                ld.count_max(),
            )
        } else {
            LockDownState::new(
                ld.count(),
                ld.timer(),
                ld.lock_time(),
                None,
                ld.lowest(),
                ld.count_max(),
            )
        };
        Mino::new(mino.kind(), index, mino.direction(), lock_down)
    }

    /// 向きを変える。回転前の向きを記録する。
    fn rotated(mino: Mino, direction: Direction) -> Mino {
        let ld = mino.lock_down();
        let lock_down = LockDownState::new(
            ld.count(),
            ld.timer(),
            ld.lock_time(),
            Some(mino.direction()),
            ld.lowest(),
            ld.count_max(),
        );
        Mino::new(mino.kind(), mino.index(), direction, lock_down)
    }
}
