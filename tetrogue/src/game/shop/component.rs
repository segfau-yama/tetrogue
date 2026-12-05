use bevy::prelude::*;

/// 「もどる」の項目の印。決定すると、タイトルへ戻る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leave;

/// 「買う」の項目の印。レリックの定義(`Relic`・`Limit`・`Price`・`Caption`・`Name`)を1つ指す。決定すると、そのレリックを1つ買う。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buy(Entity);

impl Buy {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}

/// ショップ画面の、いまのゴールドの文字(UI)の印。ゴールドが変わると書き換える。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GoldText;

/// 「買う」の項目の中の、所持数の文字(UI)の印。指す定義(`Relic`)の持っている数を持つ。`Profile` が変わると書き換える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedText(Entity);

impl OwnedText {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}

/// 「買う」の項目の中の、値段(または売り切れ)の文字(UI)の印。指す定義(`Relic`)の次の1つの値段を持つ。`Profile` が変わると書き換える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriceText(Entity);

impl PriceText {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}
