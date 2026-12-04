use crate::fixtures::{app, floating_t, frame, put};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::score::component::{LevelText, LinesText, ScoreText};

fn text_of<T: Component>(app: &mut App) -> String {
    let world = app.world_mut();
    world
        .query_filtered::<&Text2d, With<T>>()
        .single(world)
        .unwrap()
        .0
        .clone()
}

#[test]
fn hud_に_score_level_lines_の文字がある() {
    let mut app = app();
    assert_eq!(text_of::<ScoreText>(&mut app), "0");
    assert_eq!(text_of::<LevelText>(&mut app), "1");
    assert_eq!(text_of::<LinesText>(&mut app), "0");
}

#[test]
fn 得点が変わると_score_の文字が更新される() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    // ハードドロップ 36 マス × 2 点。
    assert_eq!(text_of::<ScoreText>(&mut app), "72");
    assert_eq!(text_of::<LinesText>(&mut app), "0");
}
