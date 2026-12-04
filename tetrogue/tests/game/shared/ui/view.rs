use crate::fixtures::{frame, title_app};
use bevy::prelude::*;
use tetrogue::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR};
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

/// 項目が3つのメニューを作り、(文字、色)の並びを返す。
fn shown(app: &mut App, menu: Entity) -> Vec<(String, Color)> {
    let world = app.world_mut();
    let children = world.entity(menu).get::<Children>().unwrap().to_vec();
    children
        .into_iter()
        .map(|child| {
            let entity = world.entity(child);
            (
                entity.get::<Text>().unwrap().0.clone(),
                entity.get::<TextColor>().unwrap().0,
            )
        })
        .collect()
}

#[test]
fn 選んでいる項目だけに矢印と選択色が付き_選択が変わると移る() {
    let mut app = title_app();
    let menu = app
        .world_mut()
        .spawn((
            Menu::new(3),
            children![
                MenuItem::new(0, "a"),
                MenuItem::new(1, "b"),
                MenuItem::new(2, "c")
            ],
        ))
        .id();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        shown(&mut app, menu),
        vec![
            ("> a".to_string(), SELECTED_COLOR),
            ("b".to_string(), NORMAL_COLOR),
            ("c".to_string(), NORMAL_COLOR),
        ]
    );
    let mut moved = app.world_mut().entity_mut(menu);
    let down = moved.get::<Menu>().unwrap().down().down();
    *moved.get_mut::<Menu>().unwrap() = down;
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        shown(&mut app, menu),
        vec![
            ("a".to_string(), NORMAL_COLOR),
            ("b".to_string(), NORMAL_COLOR),
            ("> c".to_string(), SELECTED_COLOR),
        ]
    );
}
