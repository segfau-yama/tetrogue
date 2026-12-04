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
            Menu::default(),
            children![MenuItem::new("a"), MenuItem::new("b"), MenuItem::new("c")],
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
    let down = moved.get::<Menu>().unwrap().down(3).down(3);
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

#[test]
fn ゲージの中身は_割合に合わせた幅になり_左端にそろう() {
    use tetrogue::game::shared::ui::component::Gauge;
    let mut app = title_app();
    let size = Vec2::new(200.0, 20.0);
    let fill = app
        .world_mut()
        .spawn((
            Gauge::new(size).with_fraction(0.25),
            Sprite::from_color(Color::WHITE, Vec2::ZERO),
            Transform::default(),
        ))
        .id();
    frame(&mut app, 16, &[], &[]);
    let read = |app: &App| {
        let entity = app.world().entity(fill);
        (
            entity.get::<Sprite>().unwrap().custom_size.unwrap(),
            entity.get::<Transform>().unwrap().translation.x,
        )
    };
    // 幅 50、左端は -100 のまま(中心は -75)。
    assert_eq!(read(&app), (Vec2::new(50.0, 20.0), -75.0));
    let mut gauge = app.world_mut().entity_mut(fill);
    let full = gauge.get::<Gauge>().unwrap().with_fraction(1.0);
    *gauge.get_mut::<Gauge>().unwrap() = full;
    frame(&mut app, 16, &[], &[]);
    assert_eq!(read(&app), (size, 0.0));
}

#[test]
fn 枠を付けると_地のスプライトと4辺の子ができる() {
    use tetrogue::game::shared::layout::{
        FRAME_COLOR, FRAME_THICKNESS, PANEL_COLOR, Z_GRID, Z_PANEL,
    };
    use tetrogue::game::shared::ui::component::Frame;
    let mut app = title_app();
    let size = Vec2::new(100.0, 50.0);
    let panel = app
        .world_mut()
        .spawn((
            Frame::new(size),
            Transform::from_xyz(10.0, 20.0, Z_PANEL),
            Visibility::Hidden,
        ))
        .id();
    let world = app.world();
    let entity = world.entity(panel);
    let sprite = entity.get::<Sprite>().unwrap();
    assert_eq!(
        (sprite.color, sprite.custom_size),
        (PANEL_COLOR, Some(size))
    );
    // 付ける側が決めた位置と表示は、そのまま。
    assert_eq!(entity.get::<Transform>().unwrap().translation.x, 10.0);
    assert_eq!(*entity.get::<Visibility>().unwrap(), Visibility::Hidden);
    let children = entity.get::<Children>().unwrap();
    assert_eq!(children.len(), 4);
    let t = FRAME_THICKNESS;
    let bars = [
        (
            Vec2::new(0.0, 25.0 + t / 2.0),
            Vec2::new(100.0 + 2.0 * t, t),
        ),
        (
            Vec2::new(0.0, -25.0 - t / 2.0),
            Vec2::new(100.0 + 2.0 * t, t),
        ),
        (Vec2::new(-50.0 - t / 2.0, 0.0), Vec2::new(t, 50.0)),
        (Vec2::new(50.0 + t / 2.0, 0.0), Vec2::new(t, 50.0)),
    ];
    for (child, (offset, bar)) in children.iter().zip(bars) {
        let child = world.entity(child);
        let sprite = child.get::<Sprite>().unwrap();
        assert_eq!((sprite.color, sprite.custom_size), (FRAME_COLOR, Some(bar)));
        assert_eq!(
            child.get::<Transform>().unwrap().translation,
            offset.extend(Z_GRID - Z_PANEL)
        );
    }
}

#[test]
fn 戦闘の枠は_盤面_hold_next_敵の領域の4つで_それぞれ4辺を持つ() {
    use crate::fixtures::battle_app_with_relics;
    use tetrogue::game::shared::layout::FRAME_COLOR;
    use tetrogue::game::shared::ui::component::Frame;
    let mut app = battle_app_with_relics(&[("hold", 1)]);
    let world = app.world_mut();
    let frames = world
        .query::<(&Frame, &Children)>()
        .iter(world)
        .map(|(_, children)| {
            children
                .iter()
                .filter(|&child| {
                    world
                        .get::<Sprite>(child)
                        .is_some_and(|sprite| sprite.color == FRAME_COLOR)
                })
                .count()
        })
        .collect::<Vec<_>>();
    assert_eq!(frames, vec![4; 4]);
}

#[test]
fn 項目のラベルを書き換えると_選択はそのままで_その項目だけ描き直される() {
    let mut app = title_app();
    let menu = app
        .world_mut()
        .spawn((
            Menu::default(),
            children![MenuItem::new("a"), MenuItem::new("b"), MenuItem::new("c")],
        ))
        .id();
    frame(&mut app, 16, &[], &[]);
    let second = app.world().entity(menu).get::<Children>().unwrap()[1];
    *app.world_mut()
        .entity_mut(second)
        .get_mut::<MenuItem>()
        .unwrap() = MenuItem::new("B2");
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        shown(&mut app, menu),
        vec![
            ("> a".to_string(), SELECTED_COLOR),
            ("B2".to_string(), NORMAL_COLOR),
            ("c".to_string(), NORMAL_COLOR),
        ]
    );
    // 選んでいる項目の書き換えは、「> 」と選択色を保つ。
    let first = app.world().entity(menu).get::<Children>().unwrap()[0];
    *app.world_mut()
        .entity_mut(first)
        .get_mut::<MenuItem>()
        .unwrap() = MenuItem::new("A2");
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        shown(&mut app, menu)[0],
        ("> A2".to_string(), SELECTED_COLOR)
    );
}
