use crate::fixtures::{count, frame, go, tap, texts, title_app};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::title::component::{Choice, MenuItem};
use tetrogue::game::title::view::{NORMAL_COLOR, SELECTED_COLOR};

fn item(app: &mut App, choice: Choice) -> (String, Color) {
    let world = app.world_mut();
    world
        .query::<(&MenuItem, &Text, &TextColor)>()
        .iter(world)
        .find(|(item, _, _)| item.0 == choice)
        .map(|(_, text, color)| (text.0.clone(), color.0))
        .expect("項目がある")
}

#[test]
fn タイトルとメニューの項目が出る() {
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"TETROGUE".to_string()));
    assert_eq!(count::<MenuItem>(&mut app), 2);
    assert_eq!(item(&mut app, Choice::Start).0, "> RUN START");
    assert_eq!(item(&mut app, Choice::Quit).0, "QUIT");
}

#[test]
fn 選んでいる項目だけ色が違う() {
    let mut app = title_app();
    assert_eq!(item(&mut app, Choice::Start).1, SELECTED_COLOR);
    assert_eq!(item(&mut app, Choice::Quit).1, NORMAL_COLOR);
    tap(&mut app, KeyCode::ArrowDown);
    // 次の更新で、描画に反映される。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        item(&mut app, Choice::Start),
        ("RUN START".to_string(), NORMAL_COLOR)
    );
    assert_eq!(
        item(&mut app, Choice::Quit),
        ("> QUIT".to_string(), SELECTED_COLOR)
    );
}

#[test]
fn タイトルに戻ると_メニューが作り直される() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    go(&mut app, AppState::RunEnd);
    assert_eq!(count::<MenuItem>(&mut app), 0);
    go(&mut app, AppState::Title);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<MenuItem>(&mut app), 2);
    // 選択は、先頭から。
    assert_eq!(item(&mut app, Choice::Start).0, "> RUN START");
}
