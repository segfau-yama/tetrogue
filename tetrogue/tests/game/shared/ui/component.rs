use crate::fixtures::title_app;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use tetrogue::game::shared::ui::component::Screen;

#[test]
fn 文字には_影が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let ui = world.spawn(Text::new("a")).id();
    let in_world = world.spawn(Text2d::new("b")).id();
    assert!(world.entity(ui).contains::<TextShadow>());
    assert!(world.entity(in_world).contains::<Text2dShadow>());
}

#[test]
fn 画面は_全画面で縦並びの中央の_node_を持つ() {
    let mut app = title_app();
    let world = app.world_mut();
    let screen = world.spawn(Screen).id();
    let node = world.entity(screen).get::<Node>().unwrap();
    assert_eq!(node.width, Val::Percent(100.0));
    assert_eq!(node.height, Val::Percent(100.0));
    assert_eq!(node.flex_direction, FlexDirection::Column);
    assert_eq!(node.justify_content, JustifyContent::Center);
    assert_eq!(node.align_items, AlignItems::Center);
}

#[test]
fn タイトルと獲得とラン終了の画面は_画面の部品を持つ() {
    use crate::fixtures::{count, go};
    use tetrogue::game::shared::schedule::AppState;
    let mut app = title_app();
    assert_eq!(count::<Screen>(&mut app), 1);
    go(&mut app, AppState::Battle);
    go(&mut app, AppState::RunEnd);
    assert_eq!(count::<Screen>(&mut app), 1);
}
