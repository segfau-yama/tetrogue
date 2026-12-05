use crate::fixtures::{item_text, title_app};
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use bevy::text::FontSize;
use tetrogue::game::shared::layout::{
    FRAME_COLOR, FRAME_THICKNESS, NORMAL_COLOR, PANEL_COLOR, SELECTED_COLOR, ui_node,
};
use tetrogue::game::shared::ui::component::{
    BodyText, HeaderBar, HeadingText, IconBox, Menu, MenuItem, NoteText, Panel, Screen,
};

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
fn パネルは_縦並びの_node_と枠と地が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let panel = world.spawn(Panel).id();
    let entity = world.entity(panel);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.flex_direction, FlexDirection::Column);
    assert_eq!(node.row_gap, Val::Px(Panel::GAP));
    assert_eq!(node.padding, UiRect::all(Val::Px(Panel::PADDING)));
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
    assert_eq!(entity.get::<BackgroundColor>().unwrap().0, PANEL_COLOR);
}

#[test]
fn パネルの_row_と_row_at_は_横並びの余白と枠を持ち_位置と大きさを合成できる() {
    let row = Panel::row();
    assert_eq!(row.flex_direction, FlexDirection::Row);
    assert_eq!(row.align_items, AlignItems::Center);
    assert_eq!(row.column_gap, Val::Px(Panel::GAP));
    assert_eq!(row.padding, UiRect::all(Val::Px(Panel::PADDING)));
    assert_eq!(row.border, UiRect::all(Val::Px(FRAME_THICKNESS)));

    let center = Vec2::new(10.0, 370.0);
    let size = Vec2::new(1800.0, 110.0);
    let placed = ui_node(center, size);
    let mut app = title_app();
    let world = app.world_mut();
    let panel = world.spawn((Panel, Panel::row_at(center, size))).id();
    let entity = world.entity(panel);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.position_type, placed.position_type);
    assert_eq!(node.left, placed.left);
    assert_eq!(node.top, placed.top);
    assert_eq!(node.margin, placed.margin);
    assert_eq!(node.width, placed.width);
    assert_eq!(node.height, placed.height);
    assert_eq!(node.flex_direction, row.flex_direction);
    assert_eq!(node.align_items, row.align_items);
    assert_eq!(node.column_gap, row.column_gap);
    assert_eq!(node.padding, row.padding);
    assert_eq!(node.border, row.border);
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
    assert_eq!(entity.get::<BackgroundColor>().unwrap().0, PANEL_COLOR);
}

#[test]
fn ヘッダーバーは_幅いっぱいで左右寄せの_node_と枠が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let bar = world.spawn(HeaderBar).id();
    let entity = world.entity(bar);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.width, Val::Percent(100.0));
    assert_eq!(node.flex_direction, FlexDirection::Row);
    assert_eq!(node.justify_content, JustifyContent::SpaceBetween);
    assert_eq!(node.align_items, AlignItems::Center);
    assert_eq!(
        node.padding,
        UiRect::axes(Val::Px(HeaderBar::PADDING_X), Val::Px(HeaderBar::PADDING_Y))
    );
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
}

#[test]
fn ヘッダーバーの_at_は_絶対位置と大きさに並びと余白と枠を合わせる() {
    let center = Vec2::new(0.0, 470.0);
    let size = Vec2::new(1800.0, 60.0);
    let placed = ui_node(center, size);
    let mut app = title_app();
    let world = app.world_mut();
    let bar = world.spawn((HeaderBar, HeaderBar::at(center, size))).id();
    let entity = world.entity(bar);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.position_type, placed.position_type);
    assert_eq!(node.left, placed.left);
    assert_eq!(node.top, placed.top);
    assert_eq!(node.margin, placed.margin);
    assert_eq!(node.width, placed.width);
    assert_eq!(node.height, placed.height);
    assert_eq!(node.flex_direction, FlexDirection::Row);
    assert_eq!(node.justify_content, JustifyContent::SpaceBetween);
    assert_eq!(node.align_items, AlignItems::Center);
    assert_eq!(
        node.padding,
        UiRect::axes(Val::Px(HeaderBar::PADDING_X), Val::Px(HeaderBar::PADDING_Y))
    );
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
}

#[test]
fn アイコン枠は_最小幅と高さが正方形で枠が必須の部品として付く() {
    let mut app = title_app();
    let world = app.world_mut();
    let icon = world.spawn(IconBox).id();
    let entity = world.entity(icon);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.min_width, Val::Px(IconBox::SIZE));
    assert_eq!(node.height, Val::Px(IconBox::SIZE));
    assert_eq!(
        node.padding,
        UiRect::horizontal(Val::Px(IconBox::PADDING_X))
    );
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(node.align_items, AlignItems::Center);
    assert_eq!(node.justify_content, JustifyContent::Center);
    assert_eq!(entity.get::<BorderColor>().unwrap().top, NORMAL_COLOR);
}

#[test]
fn アイコン枠の_label_は_略号の文字を子に持つ() {
    let mut app = title_app();
    let world = app.world_mut();
    let icon = world.spawn(IconBox::label("NEXT×6")).id();
    let entity = world.entity(icon);
    assert!(entity.contains::<IconBox>());
    assert_eq!(entity.get::<BorderColor>().unwrap().top, NORMAL_COLOR);
    let child = entity.get::<Children>().unwrap()[0];
    let text = world.entity(child);
    assert_eq!(text.get::<Text>().unwrap().0, "NEXT×6");
    assert_eq!(
        text.get::<TextFont>().unwrap().font_size,
        FontSize::Px(IconBox::FONT)
    );
    assert!(text.contains::<TextShadow>());
}

#[test]
fn 文字スタイルの部品は_印と文字と大きさと色と影を持つ() {
    let mut app = title_app();
    let world = app.world_mut();

    let heading = world.spawn(HeadingText::new("見出し")).id();
    let entity = world.entity(heading);
    assert!(entity.contains::<HeadingText>());
    assert_eq!(entity.get::<Text>().unwrap().0, "見出し");
    assert_eq!(
        entity.get::<TextFont>().unwrap().font_size,
        FontSize::Px(HeadingText::FONT)
    );
    assert_eq!(entity.get::<TextColor>().unwrap().0, SELECTED_COLOR);
    assert!(entity.contains::<TextShadow>());

    let body = world.spawn(BodyText::new("本文")).id();
    let entity = world.entity(body);
    assert!(entity.contains::<BodyText>());
    assert_eq!(entity.get::<Text>().unwrap().0, "本文");
    assert_eq!(
        entity.get::<TextFont>().unwrap().font_size,
        FontSize::Px(BodyText::FONT)
    );
    assert_eq!(entity.get::<TextColor>().unwrap().0, Color::WHITE);
    assert!(entity.contains::<TextShadow>());

    let note = world.spawn(NoteText::new("補足")).id();
    let entity = world.entity(note);
    assert!(entity.contains::<NoteText>());
    assert_eq!(entity.get::<Text>().unwrap().0, "補足");
    assert_eq!(
        entity.get::<TextFont>().unwrap().font_size,
        FontSize::Px(NoteText::FONT)
    );
    assert_eq!(entity.get::<TextColor>().unwrap().0, NORMAL_COLOR);
    assert!(entity.contains::<TextShadow>());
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
fn 項目の_card_node_は_縦積みで幅いっぱいの枠つき_node() {
    let mut app = title_app();
    let world = app.world_mut();
    let item = world.spawn((MenuItem, MenuItem::card_node())).id();
    let entity = world.entity(item);
    let node = entity.get::<Node>().unwrap();
    assert_eq!(node.flex_direction, FlexDirection::Column);
    assert_eq!(node.align_items, AlignItems::Stretch);
    assert_eq!(node.justify_content, JustifyContent::FlexStart);
    assert_eq!(node.row_gap, Val::Px(14.0));
    assert_eq!(node.padding, UiRect::all(Val::Px(24.0)));
    assert_eq!(node.border, UiRect::all(Val::Px(FRAME_THICKNESS)));
    assert_eq!(entity.get::<BorderColor>().unwrap().top, FRAME_COLOR);
    assert_eq!(entity.get::<BackgroundColor>().unwrap().0, Color::NONE);
}

#[test]
fn 項目の_span_node_は_指定した列数ぶんの幅を占める() {
    let base = MenuItem::node();
    let span = MenuItem::span_node(3);
    assert_eq!(span.grid_column, GridPlacement::span(3));
    assert_eq!(span.padding, base.padding);
    assert_eq!(span.border, base.border);
    assert_eq!(span.justify_content, base.justify_content);
    assert_eq!(span.align_items, base.align_items);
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
