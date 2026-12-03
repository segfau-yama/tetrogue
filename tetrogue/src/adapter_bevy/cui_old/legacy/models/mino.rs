use crate::adapter_bevy::cui_old::legacy::traits::MinoService;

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

/// ミノ。`index` は形状の左上の座標。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mino {
    pub kind: MinoKind,
    pub index: Index,
    pub direction: Direction,
}

impl Mino {
    /// ミノが占める盤面上のセル。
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

    /// 北向きのミノを作る。
    pub fn new(kind: MinoKind, index: Index) -> Self {
        Self {
            kind,
            index,
            direction: Direction::North,
        }
    }
}

impl MinoService for Mino {
    fn shift_left(self) -> Self {
        Self {
            index: Index {
                j: self.index.j - 1,
                ..self.index
            },
            ..self
        }
    }

    fn shift_right(self) -> Self {
        Self {
            index: Index {
                j: self.index.j + 1,
                ..self.index
            },
            ..self
        }
    }

    fn rotate_cw(self) -> Self {
        let direction = match self.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
        Self { direction, ..self }
    }

    fn rotate_ccw(self) -> Self {
        let direction = match self.direction {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        };
        Self { direction, ..self }
    }

    fn rotate_half(self) -> Self {
        self.rotate_cw().rotate_cw()
    }

    fn soft_drop(self) -> Self {
        Self {
            index: Index {
                i: self.index.i + 1,
                ..self.index
            },
            ..self
        }
    }
}
