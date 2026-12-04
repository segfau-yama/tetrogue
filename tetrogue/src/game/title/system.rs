use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem};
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

/// 上下のキーで項目を選び、決定キーで、選んでいる項目の印(`Start`・`Quit`)の動作を行う。上のキーが先に効く。
/// 「ラン開始」は、戦闘へ進む(ランの最初の戦闘で、`run` がプレイヤーと新しい `Run` を作る)。「終了」はアプリを終了する。
pub fn menu_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut menu: Single<&mut Menu>,
    starts: Query<&MenuItem, With<Start>>,
    quits: Query<&MenuItem, With<Quit>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    if pressed(&control.menu_up) {
        let moved = menu.up();
        menu.set_if_neq(moved);
    } else if pressed(&control.menu_down) {
        let moved = menu.down();
        menu.set_if_neq(moved);
    }
    if pressed(&control.menu_confirm) {
        if starts.iter().any(|item| menu.selects(item)) {
            next.set(AppState::Battle);
        }
        if quits.iter().any(|item| menu.selects(item)) {
            exit.write(AppExit::Success);
        }
    }
}
