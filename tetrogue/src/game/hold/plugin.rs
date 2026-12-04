use super::system::{hold_system, rule_setup_system, unlock_system};
use super::view::{hold_mino_system, hold_setup_system};
use crate::game::mino::system::lock_system;
use crate::game::mino::view::mino_spawn_system;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへの `HoldEnabled` の追加(`Player` の追加を見る)と、ホールドの操作(`Set::Lock` の中で `lock_system` のあと)、固定のあとのロック解除(`Set::Next`)。
/// HOLD の枠の Entity(`HoldPanel`)の作成(`OnEnter(Battle)` の `EnterSet::Spawn`。`HoldEnabled` が真のときだけ)と、ホールド中のミノの描画(`Set::Render`)も登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                hold_setup_system.in_set(EnterSet::Spawn),
            )
            .add_systems(
                Update,
                (
                    hold_system.after(lock_system).in_set(Set::Lock),
                    unlock_system.in_set(Set::Next),
                    hold_mino_system
                        .after(mino_spawn_system)
                        .in_set(Set::Render),
                ),
            );
    }
}
