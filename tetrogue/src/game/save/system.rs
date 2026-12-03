use super::component::Profile;
use super::store::SaveStore;
use crate::game::shared::message::{BattleWon, RunEnded};
use bevy::log::warn;
use bevy::prelude::*;

/// 保存データを書く。失敗しても、警告を出すだけでゲームは続ける。
fn save(store: &SaveStore, profile: &Profile) {
    if let Err(error) = store.write(profile) {
        warn!("セーブを書けない: {error}");
    }
}

/// 戦闘に勝ったとき(`BattleWon`)、ゴールドを足し、到達した階を記録して、保存する。勝つたびに保存するので、ランの途中で閉じても残る。
pub fn battle_won_system(won: On<BattleWon>, mut profile: ResMut<Profile>, store: Res<SaveStore>) {
    *profile = profile.clone().earn(won.gold).reach(won.reached_floor);
    save(&store, &profile);
}

/// ランが終わったとき(`RunEnded`)、負けた階を記録して、保存する。
pub fn run_ended_system(ended: On<RunEnded>, mut profile: ResMut<Profile>, store: Res<SaveStore>) {
    *profile = profile.clone().reach(ended.floor);
    save(&store, &profile);
}
