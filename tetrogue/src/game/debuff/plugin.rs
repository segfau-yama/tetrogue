use super::system::debuff_select_system;
use super::view::debuff_view_system;
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// ボスのデバフの選出(`debuff_select_system`、`EnterSet::Build`)と表示(`debuff_view_system`、`EnterSet::Spawn`)を `OnEnter(Battle)` に登録する。
/// デバフの定義と効果は、効果のフォルダが持つ。ここは定義から選んで発動させ、名前と説明を表示するだけ(効果の型を知らない)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            (
                debuff_select_system.in_set(EnterSet::Build),
                debuff_view_system.in_set(EnterSet::Spawn),
            ),
        );
    }
}
