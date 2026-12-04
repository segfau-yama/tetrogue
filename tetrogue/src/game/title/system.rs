use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Menu;
use crate::game::title::component::{Quit, Start};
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

/// 決定キーで、選んでいる項目の印(`Start`・`Quit`)の動作を行う。選択を動かすのは `menu_input_system`。
/// 「ラン開始」は、戦闘へ進む(ランの最初の戦闘で、`run` がプレイヤーと新しい `Run` を作る)。「終了」はアプリを終了する。
pub fn menu_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    menu: Single<(&Menu, &Children)>,
    starts: Query<(), With<Start>>,
    quits: Query<(), With<Quit>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if !keys.any_just_pressed(control.menu_confirm.iter().copied()) {
        return;
    }
    let (menu, children) = *menu;
    let Some(chosen) = menu.chosen(children) else {
        return;
    };
    if starts.contains(chosen) {
        next.set(AppState::Battle);
    }
    if quits.contains(chosen) {
        exit.write(AppExit::Success);
    }
}
