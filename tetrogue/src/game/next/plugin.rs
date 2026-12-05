use super::system::{
    debuff_define_system, next_count_system, refill_system, relic_define_system, rule_setup_system,
    spawn_system,
};
use super::view::{next_setup_system, next_system, panel_system};
use crate::game::core::services::supply::random::RandomSupply;
use crate::game::core::services::supply::seven_bag::SevenBagSupply;
use crate::game::mino::view::mino_spawn_system;
use crate::game::next::component::SevenBag;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use crate::game::shared::system::flag_system;
use bevy::prelude::*;

/// レリックの定義(Next の表示、7種1巡。`Startup`)とデバフの定義(Next 隠し。`Startup`)と、戦闘の開始時(`EnterSet::Build`)の、レリックからの `SevenBag` の印の付け外しと `NextCount` の作り直しと、
/// プレイヤーへの `NextCount` の基準値の追加(`Player` の追加を見る)と、固定のあとの Next の補充と、次のミノの出現(`Set::Next`)。補充してから出す。補充の順番の規則は `SevenBag` の有無で2回登録したうちの合うほうが動き、出現(`spawn_system`)は規則によらないため1回だけ登録する。
/// NEXT の枠の Entity(`NextPanel`)の作成(`OnEnter(Battle)` の `EnterSet::Spawn`)と、枠と Next のミノの描画(`Set::Render`)も登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(Startup, (relic_define_system, debuff_define_system))
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    (flag_system::<SevenBag>, next_count_system).in_set(EnterSet::Build),
                    next_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        refill_system::<SevenBagSupply, With<SevenBag>>,
                        refill_system::<RandomSupply, Without<SevenBag>>,
                        spawn_system,
                    )
                        .chain()
                        .in_set(Set::Next),
                    (panel_system, next_system.after(mino_spawn_system)).in_set(Set::Render),
                ),
            );
    }
}
