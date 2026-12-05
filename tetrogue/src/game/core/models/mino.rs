use bevy::prelude::Component;
use std::time::Duration;

use super::board::Board;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

    /// `(0, 0)` を基準にした、指定の向きでの4マスの相対座標。
    pub fn offsets(self, direction: Direction) -> Vec<Index> {
        let shape = self.shape();
        // O は回転しても形が変わらない。
        let turns = match (self, direction) {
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
                    i: row as i32,
                    j: col as i32,
                }
            })
            .collect()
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
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

/// 盤面上の座標。`i` が行、`j` が列(下・右が正)。
/// 盤面の外に出ることもあるため符号付きにする。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Index {
    pub i: i32,
    pub j: i32,
}

/// 操作中のミノのロックダウン状態。
/// ロックダウンの進行やリセット計算は `MinoService` が行い、ここではデータだけを保持する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockDownState {
    count: u32,
    timer: Duration,
    lock_time: Duration,
    last_rotation: Option<Direction>,
    lowest: i32,
    count_max: u32,
}

impl LockDownState {
    pub fn new(
        count: u32,
        timer: Duration,
        lock_time: Duration,
        last_rotation: Option<Direction>,
        lowest: i32,
        count_max: u32,
    ) -> Self {
        Self {
            count,
            timer,
            lock_time,
            last_rotation,
            lowest,
            count_max,
        }
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn timer(&self) -> Duration {
        self.timer
    }

    pub fn lock_time(&self) -> Duration {
        self.lock_time
    }

    pub fn last_rotation(&self) -> Option<Direction> {
        self.last_rotation
    }

    pub fn lowest(&self) -> i32 {
        self.lowest
    }

    pub fn count_max(&self) -> u32 {
        self.count_max
    }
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
        /// 0 なら接地した瞬間に固定する(`Mino::new` の既定値。ゲームでは出現時に `LockDownRule::apply` で上書きする)。
        count: u32,
        /// 接地中のカウントダウン。0 になったら `count` を 0 にする。
        /// 注意: ロックダウンを有効にする(`count > 0` にする)ときは、`timer` を `lock_time` で始めること。
        /// `count > 0` でも `timer` が 0 だと、最初の `tick_lock_down` で固定される。
        timer: Duration,
        /// `reset_lock_down` で `timer` を戻す猶予時間の長さ。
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
/// フィールドは非公開。読み取りはアクセサ、変更は `MinoService` か、`Mino::new` で新しい値を作る。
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
        self.kind
            .offsets(self.direction)
            .into_iter()
            .map(|offset| Index {
                i: self.index.i + offset.i,
                j: self.index.j + offset.j,
            })
            .collect()
    }
}

impl From<(MinoKind, Index, Direction, LockDownState)> for Mino {
    fn from(
        (kind, index, direction, lock_down): (MinoKind, Index, Direction, LockDownState),
    ) -> Self {
        Self::new(
            kind,
            index,
            direction,
            MinoState::Move {
                count: lock_down.count,
                timer: lock_down.timer,
                lock_time: lock_down.lock_time,
                last_rotation: lock_down.last_rotation,
                lowest: lock_down.lowest,
                count_max: lock_down.count_max,
            },
        )
    }
}

impl From<Mino> for (MinoKind, Index, Direction, LockDownState) {
    /// 操作中の `Mino`(`MinoState::Move`)を4つの部品に分解する。
    /// 暫定: `MinoState::Move` 以外の状態で呼ぶとパニックする(`MinoState` の廃止で全単射になる)。
    fn from(mino: Mino) -> Self {
        match mino.state {
            MinoState::Move {
                count,
                timer,
                lock_time,
                last_rotation,
                lowest,
                count_max,
            } => (
                mino.kind,
                mino.index,
                mino.direction,
                LockDownState::new(count, timer, lock_time, last_rotation, lowest, count_max),
            ),
            other => panic!("操作中以外の Mino は分解できない: {other:?}"),
        }
    }
}
