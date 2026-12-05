use crate::game::shared::config::ControlConfig;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::AppState;
use crate::game::title::component::{Quit, Settings, Shop, Start};
use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 終了キーが押されたら、アプリを終了する。どの State でも動く。
pub fn quit_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.any_just_pressed(control.quit.iter().copied()) {
        exit.write(AppExit::Success);
    }
}

/// 項目が決定されたら(`MenuChosen`)、その項目の印(`Start`・`Shop`・`Settings`・`Quit`)の動作を行う。選択と決定を見るのは `menu_input_system`。
/// 「ラン開始」は戦闘へ進む(ランの最初の戦闘で、`run` がプレイヤーと新しい `Run` を作る)。「ショップ」はショップを開く。「設定」は設定画面を開く。「終了」はアプリを終了する。
pub fn menu_system(
    mut chosen: MessageReader<MenuChosen>,
    starts: Query<(), With<Start>>,
    shops: Query<(), With<Shop>>,
    settings: Query<(), With<Settings>>,
    quits: Query<(), With<Quit>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    for MenuChosen(item) in chosen.read() {
        if starts.contains(*item) {
            next.set(AppState::Battle);
        }
        if shops.contains(*item) {
            next.set(AppState::Shop);
        }
        if settings.contains(*item) {
            next.set(AppState::Settings);
        }
        if quits.contains(*item) {
            exit.write(AppExit::Success);
        }
    }
}
