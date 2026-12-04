use crate::game::shared::component::{Caption, Limit, Price};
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

    /// 項目の文字。名前、次の1つの値段、持っている数 / 上限。上限まで持っていれば、値段の代わりに「売り切れ」。
    /// 作ったときも、買ったあとの書き換えも、この文字を使う。
    pub fn label(caption: &Caption, price: &Price, limit: &Limit, owned: u32) -> String {
        let name = caption.name();
        let limit = limit.get();
        if owned >= limit {
            format!("{name}  売り切れ  所持 {owned}/{limit}")
        } else {
            format!("{name}  {} G  所持 {owned}/{limit}", price.for_next(owned))
        }
    }
}

/// ショップ画面の、いまのゴールドの文字(UI)の印。ゴールドが変わると書き換える。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GoldText;

impl GoldText {
    /// ゴールド `gold` の文字。
    pub fn label(gold: u64) -> String {
        format!("GOLD {gold}")
    }
}
