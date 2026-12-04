use crate::fixtures::{count, frame, go, tap, texts, title_app};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR};
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

fn item(app: &mut App, index: usize) -> (String, Color) {
    let world = app.world_mut();
    let children = world.query::<(&Menu, &Children)>().single(world).unwrap().1;
    let entity = world.entity(children[index]);
    (
        entity.get::<Text>().unwrap().0.clone(),
        entity.get::<TextColor>().unwrap().0,
    )
}

#[test]
fn タイトルとメニューの項目が出る() {
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"TETROGUE".to_string()));
    assert_eq!(count::<MenuItem>(&mut app), 3);
    assert_eq!(item(&mut app, 0).0, "> ラン開始");
    assert_eq!(item(&mut app, 1).0, "ショップ");
    assert_eq!(item(&mut app, 2).0, "終了");
}

#[test]
fn 選んでいる項目だけ色が違う() {
    let mut app = title_app();
    assert_eq!(item(&mut app, 0).1, SELECTED_COLOR);
    assert_eq!(item(&mut app, 1).1, NORMAL_COLOR);
    assert_eq!(item(&mut app, 2).1, NORMAL_COLOR);
    tap(&mut app, KeyCode::ArrowDown);
    // 次の更新で、描画に反映される。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(item(&mut app, 0), ("ラン開始".to_string(), NORMAL_COLOR));
    assert_eq!(
        item(&mut app, 1),
        ("> ショップ".to_string(), SELECTED_COLOR)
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
    assert_eq!(count::<MenuItem>(&mut app), 3);
    // 選択は、先頭から。
    assert_eq!(item(&mut app, 0).0, "> ラン開始");
}

#[test]
fn タイトルにゴールドと最高到達階が出る() {
    use tetrogue::game::save::component::Profile;
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"GOLD 0".to_string()));
    assert!(shown.contains(&"最高到達 FLOOR 0".to_string()));
    // 保存データが変わると、タイトルに戻ったときの表示に反映される。
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(35).reach(4);
    go(&mut app, AppState::Battle);
    go(&mut app, AppState::Title);
    let shown = texts(&mut app);
    assert!(shown.contains(&"GOLD 35".to_string()));
    assert!(shown.contains(&"最高到達 FLOOR 4".to_string()));
}
