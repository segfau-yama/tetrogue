use crate::adapter_bevy::core::models::board::GARBAGE;
use crate::adapter_bevy::core::models::mino::MinoKind;
use bevy::prelude::Component;
use num_complex::Complex;

/// 画面での見た目。表示する1文字を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Display(pub char);

/// `I` や `T` のように、ミノの種類を表す1文字にする。
impl From<MinoKind> for Display {
    fn from(kind: MinoKind) -> Self {
        Self(match kind {
            MinoKind::I => 'I',
            MinoKind::O => 'O',
            MinoKind::T => 'T',
            MinoKind::S => 'S',
            MinoKind::Z => 'Z',
            MinoKind::J => 'J',
            MinoKind::L => 'L',
        })
    }
}

/// 盤面のセル(実部が 0 なら空きの `.`、`GARBAGE` ならせり上がりの `#`、それ以外は `MinoKind::id`)を1文字にする。
/// 知らない値は、せり上がりと同じ `#` にする。
impl From<Complex<i32>> for Display {
    fn from(cell: Complex<i32>) -> Self {
        match cell.re {
            0 => Self('.'),
            GARBAGE => Self('#'),
            id => MinoKind::from_id(id).map_or(Self('#'), Self::from),
        }
    }
}
