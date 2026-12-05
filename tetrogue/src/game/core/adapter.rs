//! 操作中のミノを4つの部品(`MinoKind`・`Index`・`Direction`・`LockDownState`)として持つ Entity と、
//! 計算用の `Mino` のあいだを橋渡しする `QueryData` アダプタ。
use crate::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;

/// 操作中のミノを表す印。`ActiveMino` に含めることで、操作中のミノ以外を誤って取らないようにする。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Active;

/// 操作中のミノの4つの部品をまとめて読み書きする `QueryData`。
/// 読み取り時は `mino()` で `Mino` を組み立て、書き戻し時は `set()` で変わった部品だけを更新する(`set_if_neq`)。
#[derive(QueryData)]
#[query_data(mutable)]
pub struct ActiveMino {
    _active: &'static Active,
    kind: &'static mut MinoKind,
    index: &'static mut Index,
    direction: &'static mut Direction,
    lock_down: &'static mut LockDownState,
}

impl ActiveMinoReadOnlyItem<'_, '_> {
    /// 4つの部品から計算用の `Mino` を組み立てる。
    pub fn mino(&self) -> Mino {
        Mino::from((*self.kind, *self.index, *self.direction, *self.lock_down))
    }
}

impl ActiveMinoItem<'_, '_> {
    /// 4つの部品から計算用の `Mino` を組み立てる。
    pub fn mino(&self) -> Mino {
        Mino::from((*self.kind, *self.index, *self.direction, *self.lock_down))
    }

    /// 計算結果の `Mino` を4つの部品に分解し、変わった部品だけを書き戻す(`set_if_neq`)。
    pub fn set(&mut self, mino: Mino) {
        let (kind, index, direction, lock_down) = mino.into();
        self.kind.set_if_neq(kind);
        self.index.set_if_neq(index);
        self.direction.set_if_neq(direction);
        self.lock_down.set_if_neq(lock_down);
    }
}
