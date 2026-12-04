use crate::game::run::component::Relics;
use crate::game::save::component::Profile;
use crate::game::shared::config::{ControlConfig, RelicConfig};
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

/// ランの最初の戦闘(`EnterSet::Run`)で、ラン中の持ち物(`Relics`)を、永続のレリック(`Profile`)から作り直す。
/// 前のランで取ったものを消し、永続のレリックを、上限で切って入れる。
pub fn relics_setup_system(
    mut commands: Commands,
    profile: Res<Profile>,
    config: Res<RelicConfig>,
) {
    commands.insert_resource(Relics::permanent(&profile, &config));
}
