use crate::fixtures::{
    TempDir, battle_app, block_spawn, frame, go, health_of, is_defeated, kill_enemy, run_of,
    state_of, tap, title_app_with, win_and_skip,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::fs;
use tetrogue::game::board::component::Defeated;
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::message::{BattleWon, RunEnded};
use tetrogue::game::shared::schedule::AppState;

fn profile(app: &App) -> Profile {
    app.world().resource::<Profile>().clone()
}

/// 勝って、獲得画面で「取らない」を決め、次の階の戦闘に入る。
fn win(app: &mut App) {
    win_and_skip(app, 100);
}

/// 盤面の出現位置をふさいで、ブロックアウトで負ける。1回目の更新で判定し、2回目の更新で State が `RunEnd` に変わる。
fn lose(app: &mut App) {
    block_spawn(app);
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
    assert_eq!(run_of(&mut app).gold_earned(), 10);
}

#[test]
fn ボスの階は倍率でゴールドが増える() {
    let mut app = battle_app(10);
    win(&mut app);
    assert_eq!(profile(&app).gold(), 84);
    assert_eq!(run_of(&mut app).gold_earned(), 84);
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
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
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
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&mut app).gold_earned(), 0);
    win(&mut app);
    assert_eq!(profile(&app).gold(), 20);
    assert_eq!(run_of(&mut app).gold_earned(), 10);
}

#[test]
fn 勝つたびにファイルへ保存される() {
    let dir = TempDir::new();
    let mut app = title_app_with(Some(SaveStore::File(dir.save())));
    go(&mut app, AppState::Battle);
    win(&mut app);
    let saved: Profile = toml::from_str(&fs::read_to_string(dir.save()).unwrap()).unwrap();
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
    let dir = TempDir::new();
    fs::create_dir_all(dir.path()).unwrap();
    fs::write(dir.save(), "gold = 250\nbest_floor = 12").unwrap();
    let app = title_app_with(Some(SaveStore::File(dir.save())));
    assert_eq!(profile(&app).gold(), 250);
    assert_eq!(profile(&app).best_floor(), 12);
}

/// 通知が出た回数。
#[derive(Resource, Default)]
struct Counts {
    won: u32,
    ended: u32,
    /// `BattleWon` の observer が動いた時点で、プレイヤーが敗北していたか。
    defeated_when_won: bool,
}

fn counting_app() -> App {
    let mut app = battle_app(1);
    app.init_resource::<Counts>()
        .add_observer(
            |_: On<BattleWon>, mut counts: ResMut<Counts>, defeated: Query<(), With<Defeated>>| {
                counts.won += 1;
                counts.defeated_when_won = !defeated.is_empty();
            },
        )
        .add_observer(|_: On<RunEnded>, mut counts: ResMut<Counts>| counts.ended += 1);
    app
}

fn counts(app: &App) -> (u32, u32) {
    let counts = app.world().resource::<Counts>();
    (counts.won, counts.ended)
}

#[test]
fn 勝つと_勝ちの通知は1回だけ出る() {
    let mut app = counting_app();
    win(&mut app);
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert_eq!(counts(&app), (1, 0));
}

#[test]
fn 負けると_ラン終了の通知は1回だけ出る() {
    let mut app = counting_app();
    lose(&mut app);
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert_eq!(counts(&app), (0, 1));
}

#[test]
fn 勝ちと敗北が同じ更新なら_勝ちだけを通知する() {
    let mut app = counting_app();
    kill_enemy(&mut app, 100);
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    // 前提: 同じ更新で、敵は倒れ、プレイヤーは敗北し、通知は勝ちだけ。
    assert!(health_of(&mut app).is_dead());
    assert!(is_defeated(&mut app));
    assert_eq!(counts(&app), (1, 0));
    assert!(app.world().resource::<Counts>().defeated_when_won);
    (0..4).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert_eq!(counts(&app), (1, 0));
}
