use crate::fixtures::{app, floating_t, frame, put};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::score::component::{Stat, StatText};

fn text_of(app: &mut App, stat: Stat) -> String {
    let world = app.world_mut();
    world
        .query::<(&StatText, &Text2d)>()
        .iter(world)
        .find(|(s, _)| s.0 == stat)
        .map(|(_, text)| text.0.clone())
        .unwrap()
}

#[test]
fn hud_に_score_level_lines_の文字がある() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(world.query::<&StatText>().iter(world).count(), 3);
    assert_eq!(text_of(&mut app, Stat::Score), "0");
    assert_eq!(text_of(&mut app, Stat::Level), "1");
    assert_eq!(text_of(&mut app, Stat::Lines), "0");
}

#[test]
fn 得点が変わると_score_の文字が更新される() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    // ハードドロップ 36 マス × 2 点。
    assert_eq!(text_of(&mut app, Stat::Score), "72");
    assert_eq!(text_of(&mut app, Stat::Lines), "0");
}
