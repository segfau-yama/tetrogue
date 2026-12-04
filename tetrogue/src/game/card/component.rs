use bevy::prelude::*;

/// カードの選択肢の項目の印。選ぶカードの定義の Entity を持つ。決定すると、その定義を `Player` に持たせる(`Grant`)。
/// `card_system` は、`Pick` か `Skip` を持つ項目だけを実行する(古い `MenuChosen` は無視する)。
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

/// 「スキップ」の項目の印。決定すると、何も選ばずに戦闘(次の階)へ進む(`card_system` が `Pick` と並べて見る)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skip;

/// 獲得画面のカードで提示している、カードの定義の一覧(`Name` の順。候補がなければ空)。`offer_system` が候補から選んで、画面の Entity に付ける。
/// 見本の Entity は作らず、定義の `Caption`・`Limit`・`Instances` を読む。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Offers(Vec<Entity>);

impl Offers {
    pub fn new(definitions: Vec<Entity>) -> Self {
        Self(definitions)
    }

    pub fn definitions(&self) -> &[Entity] {
        &self.0
    }
}
