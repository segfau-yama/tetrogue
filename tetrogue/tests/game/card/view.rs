use crate::fixtures::{count, item_text, menu_items, texts, to_reward};
use bevy::prelude::*;
use tetrogue::game::card::component::Pick;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

#[test]
fn カードの段に見出しと_カードごとの項目が出る() {
    let mut app = to_reward(&[("a_card", 5, 0), ("b_card", 5, 2)]);
    assert!(texts(&mut app).contains(&"カードを1枚選ぶ".to_string()));
    // 先頭の項目だけが選ばれている。持っていなければ NEW。最後はスキップ。
    assert_eq!(
        menu_items(&mut app),
        vec![
            ("a_card  NEW → Lv1  説明".to_string(), true),
            ("b_card  Lv2 → Lv3  説明".to_string(), false),
            ("スキップ → 次の階".to_string(), false),
        ]
    );
    assert_eq!(count::<Menu>(&mut app), 1);
    assert_eq!(count::<MenuItem>(&mut app), 3);
    assert_eq!(count::<Pick>(&mut app), 2);
}

#[test]
fn 定義の数に関わらず_項目は定義の名前の順に並ぶ() {
    let mut app = to_reward(&[("c_card", 5, 0), ("a_card", 5, 0), ("b_card", 5, 0)]);
    let items = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, (With<Pick>, With<MenuItem>)>()
            .iter(world)
            .collect::<Vec<_>>()
    };
    let order = items
        .into_iter()
        .map(|item| item_text(&mut app, item))
        .collect::<Vec<_>>();
    assert_eq!(order.len(), 3);
    assert!(order.windows(2).all(|pair| pair[0] <= pair[1]), "{order:?}");
}
