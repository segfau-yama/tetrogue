use crate::fixtures::{count, texts, to_reward};
use bevy::prelude::*;
use tetrogue::game::card::component::Pick;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

#[test]
fn カードの段に見出しと_カードごとの項目が出る() {
    let mut app = to_reward(&[("a_card", 5, 0), ("b_card", 5, 2)]);
    let shown = texts(&mut app);
    assert!(shown.contains(&"カードを1枚選ぶ".to_string()), "{shown:?}");
    // 先頭の項目は選ばれているので、「> 」が付く。持っていなければ NEW。
    assert!(
        shown.contains(&"> a_card  NEW → Lv1  説明".to_string()),
        "{shown:?}"
    );
    assert!(
        shown.contains(&"b_card  Lv2 → Lv3  説明".to_string()),
        "{shown:?}"
    );
    assert!(
        shown.contains(&"スキップ → 次の階".to_string()),
        "{shown:?}"
    );
    assert_eq!(count::<Menu>(&mut app), 1);
    assert_eq!(count::<MenuItem>(&mut app), 3);
    assert_eq!(count::<Pick>(&mut app), 2);
}

#[test]
fn 定義の数に関わらず_項目は定義の名前の順に並ぶ() {
    let mut app = to_reward(&[("c_card", 5, 0), ("a_card", 5, 0), ("b_card", 5, 0)]);
    let world = app.world_mut();
    let order = world
        .query::<(&Pick, &MenuItem)>()
        .iter(world)
        .map(|(_, item)| item.label().to_string())
        .collect::<Vec<_>>();
    assert_eq!(order.len(), 3);
    assert!(order.windows(2).all(|pair| pair[0] <= pair[1]), "{order:?}");
}
