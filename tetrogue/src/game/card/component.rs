use bevy::prelude::*;

/// カードの選択肢の項目の印。選ぶカードの定義の Entity を持つ。決定すると、その定義を `Player` に持たせる(`Grant`)。
/// `card_system` は、この印を持つ項目だけを実行する(ほかの段の項目の、古い `MenuChosen` は無視する)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick(Entity);

impl Pick {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}
