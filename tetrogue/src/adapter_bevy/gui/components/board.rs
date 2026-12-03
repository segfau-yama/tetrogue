use crate::adapter_bevy::core::models::mino::Index;
use bevy::prelude::*;

/// 盤面の親。盤面の地とセルの親になる。
#[derive(Component)]
pub struct Field;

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
