use crate::fixtures::title_app;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use tetrogue::game::shared::layout::NORMAL_COLOR;
use tetrogue::game::shared::ui::component::{Menu, MenuItem, Screen};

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

#[test]
fn メニューは先頭の項目から始まり_上下で巡る() {
    let menu = Menu::default();
    assert_eq!(menu.selected(), 0);
    assert_eq!(menu.down(3).selected(), 1);
    assert_eq!(menu.down(3).down(3).down(3).selected(), 0);
    assert_eq!(menu.up(3).selected(), 2);
    assert_eq!(menu.up(3).up(3).up(3).selected(), 0);
}

#[test]
fn メニューは_選んでいる子の_entity_を答える() {
    let mut app = title_app();
    let world = app.world_mut();
    let menu = world
        .spawn((
            Menu::default().down(2),
            children![MenuItem::new("a"), MenuItem::new("b")],
        ))
        .id();
    let children = world.entity(menu).get::<Children>().unwrap();
    let chosen = world.entity(menu).get::<Menu>().unwrap().chosen(children);
    assert_eq!(chosen, Some(children[1]));
}

#[test]
fn 項目はラベルを持ち_文字と色が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let item = world.spawn(MenuItem::new("ラベル")).id();
    let item = world.entity(item);
    assert_eq!(item.get::<MenuItem>().unwrap().label(), "ラベル");
    assert!(item.contains::<Text>());
    assert_eq!(item.get::<TextColor>().unwrap().0, NORMAL_COLOR);
}

#[test]
fn ゲージは空から始まり_割合は_0_から_1_に丸められる() {
    use bevy::math::Vec2;
    use tetrogue::game::shared::ui::component::Gauge;
    let gauge = Gauge::new(Vec2::new(100.0, 10.0));
    assert_eq!(gauge.fraction(), 0.0);
    assert_eq!(gauge.with_fraction(0.25).fraction(), 0.25);
    assert_eq!(gauge.with_fraction(1.5).fraction(), 1.0);
    assert_eq!(gauge.with_fraction(-1.0).fraction(), 0.0);
    // 満ちている部分は、左端にそろう。
    let half = gauge.with_fraction(0.5);
    assert_eq!(half.filled(), Vec2::new(50.0, 10.0));
    assert_eq!(half.center_x(), -25.0);
    assert_eq!(gauge.with_fraction(1.0).center_x(), 0.0);
}
