use super::system::{refill_system, rule_setup_system, spawn_system};
use super::view::{next_setup_system, next_system, panel_system};
use crate::game::mino::view::mino_spawn_system;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへの `NextVisible` の追加(`Player` の追加を見る)と、固定のあとの Next の補充と、次のミノの出現(`Set::Next`)。補充してから出す。
/// NEXT の枠の Entity(`NextPanel`)の作成(`OnEnter(Battle)` の `EnterSet::Spawn`)と、枠と Next のミノの描画(`Set::Render`)も登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                next_setup_system.in_set(EnterSet::Spawn),
            )
            .add_systems(
                Update,
                (
                    (refill_system, spawn_system).chain().in_set(Set::Next),
                    (panel_system, next_system.after(mino_spawn_system)).in_set(Set::Render),
                ),
            );
    }
}
