use super::component::Profile;
use super::store::SaveStore;
use crate::game::shared::message::{BattleWon, RunEnded};
use bevy::prelude::*;

/// 戦闘に勝ったとき(`BattleWon`)、ゴールドを足し、到達した階を記録して、保存する。勝つたびに保存するので、ランの途中で閉じても残る。
pub fn battle_won_system(won: On<BattleWon>, mut profile: ResMut<Profile>, store: Res<SaveStore>) {
    *profile = profile.clone().earn(won.gold).reach(won.reached_floor);
    store.save(&profile);
}

/// ランが終わったとき(`RunEnded`)、負けた階を記録して、保存する。
pub fn run_ended_system(ended: On<RunEnded>, mut profile: ResMut<Profile>, store: Res<SaveStore>) {
    *profile = profile.clone().reach(ended.floor);
    store.save(&profile);
}
