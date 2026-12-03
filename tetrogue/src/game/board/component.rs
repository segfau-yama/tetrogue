use crate::game::core::models::board::GARBAGE;
use crate::game::core::models::mino::{Index, MinoKind};
use bevy::prelude::*;
use num_complex::Complex;

/// 敗北の原因。ラン終了画面に出す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefeatCause {
    /// 出たミノが盤面と重なった。
    BlockOut,
    /// ミノが、すべて隠し行に収まる位置で固定された。
    LockOut,
    /// せり上がりで、ブロックが盤面の上端に届いた。
    TopOut,
}

/// 敗北した(ブロックアウト、ロックアウト、トップアウト)プレイヤーに付ける。原因を持つ。
/// services の `GameOver`(判定の型)と区別するため、`Defeated` と名づける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defeated {
    cause: DefeatCause,
}

impl Defeated {
    pub fn new(cause: DefeatCause) -> Self {
        Self { cause }
    }

    pub fn cause(&self) -> DefeatCause {
        self.cause
    }
}

/// 盤面の1マス。起動時に、見える行ぶんを作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    index: Index,
}

impl Cell {
    pub fn new(index: Index) -> Self {
        Self { index }
    }

    /// 盤面上の座標(隠し行を含む行番号)。
    pub fn index(&self) -> Index {
        self.index
    }
}

/// 敗北の覆い(UI)。`Defeated` があるときだけ表示する。
#[derive(Component)]
pub struct DefeatedCover;

/// 画像のハンドル。`textures_setup_system` が `AssetServer` で読み込む。盤面、ミノ、Next の描画が使う。
/// `AssetServer` がないとき(`MinimalPlugins` のテストなど)は、既定のハンドルのまま。
#[derive(Resource, Clone, Debug, Default)]
pub struct Textures {
    block: Handle<Image>,
}

impl Textures {
    pub fn new(block: Handle<Image>) -> Self {
        Self { block }
    }

    /// ブロックの画像。色は `Sprite` の色の乗算で付ける。
    pub fn block(&self) -> &Handle<Image> {
        &self.block
    }
}

/// 画面での見た目。ブロックの色を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Display(pub Color);

/// ミノの種類の色。
impl From<MinoKind> for Display {
    fn from(kind: MinoKind) -> Self {
        Self(match kind {
            MinoKind::I => Color::srgb_u8(0x42, 0xaf, 0xe1),
            MinoKind::O => Color::srgb_u8(0xf7, 0xd3, 0x08),
            MinoKind::T => Color::srgb_u8(0xb9, 0x4b, 0xc6),
            MinoKind::S => Color::srgb_u8(0x66, 0xc6, 0x5c),
            MinoKind::Z => Color::srgb_u8(0xef, 0x62, 0x4d),
            MinoKind::J => Color::srgb_u8(0x11, 0x65, 0xb5),
            MinoKind::L => Color::srgb_u8(0xef, 0x95, 0x35),
        })
    }
}

/// 盤面のセル(実部が 0 なら空きで透明、`GARBAGE` ならせり上がりの灰色、それ以外は `MinoKind::id` の色)の色にする。
/// 知らない値は、せり上がりと同じ灰色にする。
impl From<Complex<i32>> for Display {
    fn from(cell: Complex<i32>) -> Self {
        let garbage = Self(Color::srgb(0.5, 0.5, 0.5));
        match cell.re {
            0 => Self(Color::NONE),
            GARBAGE => garbage,
            id => MinoKind::ALL
                .into_iter()
                .find(|kind| kind.id() == id)
                .map_or(garbage, Self::from),
        }
    }
}
