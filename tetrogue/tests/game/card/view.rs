use crate::fixtures::{count, texts, to_card_step};
use bevy::prelude::*;
use tetrogue::game::card::component::Pick;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

#[test]
fn カードの段に見出しと_カードごとの項目が出る() {
    let mut app = to_card_step(&[("a_card", 5, 0), ("b_card", 5, 2)]);
    let shown = texts(&mut app);
    assert!(shown.contains(&"カード獲得".to_string()), "{shown:?}");
    // 先頭の項目は選ばれているので、「> 」が付く。
    assert!(
        shown.contains(&"> a_card Lv 0 → 1  説明".to_string()),
        "{shown:?}"
    );
    assert!(
        shown.contains(&"b_card Lv 2 → 3  説明".to_string()),
        "{shown:?}"
    );
    assert_eq!(count::<Menu>(&mut app), 1);
    assert_eq!(count::<MenuItem>(&mut app), 2);
    assert_eq!(count::<Pick>(&mut app), 2);
}

#[test]
fn 定義の数に関わらず_項目は定義の名前の順に並ぶ() {
    let mut app = to_card_step(&[("c_card", 5, 0), ("a_card", 5, 0), ("b_card", 5, 0)]);
    let world = app.world_mut();
    let order = world
        .query::<(&Pick, &MenuItem)>()
        .iter(world)
        .map(|(_, item)| item.label().to_string())
        .collect::<Vec<_>>();
    assert_eq!(order.len(), 3);
    assert!(order.windows(2).all(|pair| pair[0] <= pair[1]), "{order:?}");
}
