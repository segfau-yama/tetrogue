use bevy::prelude::Component;
use std::time::Duration;
use tetris_core::models::mino::MinoModel;

use super::board::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MinoKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl MinoKind {
    pub const ALL: [MinoKind; 7] = [
        MinoKind::I,
        MinoKind::O,
        MinoKind::T,
        MinoKind::S,
        MinoKind::Z,
        MinoKind::J,
        MinoKind::L,
    ];

    /// 盤面・ミノのセルに使う、種類ごとの 1 以上の番号(せり上がりのブロックは `GARBAGE`)。
    pub const fn id(self) -> i32 {
        match self {
            MinoKind::I => 1,
            MinoKind::O => 2,
            MinoKind::T => 3,
            MinoKind::S => 4,
            MinoKind::Z => 5,
            MinoKind::J => 6,
            MinoKind::L => 7,
        }
    }

    /// 出現位置。形の行列を盤面の幅の中央に置き、上端を隠し行の最下段に合わせる。向きは北。
    /// 幅と隠し行の数は盤面のデータから決まる。
    pub fn spawn_index(self, board: &Board) -> Index {
        Index {
            i: board.hidden_rows() as i32 - 1,
            j: (board.width() as i32 - self.shape().len() as i32) / 2,
        }
    }

    /// 北向きの形。1 がブロックのあるマスを表す。
    #[rustfmt::skip]
    pub fn shape(self) -> &'static [&'static [u8]] {
        match self {
            MinoKind::I => &[
                &[0, 0, 0, 0],
                &[1, 1, 1, 1],
                &[0, 0, 0, 0],
                &[0, 0, 0, 0],
            ],
            MinoKind::O => &[
                &[0, 1, 1],
                &[0, 1, 1],
                &[0, 0, 0],
            ],
            MinoKind::T => &[
                &[0, 1, 0],
                &[1, 1, 1],
                &[0, 0, 0],
            ],
            MinoKind::S => &[
                &[0, 1, 1],
                &[1, 1, 0],
                &[0, 0, 0],
            ],
            MinoKind::Z => &[
                &[1, 1, 0],
                &[0, 1, 1],
                &[0, 0, 0],
            ],
            MinoKind::J => &[
                &[1, 0, 0],
                &[1, 1, 1],
                &[0, 0, 0],
            ],
            MinoKind::L => &[
                &[0, 0, 1],
                &[1, 1, 1],
                &[0, 0, 0],
            ],
        }
    }
}

/// ミノの向き。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

/// 盤面上の座標。`i` が行、`j` が列(下・右が正)。
/// 盤面の外に出ることもあるため符号付きにする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Index {
    pub i: i32,
    pub j: i32,
}

/// ミノの状態。配列の中でのミノの役割と、その役割ごとのデータを表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinoState {
    /// 次に出てくるミノ。
    Next {
        /// 待ち行列の順番(0 が次)。
        count: u32,
    },
    /// 操作中のミノ。
    Move {
        /// ロックダウン確定までの残り機会(やり直しの残り回数 + 1)。
        /// 出現時の値は `Mino::new` で決める。やり直しごとに 1 減り、0 で確定して固定できる。
        /// 古典ルールでは 0(接地した瞬間に固定)。
        count: u32,
        /// 接地中のカウントダウン。0 になったら `count` を 0 にする。古典ルールでは 0。
        /// 注意: ロックダウンを有効にする(`count > 0` にする)ときは、`timer` を `lock_time` で始めること。
        /// `count > 0` でも `timer` が 0 だと、最初の `tick_lock_down` で固定される。
        timer: Duration,
        /// `reset_lock_down` で `timer` を戻す猶予時間の長さ。古典ルールでは 0。
        lock_time: Duration,
        /// 直前の操作が回転だったとき、回転する前の向き。回転以外の操作で `None` に戻る。
        last_rotation: Option<Direction>,
        /// これまでに到達した最下行(`Mino::index` の `i`。下が正なので、大きいほど下)。
        /// ミノが下へ動いて、これより下の行に着いたとき(`fall`・`soft_drop`)、`count` を `count_max` に、`timer` を `lock_time` に戻して、最下行を更新する。
        /// 回転(SRS の下向きの壁蹴りを含む)と、左右・上への動きでは、更新しない(ガイドラインとの差。AGENT.md 9章)。
        lowest: i32,
        /// `count` の出現時の値(最下行の更新で戻す先)。出現時の値と同じで、古典ルールでは 0。
        count_max: u32,
    },
    /// ホールド中のミノ。1つだけ持てる。
    Hold {
        /// 真ならホールドできない(ホールドしたあと、次のミノを固定するまで)。
        locked: bool,
    },
}

/// ミノ。`index` は形状の左上の座標。
/// フィールドは非公開。読み取りはアクセサ、変更は `MinoModel` か、`Mino::new` で新しい値を作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mino {
    kind: MinoKind,
    index: Index,
    direction: Direction,
    state: MinoState,
}

impl Mino {
    /// ミノを作る。ロックダウンの回数と猶予は、`MinoState::Move` の値で受け取る。
    pub fn new(kind: MinoKind, index: Index, direction: Direction, state: MinoState) -> Self {
        Self {
            kind,
            index,
            direction,
            state,
        }
    }

    pub fn kind(&self) -> MinoKind {
        self.kind
    }

    pub fn index(&self) -> Index {
        self.index
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn state(&self) -> MinoState {
        self.state
    }

    /// ミノが占める盤面上の座標。
    pub fn cells(&self) -> Vec<Index> {
        let shape = self.kind.shape();
        // O は回転しても形が変わらない。
        let turns = match (self.kind, self.direction) {
            (MinoKind::O, _) | (_, Direction::North) => 0,
            (_, Direction::East) => 1,
            (_, Direction::South) => 2,
            (_, Direction::West) => 3,
        };
        shape
            .iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.iter()
                    .enumerate()
                    .map(move |(col, &cell)| (row, col, cell))
            })
            .filter(|&(_, _, cell)| cell == 1)
            .map(|(row, col, _)| {
                // 時計回りに90度回すと、(行, 列) は (列, 一辺 - 1 - 行) になる。
                let (row, col) =
                    (0..turns).fold((row, col), |(row, col), _| (col, shape.len() - 1 - row));
                Index {
                    i: self.index.i + row as i32,
                    j: self.index.j + col as i32,
                }
            })
            .collect()
    }
}

impl MinoModel for Mino {
    type Mino = Mino;

    fn left_shift(mino: Mino) -> Mino {
        shifted(mino, 0, -1)
    }

    fn right_shift(mino: Mino) -> Mino {
        shifted(mino, 0, 1)
    }

    /// 1マス下げる。これまでの最下行より下の行に着いたら、ロックダウンの回数と猶予を出現時の値に戻す(`shifted`)。
    fn soft_drop(mino: Mino) -> Mino {
        shifted(mino, 1, 0)
    }

    /// 1マス下げる。これまでの最下行より下の行に着いたら、ロックダウンの回数と猶予を出現時の値に戻す(`shifted`)。
    fn fall(mino: Mino) -> Mino {
        shifted(mino, 1, 0)
    }

    fn rotate_cw(mino: Mino) -> Mino {
        rotated(
            mino,
            match mino.direction {
                Direction::North => Direction::East,
                Direction::East => Direction::South,
                Direction::South => Direction::West,
                Direction::West => Direction::North,
            },
        )
    }

    fn rotate_ccw(mino: Mino) -> Mino {
        rotated(
            mino,
            match mino.direction {
                Direction::North => Direction::West,
                Direction::East => Direction::North,
                Direction::South => Direction::East,
                Direction::West => Direction::South,
            },
        )
    }

    fn lock_down(mino: Mino) -> Mino {
        match mino.state {
            MinoState::Move {
                timer,
                lock_time,
                last_rotation,
                lowest,
                count_max,
                ..
            } => Mino {
                state: MinoState::Move {
                    count: 0,
                    timer,
                    lock_time,
                    last_rotation,
                    lowest,
                    count_max,
                },
                ..mino
            },
            _ => mino,
        }
    }

    /// 猶予時間は、ミノが持つ `lock_time` に戻す。
    fn reset_lock_down(mino: Mino) -> Mino {
        match mino.state {
            MinoState::Move {
                count,
                lock_time,
                last_rotation,
                lowest,
                count_max,
                ..
            } => Mino {
                state: MinoState::Move {
                    count: count.saturating_sub(1),
                    timer: lock_time,
                    lock_time,
                    last_rotation,
                    lowest,
                    count_max,
                },
                ..mino
            },
            _ => mino,
        }
    }

    fn tick_lock_down(mino: Mino, delta: Duration) -> Mino {
        match mino.state {
            MinoState::Move {
                count,
                timer,
                lock_time,
                last_rotation,
                lowest,
                count_max,
            } => {
                let timer = timer.saturating_sub(delta);
                Mino {
                    state: MinoState::Move {
                        count: if timer.is_zero() { 0 } else { count },
                        timer,
                        lock_time,
                        last_rotation,
                        lowest,
                        count_max,
                    },
                    ..mino
                }
            }
            _ => mino,
        }
    }
}

/// 位置を動かす。操作中のミノは、回転の記録を解除する。
/// 下へ動いて、これまでの最下行(`lowest`)より下の行に着いたら、最下行を更新し、ロックダウンの回数(`count_max`)と猶予(`lock_time`)を戻す(ガイドラインの、最下行を更新したらやり直しが戻る規則)。
/// 下へ動く操作は、`fall` と `soft_drop` で、どちらもここを通る。ロックダウンなし(回数 0・猶予 0)なら、戻す値が同じなので、何も変わらない。
fn shifted(mino: Mino, di: i32, dj: i32) -> Mino {
    let index = Index {
        i: mino.index.i + di,
        j: mino.index.j + dj,
    };
    Mino {
        index,
        state: match mino.state {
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
        },
        ..mino
    }
}

/// 向きを変える。操作中のミノは、回転前の向きを記録する。
fn rotated(mino: Mino, direction: Direction) -> Mino {
    Mino {
        direction,
        state: match mino.state {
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
                last_rotation: Some(mino.direction),
                lowest,
                count_max,
            },
            state => state,
        },
        ..mino
    }
}
