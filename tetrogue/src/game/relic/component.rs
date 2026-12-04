use bevy::prelude::*;

/// 獲得画面で提示しているレリックの定義。`offer_system` が候補から選んで、画面の Entity に付ける。
/// 見本の Entity は作らず、定義の `Caption`・`Limit`・`Instances` を読む。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer(Entity);

impl Offer {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}

/// 「取る」の項目の印。決定すると、提示されたレリックを取る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Take;

/// 「取らない」の項目の印。ラベルとしてだけ付ける(どの system も読まない。`Take` 以外の項目は、すべて何も取らずに次の階へ進む)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skip;

/// 戦闘の画面で、持っているレリックの略号を並べる行(`Text2d`)の印。戦闘ごとに作る(`DespawnOnExit(Battle)`)。持っていなければ作らない。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicBar;
