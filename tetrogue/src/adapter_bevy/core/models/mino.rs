use crate::tetris_core::models::mino::MinoModel;
use bevy::prelude::Component;
use std::time::Duration;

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

    /// `id` の逆。
    pub fn from_id(id: i32) -> Option<MinoKind> {
        MinoKind::ALL.into_iter().find(|kind| kind.id() == id)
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
        /// `LOCK_DOWN_COUNT` から始まり、やり直しごとに 1 減る。0 で確定し、固定できる。
        count: u32,
        /// 接地中のカウントダウン。`LOCK_DOWN_TIME` から始まり、0 になったら `count` を 0 にする。
        timer: Duration,
        /// 直前の操作が回転だったとき、回転する前の向き。回転以外の操作で `None` に戻る。
        last_rotation: Option<Direction>,
    },
    /// ホールド中のミノ。
    Hold {
        /// 真の間は、ホールドできない。
        locked: bool,
    },
}

/// 出現位置の行。隠し行が 20 行の盤面で、形の行列の上端を隠し行の最下段に合わせる。
pub const SPAWN_ROW: i32 = 19;
/// 出現位置を決める盤面の幅。
pub const SPAWN_BOARD_WIDTH: i32 = 10;
/// ロックダウンのやり直しの回数(Extended Placement)。
pub const LOCK_DOWN_RESETS: u32 = 15;
/// 操作中のミノの `count` の初期値。やり直しを使い切った後の、もう1回(固定の機会)を含む。
pub const LOCK_DOWN_COUNT: u32 = LOCK_DOWN_RESETS + 1;
/// 接地してから、ロックダウンが確定するまでの時間。操作でやり直す。
pub const LOCK_DOWN_TIME: Duration = Duration::from_millis(500);

/// ミノ。`index` は形状の左上の座標。
/// フィールドは core の中だけから見える。外からは、読み取り用のメソッドと `MinoModel` で扱う。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mino {
    pub(in crate::adapter_bevy::core) kind: MinoKind,
    pub(in crate::adapter_bevy::core) index: Index,
    pub(in crate::adapter_bevy::core) direction: Direction,
    pub(in crate::adapter_bevy::core) state: MinoState,
}

impl Mino {
    /// ミノを作る。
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

    /// 北向きのミノを、出現位置に `state` で作る。出現位置は、形の行列を幅 `SPAWN_BOARD_WIDTH` の盤面の中央に置き、
    /// 上端を `SPAWN_ROW` に合わせる。`SpawnService` と `HoldService` が、状態を移すときに使う(2か所以上で使うので残す)。
    pub(in crate::adapter_bevy::core) fn spawned(kind: MinoKind, state: MinoState) -> Self {
        Self::new(
            kind,
            Index {
                i: SPAWN_ROW,
                j: (SPAWN_BOARD_WIDTH - kind.shape().len() as i32) / 2,
            },
            Direction::North,
            state,
        )
    }

    /// 位置を動かす。操作中のミノは、回転の記録を解除する(`left_shift` など4つが使う)。
    fn shifted(self, di: i32, dj: i32) -> Self {
        Self {
            index: Index {
                i: self.index.i + di,
                j: self.index.j + dj,
            },
            state: match self.state {
                MinoState::Move { count, timer, .. } => MinoState::Move {
                    count,
                    timer,
                    last_rotation: None,
                },
                state => state,
            },
            ..self
        }
    }

    /// 向きを変える。操作中のミノは、回転前の向きを記録する(`rotate_cw` / `rotate_ccw` が使う)。
    fn rotated(self, direction: Direction) -> Self {
        Self {
            direction,
            state: match self.state {
                MinoState::Move { count, timer, .. } => MinoState::Move {
                    count,
                    timer,
                    last_rotation: Some(self.direction),
                },
                state => state,
            },
            ..self
        }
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
        mino.shifted(0, -1)
    }

    fn right_shift(mino: Mino) -> Mino {
        mino.shifted(0, 1)
    }

    fn soft_drop(mino: Mino) -> Mino {
        mino.shifted(1, 0)
    }

    fn fall(mino: Mino) -> Mino {
        mino.shifted(1, 0)
    }

    fn rotate_cw(mino: Mino) -> Mino {
        mino.rotated(match mino.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        })
    }

    fn rotate_ccw(mino: Mino) -> Mino {
        mino.rotated(match mino.direction {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        })
    }

    fn lock_down(mino: Mino) -> Mino {
        match mino.state {
            MinoState::Move {
                timer,
                last_rotation,
                ..
            } => Mino {
                state: MinoState::Move {
                    count: 0,
                    timer,
                    last_rotation,
                },
                ..mino
            },
            _ => mino,
        }
    }

    fn reset_lock_down(mino: Mino) -> Mino {
        match mino.state {
            MinoState::Move {
                count,
                last_rotation,
                ..
            } => Mino {
                state: MinoState::Move {
                    count: count.saturating_sub(1),
                    timer: LOCK_DOWN_TIME,
                    last_rotation,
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
                last_rotation,
            } => {
                let timer = timer.saturating_sub(delta);
                Mino {
                    state: MinoState::Move {
                        count: if timer.is_zero() { 0 } else { count },
                        timer,
                        last_rotation,
                    },
                    ..mino
                }
            }
            _ => mino,
        }
    }
}
