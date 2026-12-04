use crate::fixtures::{item_text, title_app};
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use tetrogue::game::shared::layout::{FRAME_COLOR, FRAME_THICKNESS};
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
fn 縦のメニューは先頭の項目から始まり_上下で動き_端で止まる() {
    let menu = Menu::default();
    assert_eq!((menu.selected(), menu.columns()), (0, 1));
    assert_eq!(menu.down(3).selected(), 1);
    assert_eq!(menu.down(3).down(3).down(3).selected(), 2);
    assert_eq!(menu.up(3).selected(), 0);
    assert_eq!(menu.down(3).down(3).up(3).selected(), 1);
}

#[test]
fn 左右は_1つずつ動き_端で巡る() {
    let menu = Menu::default();
    assert_eq!(menu.right(3).selected(), 1);
    assert_eq!(menu.right(3).right(3).right(3).selected(), 0);
    assert_eq!(menu.left(3).selected(), 2);
    assert_eq!(menu.left(3).left(3).left(3).selected(), 0);
}

#[test]
fn 列があるメニューは_上下で1行ずつ動き_最後の項目で止まる() {
    // 4列で、項目が4つ(1行)と、8つ(2行)。
    let menu = Menu::new(4);
    assert_eq!(menu.columns(), 4);
    assert_eq!(menu.right(4).right(4).selected(), 2);
    assert_eq!(menu.down(4).selected(), 3);
    assert_eq!(menu.right(4).down(4).selected(), 3);
    assert_eq!(menu.right(4).down(8).selected(), 5);
    assert_eq!(menu.right(4).down(8).down(8).selected(), 7);
    assert_eq!(menu.right(4).down(8).up(8).selected(), 1);
    assert_eq!(menu.right(4).up(8).selected(), 0);
    // 最後の行が欠けているとき、下は最後の項目。
    let menu = Menu::new(4).right(7).right(7).right(7).right(7);
    assert_eq!(menu.selected(), 4);
    assert_eq!(menu.down(7).selected(), 6);
    assert_eq!(menu.up(7).selected(), 0);
}

#[test]
#[should_panic(expected = "メニューの列は 1 以上にする")]
fn 列が_0_のメニューは作れない() {
    Menu::new(0);
}

#[test]
fn メニューの_node_は_列の数のグリッド() {
    let node = Menu::new(3).node();
    assert_eq!(node.display, Display::Grid);
    let expected: Vec<RepeatedGridTrack> = RepeatedGridTrack::flex(3, 1.0);
    assert_eq!(node.grid_template_columns, expected);
    assert_eq!(Menu::default().node().grid_template_columns.len(), 1);
}

#[test]
fn メニューは_選んでいる子の_entity_を答える() {
    let mut app = title_app();
    let world = app.world_mut();
    let menu = world
        .spawn((
            Menu::default().down(2),
            children![MenuItem::label("a"), MenuItem::label("b")],
        ))
        .id();
    let children = world.entity(menu).get::<Children>().unwrap();
    let chosen = world.entity(menu).get::<Menu>().unwrap().chosen(children);
    assert_eq!(chosen, Some(children[1]));
}

#[test]
fn 項目は枠つきのボタンで_文字は子に持つ() {
    let mut app = title_app();
    let world = app.world_mut();
    let item = world.spawn(MenuItem::label("ラベル")).id();
    let entity = world.entity(item);
    assert!(entity.contains::<MenuItem>());
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
    assert_eq!(entity.get::<BackgroundColor>().unwrap().0, Color::NONE);
    assert_eq!(item_text(&mut app, item), "ラベル");
}

#[test]
fn 項目の印だけでも_枠と地が必須の部品として付く() {
    let mut app = title_app();
    let item = app.world_mut().spawn(MenuItem).id();
    let entity = app.world().entity(item);
    assert!(entity.contains::<Node>() && entity.contains::<BorderColor>());
    assert!(entity.contains::<BackgroundColor>());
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
