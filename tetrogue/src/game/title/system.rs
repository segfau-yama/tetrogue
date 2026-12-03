use crate::game::run::component::Run;
use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::AppState;
use crate::game::title::component::{Choice, Menu};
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

/// 上下のキーで項目を選び、決定キーで実行する。上のキーが先に効く。
/// 「ラン開始」は、新しい `Run` を入れて戦闘へ進む。「終了」はアプリを終了する。
pub fn menu_system(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut menu: Single<&mut Menu>,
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
        match menu.selected() {
            Choice::Start => {
                commands.insert_resource(Run::default());
                next.set(AppState::Battle);
            }
            Choice::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}
