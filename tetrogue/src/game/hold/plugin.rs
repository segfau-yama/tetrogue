use super::component::{BlockHold, Hold};
use super::system::{
    card_define_system, debuff_define_system, hold_system, relic_define_system, unlock_system,
};
use super::view::{hold_mino_system, hold_setup_system};
use crate::game::mino::system::lock_system;
use crate::game::mino::view::mino_spawn_system;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use crate::game::shared::system::flag_system;
use bevy::prelude::*;

/// レリックの定義(Hold。`Startup`)、デバフの定義(Hold 禁止。`Startup`)、代償つきカードの定義(Hold 禁止の代償。`Startup`)と、
/// 戦闘の開始時(`EnterSet::Build`)の、レリック・カードからの `Hold`・`BlockHold` の印の付け外しと、
/// ホールドの操作(`Set::Lock` の中で `lock_system` のあと)、固定のあとのロック解除(`Set::Next`)。
/// HOLD の枠の Entity(`HoldPanel`)の作成(`OnEnter(Battle)` の `EnterSet::Spawn`。`Hold` があり `BlockHold` が有効でないときだけ)と、ホールド中のミノの描画(`Set::Render`)も登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                relic_define_system,
                debuff_define_system,
                card_define_system,
            ),
        )
        .add_systems(
            OnEnter(AppState::Battle),
            (
                (flag_system::<Hold>, flag_system::<BlockHold>).in_set(EnterSet::Build),
                hold_setup_system.in_set(EnterSet::Spawn),
            ),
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
