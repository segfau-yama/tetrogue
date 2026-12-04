use crate::fixtures::{
    TempDir, battle_app, block_spawn, count, frame, go, leave_shop, relics_of, state_of, tap,
    title_app, title_app_with,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::fs;
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::component::Player;
use tetrogue::game::shared::message::MenuChosen;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

/// 並びは保存名の順: color, ghost, hold, lock_down, next, seven_bag, srs、そのあとに「もどる」。
const COLOR: usize = 0;
const NEXT: usize = 4;
const SRS: usize = 6;

fn profile(app: &App) -> Profile {
    app.world().resource::<Profile>().clone()
}

fn set_gold(app: &mut App, gold: u64) {
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(gold);
}

/// 保存先つきで、ゴールド `gold` を持ってショップを開いた状態。
fn shop_app(gold: u64) -> (App, TempDir) {
    let dir = TempDir::new();
    let mut app = title_app_with(Some(SaveStore::File(dir.save())));
    set_gold(&mut app, gold);
    go(&mut app, AppState::Shop);
    frame(&mut app, 16, &[], &[]);
    (app, dir)
}

fn selected(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Menu>().single(world).unwrap().selected()
}

/// 先頭から `index` 番目の項目を選ぶ。
fn select(app: &mut App, index: usize) {
    for _ in 0..index {
        tap(app, KeyCode::ArrowDown);
    }
}

/// 選んでいる項目を決定する(離したあとで、次の決定もできる)。
fn confirm(app: &mut App) {
    tap(app, KeyCode::Enter);
}

fn saved(dir: &TempDir) -> Option<Profile> {
    fs::read_to_string(dir.save())
        .ok()
        .map(|text| toml::from_str(&text).unwrap())
}

#[test]
fn 買うと_ゴールドが減り_数が増えて_保存される() {
    let (mut app, dir) = shop_app(500);
    select(&mut app, SRS);
    confirm(&mut app);
    assert_eq!((profile(&app).gold(), profile(&app).relic("srs")), (200, 1));
    let file = saved(&dir).expect("保存された");
    assert_eq!((file.gold(), file.relic("srs")), (200, 1));
}

#[test]
fn ゴールドが足りないと_何も変わらず_保存もされない() {
    let (mut app, dir) = shop_app(299);
    select(&mut app, SRS);
    confirm(&mut app);
    assert_eq!(profile(&app), Profile::default().earn(299));
    assert_eq!(saved(&dir), None);
}

#[test]
fn 売り切れは_ゴールドがあっても何も変わらない() {
    let (mut app, dir) = shop_app(1000);
    select(&mut app, COLOR);
    confirm(&mut app);
    assert_eq!(profile(&app).relic("color"), 1);
    let after_first = profile(&app);
    confirm(&mut app);
    assert_eq!(profile(&app), after_first);
    assert_eq!(saved(&dir), Some(after_first));
}

#[test]
fn 重ねられるレリックの値段は_持っている数に比例して上がる() {
    let (mut app, _dir) = shop_app(1000);
    select(&mut app, NEXT);
    // 基準 100 G: 100、200、300。
    for (bought, gold) in [(1, 900), (2, 700), (3, 400)] {
        confirm(&mut app);
        assert_eq!(profile(&app).relic("next"), bought);
        assert_eq!(profile(&app).gold(), gold);
    }
}

#[test]
fn 買ったあとも_選んでいる位置は変わらない() {
    let (mut app, _dir) = shop_app(500);
    select(&mut app, SRS);
    confirm(&mut app);
    assert_eq!(selected(&mut app), SRS);
    confirm(&mut app);
    assert_eq!(selected(&mut app), SRS);
}

#[test]
fn もどるを決定すると_タイトルへ戻る() {
    let (mut app, _dir) = shop_app(0);
    leave_shop(&mut app);
    assert_eq!(state_of(&app), AppState::Title);
}

#[test]
fn ほかの項目の古い通知は_無視される() {
    let (mut app, dir) = shop_app(500);
    // タイトルの項目などの、`Buy` でも `Leave` でもない Entity の通知。
    let stale = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(MenuChosen(stale));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
    assert_eq!(profile(&app), Profile::default().earn(500));
    assert_eq!(saved(&dir), None);
    // 消えた項目の通知も、壊れない。
    let gone = app.world_mut().spawn(MenuItem::new("x")).id();
    app.world_mut().despawn(gone);
    app.world_mut().write_message(MenuChosen(gone));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
}

#[test]
fn ラン終了から_ショップを通って_タイトルへ戻る() {
    let mut app = battle_app(1);
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
    assert_eq!(count::<Player>(&mut app), 0);
    // ショップの項目は、レリックの数 + 「もどる」。
    assert_eq!(count::<MenuItem>(&mut app), 8);
    leave_shop(&mut app);
    assert_eq!(state_of(&app), AppState::Title);
    assert_eq!(count::<MenuItem>(&mut app), 3);
}

#[test]
fn タイトルから_ショップを通って_タイトルへ戻る() {
    let mut app = title_app();
    set_gold(&mut app, 1000);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
    leave_shop(&mut app);
    assert_eq!(state_of(&app), AppState::Title);
    // タイトルでショップを決定した通知が残っていても、ショップの項目を買わない。
    assert_eq!(profile(&app), Profile::default().earn(1000));
}

#[test]
fn 買ったレリックは_次のランで戻る() {
    let (mut app, _dir) = shop_app(500);
    select(&mut app, SRS);
    confirm(&mut app);
    // 「もどる」は、SRS の次(最後)の項目。
    select(&mut app, 1);
    confirm(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
    // ラン開始。
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(relics_of(&mut app).get("srs"), Some(&1));
}
