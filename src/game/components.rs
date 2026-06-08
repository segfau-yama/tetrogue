use crate::game::CellValue;
use bevy::prelude::*;
use ndarray::Array2;
use std::fmt;

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Player {
    pub(crate) id: u8,
}

#[derive(Component)]
pub(crate) struct Board;

#[derive(Component)]
pub(crate) struct Mino;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Kind {
    pub(crate) mino: MinoKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MinoKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl MinoKind {
    pub(crate) const ALL: [MinoKind; 7] = [
        MinoKind::I,
        MinoKind::O,
        MinoKind::T,
        MinoKind::S,
        MinoKind::Z,
        MinoKind::J,
        MinoKind::L,
    ];

    pub(crate) fn symbol(self) -> char {
        match self {
            MinoKind::I => 'I',
            MinoKind::O => 'O',
            MinoKind::T => 'T',
            MinoKind::S => 'S',
            MinoKind::Z => 'Z',
            MinoKind::J => 'J',
            MinoKind::L => 'L',
        }
    }

    pub(crate) fn id(self) -> i8 {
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

    pub(crate) fn from_id(id: i8) -> Option<Self> {
        match id {
            1 => Some(MinoKind::I),
            2 => Some(MinoKind::O),
            3 => Some(MinoKind::T),
            4 => Some(MinoKind::S),
            5 => Some(MinoKind::Z),
            6 => Some(MinoKind::J),
            7 => Some(MinoKind::L),
            _ => None,
        }
    }
}

impl fmt::Display for MinoKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbol().to_string())
    }
}

#[derive(Component)]
pub(crate) struct Bag {
    pub(crate) order: u8,
}

#[derive(Component)]
pub(crate) struct Next {
    pub(crate) order: u32,
}

#[derive(Component)]
pub(crate) struct Active;

#[derive(Component)]
pub(crate) struct Hold;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Position {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rotation {
    pub(crate) direction: Direction,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub(crate) fn rotate(self, direction: RotateDirection) -> Self {
        let index = match self {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
        };
        let next = match direction {
            RotateDirection::None => index,
            RotateDirection::Cw => index + 1,
            RotateDirection::Ccw => index + 3,
            RotateDirection::Half => index + 2,
        } % 4;

        match next {
            0 => Direction::North,
            1 => Direction::East,
            2 => Direction::South,
            _ => Direction::West,
        }
    }
}

#[derive(Component, Default)]
pub(crate) struct Move {
    pub(crate) dx: i32,
    pub(crate) dy: i32,
}

#[derive(Component)]
pub(crate) struct Rotate {
    pub(crate) direction: RotateDirection,
}

impl Default for Rotate {
    fn default() -> Self {
        Self {
            direction: RotateDirection::None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RotateDirection {
    None,
    Cw,
    Ccw,
    Half,
}

#[derive(Component)]
pub(crate) struct HoldRequest;

#[derive(Component)]
pub(crate) struct HardDrop;

#[derive(Component)]
pub(crate) struct Fix;

#[derive(Component)]
pub(crate) struct LockDown {
    pub(crate) turns: u8,
}

#[derive(Component)]
pub(crate) struct HoldUsed;

#[derive(Component)]
pub(crate) struct GameOver;

#[derive(Component)]
pub(crate) struct Gravity;

#[derive(Component)]
pub(crate) struct Matrix {
    pub(crate) cells: Array2<CellValue>,
}

impl Matrix {
    pub(crate) fn width(&self) -> usize {
        self.cells.ncols()
    }

    pub(crate) fn height(&self) -> usize {
        self.cells.nrows()
    }

    pub(crate) fn index(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        if x < 0 || y < 0 {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        (x < self.width() && y < self.height()).then_some((y, x))
    }

    pub(crate) fn get(&self, x: i32, y: i32) -> Option<CellValue> {
        self.index(x, y).map(|index| self.cells[index])
    }

    pub(crate) fn set(&mut self, x: i32, y: i32, value: CellValue) {
        if let Some(index) = self.index(x, y) {
            self.cells[index] = value;
        }
    }
}
