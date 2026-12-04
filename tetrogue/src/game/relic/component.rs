use bevy::prelude::*;

/// 獲得画面で自動で取ったレリックの定義と、取る前に持っていた数。`gain_system` が選んで、画面の Entity に付ける(取れるものがなければ作らない)。
/// 見本の Entity は作らず、定義の `Caption`・`Limit` を読む。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gained {
    definition: Entity,
    before: usize,
}

impl Gained {
    pub fn new(definition: Entity, before: usize) -> Self {
        Self { definition, before }
    }

    pub fn definition(&self) -> Entity {
        self.definition
    }

    /// 取る前に持っていた数。
    pub fn before(&self) -> usize {
        self.before
    }
}

/// 戦闘の画面で、持っているレリックの略号を並べる行(`Text2d`)の印。戦闘ごとに作る(`DespawnOnExit(Battle)`)。持っていなければ作らない。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicBar;
