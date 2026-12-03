use super::complex::Complex;
use crate::tetris_core::models::mino::MinoModel;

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

    /// 盤面・ミノのセルに使う、種類ごとの 1 以上の番号。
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

/// ミノの状態。配列の中でのミノの役割を表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinoState {
    /// 次に出てくるミノ。`count` は待ち行列の順番(0 が次)。
    Next,
    /// 操作中のミノ。`count` はロックダウン確定までの残り機会(やり直しの残り回数 + 1)。
    Move,
    /// ホールド中のミノ。`locked` が真の間は、ホールドできない。
    Hold,
}

/// 出現位置の行。隠し行が 2 行の盤面で、行列の上端を隠し行の最下段に合わせる。
pub const SPAWN_ROW: i32 = 1;
/// 出現位置を決める盤面の幅。
pub const SPAWN_BOARD_WIDTH: i32 = 10;
/// ロックダウンのやり直しの回数(Extended Placement)。
pub const LOCK_DOWN_RESETS: u32 = 15;
/// 操作中のミノの `count` の初期値。やり直しを使い切った後の、もう1回(固定の機会)を含む。
pub const LOCK_DOWN_COUNT: u32 = LOCK_DOWN_RESETS + 1;

/// ミノ。`index` は形状の左上の座標。セルは、実部のない虚数で表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mino {
    pub kind: MinoKind,
    pub index: Index,
    pub direction: Direction,
    pub state: MinoState,
    /// `Next` では待ち行列の順番、`Move` ではロックダウン確定までの残り機会(`LOCK_DOWN_COUNT` から始まり、やり直しごとに 1 減る。0 でロックダウン確定。やり直せる回数は、`count - 1`)。
    pub count: u32,
    /// `Hold` で、ホールドを禁止している(ロックされている)とき真。
    pub locked: bool,
    /// 直前の操作が回転だったとき、回転する前の向き。回転以外の操作で `None` に戻る。
    pub last_rotation: Option<Direction>,
}

impl Mino {
    /// 北向きの、操作中のミノを作る。
    pub fn new(kind: MinoKind, index: Index) -> Self {
        Self {
            kind,
            index,
            direction: Direction::North,
            state: MinoState::Move,
            count: LOCK_DOWN_COUNT,
            locked: false,
            last_rotation: None,
        }
    }

    /// 出現位置(北向き)のミノを、`state` と `count` を指定して作る。
    pub fn spawned(kind: MinoKind, state: MinoState, count: u32) -> Self {
        Self {
            state,
            count,
            ..Self::new(kind, Self::spawn_index(kind))
        }
    }

    /// 出現位置。形の行列を盤面(幅 `SPAWN_BOARD_WIDTH`)の中央に置き、上端を `SPAWN_ROW` に合わせる。
    pub fn spawn_index(kind: MinoKind) -> Index {
        Index {
            i: SPAWN_ROW,
            j: (SPAWN_BOARD_WIDTH - kind.shape().len() as i32) / 2,
        }
    }

    /// 直前の操作が回転だったか。
    pub fn is_rotated(&self) -> bool {
        self.last_rotation.is_some()
    }

    /// ミノのセル(実部のない虚数)。
    pub fn cell(&self) -> Complex {
        Complex::imaginary(self.kind.id())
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

    /// ミノが占める最も低い行(`Index::i` の最大値)。
    pub fn lowest_row(&self) -> i32 {
        self.cells()
            .iter()
            .map(|cell| cell.i)
            .max()
            .unwrap_or(self.index.i)
    }

    /// 180度回転する(`MinoModel` にはない、具象だけの操作)。回転だったことを記録する。
    pub fn rotate_half(self) -> Self {
        Self {
            last_rotation: Some(self.direction),
            ..<Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(self))
        }
    }

    fn shifted(self, di: i32, dj: i32) -> Self {
        Self {
            index: Index {
                i: self.index.i + di,
                j: self.index.j + dj,
            },
            last_rotation: None,
            ..self
        }
    }

    fn rotated(self, direction: Direction) -> Self {
        Self {
            last_rotation: Some(self.direction),
            direction,
            ..self
        }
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
        let direction = match mino.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
        mino.rotated(direction)
    }

    fn rotate_ccw(mino: Mino) -> Mino {
        let direction = match mino.direction {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        };
        mino.rotated(direction)
    }

    fn lock_down(mino: Mino) -> Mino {
        Mino { count: 0, ..mino }
    }

    fn reset_lock_down(mino: Mino) -> Mino {
        Mino {
            count: mino.count.saturating_sub(1),
            ..mino
        }
    }
}
