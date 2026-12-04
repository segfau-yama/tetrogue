use crate::fixtures::{count, frame, go, menu_items, tap, texts, title_app};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::MenuItem;

#[test]
fn タイトルとメニューの項目が出る() {
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"TETROGUE".to_string()));
    assert_eq!(count::<MenuItem>(&mut app), 3);
    let labels = menu_items(&mut app)
        .into_iter()
        .map(|(text, _)| text)
        .collect::<Vec<_>>();
    assert_eq!(labels, ["ラン開始", "ショップ", "終了"]);
}

#[test]
fn 選んでいる項目だけ明るい枠になる() {
    let selected = |app: &mut App| {
        menu_items(app)
            .into_iter()
            .map(|(_, selected)| selected)
            .collect::<Vec<_>>()
    };
    let mut app = title_app();
    assert_eq!(selected(&mut app), [true, false, false]);
    tap(&mut app, KeyCode::ArrowDown);
    // 次の更新で、描画に反映される。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(selected(&mut app), [false, true, false]);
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
    assert_eq!(menu_items(&mut app)[0], ("ラン開始".to_string(), true));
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
