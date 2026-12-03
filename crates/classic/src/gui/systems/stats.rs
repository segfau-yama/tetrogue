//! 統計を数える。`Locked` で置いたミノを数え、`Time` で経過時間を進める。ゲームオーバー後は時間を止める。
use crate::core::components::GameOver;
use crate::core::events::Locked;
use crate::gui::components::Stats;
use bevy::prelude::*;

pub fn stats_system(
    time: Res<Time>,
    mut locked: MessageReader<Locked>,
    game_over: Query<(), With<GameOver>>,
    mut stats: Single<&mut Stats>,
) {
    for _ in locked.read() {
        stats.place();
    }
    if game_over.is_empty() {
        stats.tick(time.delta());
    }
}
