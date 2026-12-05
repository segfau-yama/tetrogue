use crate::fixtures::{count, is_selected, item_texts, texts, to_reward};
use bevy::prelude::*;
use tetrogue::game::card::component::{Pick, Skip};
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

fn menu_children(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<&Children, With<Menu>>()
        .single(world)
        .expect("メニューは1つ")
        .to_vec()
}

#[test]
fn カードの段に見出しと_3列のカード項目と全幅のスキップが出る() {
    let mut app = to_reward(&[("a_card", 5, 0), ("b_card", 5, 2)]);
    assert!(texts(&mut app).contains(&"カードを1枚選ぶ".to_string()));
    assert_eq!(count::<Menu>(&mut app), 1);
    assert_eq!(count::<MenuItem>(&mut app), 3);
    assert_eq!(count::<Pick>(&mut app), 2);
    assert_eq!(count::<Skip>(&mut app), 1);

    // メニューは3列のグリッド。
    let columns = {
        let world = app.world_mut();
        world.query::<&Menu>().single(world).unwrap().columns()
    };
    assert_eq!(columns, 3);

    // 先頭の項目だけが選ばれている。各カード項目は絵柄枠・名前・レベル変化・説明を持ち、最後は全幅のスキップ。
    let children = menu_children(&mut app);
    assert_eq!(children.len(), 3);
    assert_eq!(
        children
            .iter()
            .map(|&item| (item_texts(&mut app, item), is_selected(&mut app, item)))
            .collect::<Vec<_>>(),
        vec![
            (
                vec![
                    "絵柄".to_string(),
                    "a_card".to_string(),
                    "NEW → Lv1".to_string(),
                    "説明".to_string(),
                ],
                true,
            ),
            (
                vec![
                    "絵柄".to_string(),
                    "b_card".to_string(),
                    "Lv2 → Lv3".to_string(),
                    "説明".to_string(),
                ],
                false,
            ),
            (vec!["スキップ → 次の階".to_string()], false),
        ]
    );

    let skip = children[2];
    assert!(app.world().entity(skip).contains::<Skip>());
    assert_eq!(
        app.world().entity(skip).get::<Node>().unwrap().grid_column,
        GridPlacement::span(3)
    );
}

#[test]
fn 定義の数に関わらず_項目は定義の名前の順に並ぶ() {
    let mut app = to_reward(&[("c_card", 5, 0), ("a_card", 5, 0), ("b_card", 5, 0)]);
    let children = menu_children(&mut app);
    let picks = children
        .into_iter()
        .filter(|&item| app.world().entity(item).contains::<Pick>())
        .collect::<Vec<_>>();
    let order = picks
        .into_iter()
        .map(|item| item_texts(&mut app, item)[1].clone())
        .collect::<Vec<_>>();
    assert_eq!(order, ["a_card", "b_card", "c_card"]);
}
