use crate::fixtures::{
    TempDir, count, frame, go, menu_items, profile_with_relics, tap, texts, title_app,
    title_app_with,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{HeadingText, IconBox, MenuItem, NoteText};
use tetrogue::game::title::component::PendingRelics;

fn icon_labels(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let Some(row) = world
        .query_filtered::<&ChildOf, With<IconBox>>()
        .iter(world)
        .next()
        .map(ChildOf::parent)
    else {
        return Vec::new();
    };
    let children = world.get::<Children>(row).unwrap().to_vec();
    children
        .into_iter()
        .filter(|&child| world.entity(child).contains::<IconBox>())
        .map(|icon| {
            world
                .get::<Children>(icon)
                .expect("アイコン枠は子を持つ")
                .iter()
                .find_map(|child| world.get::<Text>(child).map(|text| text.0.clone()))
                .expect("アイコン枠に文字がある")
        })
        .collect()
}

#[test]
fn タイトルとメニューの項目が出る() {
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"TETROGUE".to_string()));
    assert_eq!(count::<MenuItem>(&mut app), 4);
    let labels = menu_items(&mut app)
        .into_iter()
        .map(|(text, _)| text)
        .collect::<Vec<_>>();
    assert_eq!(labels, ["ラン開始", "ショップ", "設定", "終了"]);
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
    assert_eq!(selected(&mut app), [true, false, false, false]);
    tap(&mut app, KeyCode::ArrowDown);
    // 次の更新で、描画に反映される。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(selected(&mut app), [false, true, false, false]);
}

#[test]
fn タイトルに戻ると_メニューが作り直される() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    go(&mut app, AppState::RunEnd);
    assert_eq!(count::<MenuItem>(&mut app), 0);
    go(&mut app, AppState::Title);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<MenuItem>(&mut app), 4);
    // 選択は、先頭から。
    assert_eq!(menu_items(&mut app)[0], ("ラン開始".to_string(), true));
}

#[test]
fn タイトルにゴールドと最高到達階が出る() {
    let mut app = title_app();
    let shown = texts(&mut app);
    assert!(shown.contains(&"GOLD 0".to_string()));
    assert!(shown.contains(&"最高到達 FLOOR 0".to_string()));
    assert_eq!(count::<HeadingText>(&mut app), 1);
    assert_eq!(count::<NoteText>(&mut app), 1);
    // 保存データが変わると、タイトルに戻ったときの表示に反映される。
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(35).reach(4);
    go(&mut app, AppState::Battle);
    go(&mut app, AppState::Title);
    let shown = texts(&mut app);
    assert!(shown.contains(&"GOLD 35".to_string()));
    assert!(shown.contains(&"最高到達 FLOOR 4".to_string()));
}

#[test]
fn 永続レリックがないときは_左下の行が空でアイコン枠が出ない() {
    let mut app = title_app();
    assert_eq!(count::<PendingRelics>(&mut app), 0);
    assert_eq!(count::<IconBox>(&mut app), 0);
    assert!(!texts(&mut app).contains(&"所持している永続レリック".to_string()));
}

#[test]
fn 永続レリックがあるときは_初回起動直後の更新でアイコン枠が名前順に出る() {
    let dir = TempDir::new();
    let store = SaveStore::File(dir.save());
    let profile = profile_with_relics(&[
        ("srs", 1),
        ("next", 3),
        ("lock_down", 9),
        ("hold", 0),
        ("unknown_relic", 2),
    ]);
    store.save(&profile);

    // 初回起動直後の1回の更新で、定義が作られたあとの `Update` まで通り、永続レリックが反映される。
    let mut app = title_app_with(Some(store));
    assert_eq!(count::<PendingRelics>(&mut app), 0);
    assert!(texts(&mut app).contains(&"所持している永続レリック".to_string()));
    assert_eq!(count::<IconBox>(&mut app), 3);
    // 保存名(`lock_down`、`next`、`srs`)の順。重ねられるものは上限までの数つき、0 個と知らない名前は無視。
    assert_eq!(icon_labels(&mut app), ["LD×5", "NEXT×3", "SRS"]);
}
