use crate::fixtures::{battle_app, frame, kill_enemy, run_of, state_of, tap, title_app_with};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::fs;
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::schedule::AppState;

fn profile(app: &App) -> Profile {
    app.world().resource::<Profile>().clone()
}

fn win(app: &mut App) {
    kill_enemy(app, 100);
    frame(app, 16, &[], &[]);
    frame(app, 16, &[], &[]);
}

/// 盤面の出現位置をふさいで、ブロックアウトで負ける。
fn lose(app: &mut App) {
    crate::fixtures::block_spawn(app);
    frame(app, 16, &[], &[]);
    frame(app, 16, &[], &[]);
}

#[test]
fn 勝つとゴールドと到達した階が保存データに入り_ランにも数える() {
    let mut app = battle_app(1);
    win(&mut app);
    // 1階の敵は 10 ゴールド。
    assert_eq!(profile(&app).gold(), 10);
    assert_eq!(profile(&app).best_floor(), 2);
    assert_eq!(run_of(&app).gold_earned(), 10);
}

#[test]
fn ボスの階は倍率でゴールドが増える() {
    let mut app = battle_app(10);
    win(&mut app);
    assert_eq!(profile(&app).gold(), 84);
    assert_eq!(run_of(&app).gold_earned(), 84);
}

#[test]
fn 負けてもゴールドは残り_最高到達階が更新される() {
    let mut app = battle_app(1);
    win(&mut app);
    lose(&mut app);
    assert_eq!(state_of(&app), AppState::RunEnd);
    assert_eq!(profile(&app).gold(), 10);
    assert_eq!(profile(&app).best_floor(), 2);
}

#[test]
fn 最高到達階は下がらない() {
    let mut app = battle_app(5);
    lose(&mut app);
    assert_eq!(profile(&app).best_floor(), 5);
    // 新しいランを1階から始めて負けても、下がらない。
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    lose(&mut app);
    assert_eq!(profile(&app).best_floor(), 5);
}

#[test]
fn 二回目のランでも_ゴールドは累積し_ランの獲得は数え直す() {
    let mut app = battle_app(1);
    win(&mut app);
    lose(&mut app);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&app).gold_earned(), 0);
    win(&mut app);
    assert_eq!(profile(&app).gold(), 20);
    assert_eq!(run_of(&app).gold_earned(), 10);
}

#[test]
fn 勝つたびにファイルへ保存される() {
    let dir = std::env::temp_dir().join(format!("tetrogue-test-system-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("save.toml");
    let mut app = title_app_with(Some(SaveStore::File(path.clone())));
    crate::fixtures::go(&mut app, AppState::Battle);
    win(&mut app);
    let saved: Profile = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(saved.gold(), 10);
    assert_eq!(saved.best_floor(), 2);
}

#[test]
fn 保存先がなければ_保存しないで動く() {
    let app = title_app_with(None);
    assert_eq!(*app.world().resource::<SaveStore>(), SaveStore::Memory);
}

#[test]
fn 保存済みの値から始まる() {
    let dir = std::env::temp_dir().join(format!("tetrogue-test-load-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("save.toml"), "gold = 250\nbest_floor = 12").unwrap();
    let app = title_app_with(Some(SaveStore::File(dir.join("save.toml"))));
    let loaded = profile(&app);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(loaded.gold(), 250);
    assert_eq!(loaded.best_floor(), 12);
}
