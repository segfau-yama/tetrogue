use super::store::SaveStore;
use super::system::{battle_won_system, run_ended_system};
use bevy::prelude::*;

/// 保存データ(`Profile`)の読み込みと、保存(`BattleWon`・`RunEnded` を見る observer)。
/// build のときに、`SaveStore` から `Profile` を読んで Resource にする(画面が読む前に済ませる)。
/// `SaveStore` が入っていなければ `Memory`(保存しない)にする。本物の保存先は `main.rs` が先に入れる。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        let store = app
            .world()
            .get_resource::<SaveStore>()
            .cloned()
            .unwrap_or(SaveStore::Memory);
        let (profile, store) = store.load();
        app.insert_resource(store)
            .insert_resource(profile)
            .add_observer(battle_won_system)
            .add_observer(run_ended_system);
    }
}
