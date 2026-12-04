use crate::game::run::component::{Life, Run, START_LIFE};
use crate::game::shared::component::Player;
use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::{AppState, InRun};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// プレイヤーの Entity を作る(`OnEnter(Battle)`)。ランの最初の戦闘でだけ作り、あとの戦闘では、あるものを使う。持つのは `Player` と、新しい `Run`、ラン開始時の `Life`(`START_LIFE`)。
/// ランが終わる(`InRun` を出る)と消える。ルールの値の基準値と永続のレリックは、`Player` の追加を見て、各関心事が付ける。
pub fn player_spawn_system(mut commands: Commands) {
    commands.spawn((
        Player,
        Run::default(),
        Life::new(START_LIFE),
        DespawnOnExit(InRun),
    ));
}

/// ラン終了画面で、決定キーが押されたら、ショップへ進む(ラン中でなくなるので、`Player` が消える)。
pub fn run_end_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.any_just_pressed(control.menu_confirm.iter().copied()) {
        next.set(AppState::Shop);
    }
}
