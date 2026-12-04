use bevy::prelude::Entity;
use tetrogue::game::relic::component::{Offer, RewardItem, RewardMenu};

#[test]
fn 提示は定義の_entity_を持つ() {
    let definition = Entity::PLACEHOLDER;
    assert_eq!(Offer::new(definition).definition(), definition);
}

#[test]
fn 獲得画面の選択は_先頭から始まり_上下で巡る() {
    let menu = RewardMenu::default();
    assert_eq!(menu.selected(), 0);
    assert_eq!(menu.down(2).selected(), 1);
    assert_eq!(menu.down(2).down(2).selected(), 0);
    assert_eq!(menu.up(2).selected(), 1);
    assert_eq!(menu.up(2).up(2).selected(), 0);
}

#[test]
fn 項目が空でも_選択はあふれない() {
    let menu = RewardMenu::default();
    assert_eq!(menu.down(0).selected(), 0);
    assert_eq!(menu.up(0).selected(), 0);
}

#[test]
fn 項目は番号と表示名を持つ() {
    let item = RewardItem::new(1, "取らない");
    assert_eq!(item.index(), 1);
    assert_eq!(item.label(), "取らない");
}
