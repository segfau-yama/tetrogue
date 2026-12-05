use super::system::{
    card_define_system, debuff_define_system, defeat_system, relic_define_system,
    rule_setup_system, start_lines_system,
};
use super::view::{board_system, defeated_system, field_setup_system};
use crate::game::board::component::{Colored, Textures};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use crate::game::shared::system::flag_system;
use bevy::prelude::*;

/// 画像(`Textures`。`AssetServer` と `Assets<Image>` が必要)の用意と、プレイヤーへの `BoardSize`・`StartLines` の追加(`Player` の追加を見る)。
/// レリックの定義(ミノの色。`Startup`)、デバフの定義(盤面隠し。`Startup`)、代償つきカードの定義(開始時ラインの代償。`Startup`)と、
/// 戦闘の開始時(`EnterSet::Build`)の、レリックからの `Colored` の印の付け外しと、カードからの `StartLines` の作り直しも行う。
/// 戦闘の開始時(`OnEnter(Battle)`)に、盤面の Entity(`Field`。`Board` と見た目)を作る(`EnterSet::Spawn`)。
/// 出たミノが置けるかの確認は、ミノが出た直後(`Set::SpawnCheck`)、操作のあと(`Set::OperateCheck`)、固定・ホールド・出現のあと(`Set::FallCheck`)に行う。
/// 盤面と敗北の描画は `Set::Render`。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Textures>()
            .add_observer(rule_setup_system)
            .add_systems(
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
                    (flag_system::<Colored>, start_lines_system).in_set(EnterSet::Build),
                    field_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(
                Update,
                (
                    defeat_system.in_set(Set::SpawnCheck),
                    defeat_system.in_set(Set::OperateCheck),
                    defeat_system.in_set(Set::FallCheck),
                    (board_system, defeated_system).in_set(Set::Render),
                ),
            );
    }
}
