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
    let menu = Menu::new(3);
    assert_eq!(menu.selected(), 0);
    assert_eq!(menu.down().selected(), 1);
    assert_eq!(menu.down().down().down().selected(), 0);
    assert_eq!(menu.up().selected(), 2);
    assert_eq!(menu.up().up().up().selected(), 0);
}

#[test]
fn メニューは_選んでいる項目だけを選んでいると答える() {
    let menu = Menu::new(2).down();
    assert!(!menu.selects(&MenuItem::new(0, "a")));
    assert!(menu.selects(&MenuItem::new(1, "b")));
}

#[test]
#[should_panic]
fn 項目のないメニューは作れない() {
    Menu::new(0);
}

#[test]
fn 項目は番号とラベルを持ち_文字と色が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let item = world.spawn(MenuItem::new(2, "ラベル")).id();
    let item = world.entity(item);
    assert_eq!(item.get::<MenuItem>().unwrap().index(), 2);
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

#[test]
fn 枠は地の外側を囲む4辺を持つ() {
    use tetrogue::game::shared::layout::FRAME_THICKNESS;
    use tetrogue::game::shared::ui::component::Frame;
    let frame = Frame::new(Vec2::new(100.0, 50.0));
    let t = FRAME_THICKNESS;
    assert_eq!(
        frame.bars(),
        [
            (
                Vec2::new(0.0, 25.0 + t / 2.0),
                Vec2::new(100.0 + 2.0 * t, t)
            ),
            (
                Vec2::new(0.0, -25.0 - t / 2.0),
                Vec2::new(100.0 + 2.0 * t, t)
            ),
            (Vec2::new(-50.0 - t / 2.0, 0.0), Vec2::new(t, 50.0)),
            (Vec2::new(50.0 + t / 2.0, 0.0), Vec2::new(t, 50.0)),
        ]
    );
}
