use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::AppState;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// ラン終了画面で、決定キーが押されたら、タイトルへ戻る。
pub fn run_end_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.any_just_pressed(control.menu_confirm.iter().copied()) {
        next.set(AppState::Title);
    }
}
