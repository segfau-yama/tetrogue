use super::system::{defeat_system, player_spawn_system, reset_system, rule_setup_system};
use super::view::{board_setup_system, board_system, defeated_setup_system, defeated_system};
use crate::game::board::component::Textures;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// 画像(`Textures`。`AssetServer` と `Assets<Image>` が必要)の用意と、プレイヤーへの `BoardSize` の追加(`Player` の追加を見る)。
/// 戦闘の開始時(`OnEnter(Battle)`)に、プレイヤーの Entity の作成(ランの最初だけ。`EnterSet::Run`)、盤面と得点板の入れ直し(`EnterSet::Player`)、盤面の描画の Entity の作成(`EnterSet::View`)を行う。
/// 出たミノが置けるかの確認は、ミノが出た直後(`Set::SpawnCheck`)、ホールドのあと(`Set::HoldCheck`)、操作のあと(`Set::OperateCheck`)、固定と出現のあと(`Set::FallCheck`)に行う。
/// 盤面と敗北の描画は `Set::Render`。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Textures>()
            .add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    player_spawn_system.in_set(EnterSet::Run),
                    reset_system.in_set(EnterSet::Player),
                    (board_setup_system, defeated_setup_system).in_set(EnterSet::View),
                ),
            )
            .add_systems(
                Update,
                (
                    defeat_system.in_set(Set::SpawnCheck),
                    defeat_system.in_set(Set::HoldCheck),
                    defeat_system.in_set(Set::OperateCheck),
                    defeat_system.in_set(Set::FallCheck),
                    (board_system, defeated_system).in_set(Set::Render),
                ),
            );
    }
}
