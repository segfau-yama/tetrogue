use super::style::BACKGROUND;
use super::systems::{
    background_setup_system, board_system, camera_setup_system, fade_system, field_setup_system,
    flash_system, game_over_system, ghost_setup_system, ghost_system, hud_setup_system,
    lifetime_system, line_system, mino_system, panel_setup_system, particle_system, result_system,
    scale_system, score_system, shake_system, smooth_system, spawn_system, stats_setup_system,
    stats_system, stats_text_system, textures_setup_system, trail_system, trauma_system,
    ui_scale_system, velocity_system,
};
use crate::adapter_bevy::core;
use bevy::prelude::*;

/// `core::Plugin` に、起動時の作成(画像、カメラ、背景、盤面、枠、HUD、統計、ゴースト)、状態の反映、演出の生成、動きの system を加える。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(core::Plugin)
            .init_resource::<UiScale>()
            .insert_resource(ClearColor(BACKGROUND))
            // 起動時の組み立て。作るものごとの system。
            .add_systems(
                Startup,
                (
                    // 画像のハンドルを先に作る(後の system が使う)。
                    textures_setup_system,
                    (
                        camera_setup_system,
                        background_setup_system,
                        field_setup_system,
                        panel_setup_system,
                        hud_setup_system,
                        stats_setup_system,
                        ghost_setup_system,
                    ),
                )
                    .chain(),
            )
            .configure_sets(
                Update,
                (Set::Sync, Set::Effect, Set::Animate)
                    .chain()
                    .after(core::Set::Refill),
            )
            .add_systems(
                Update,
                (
                    ui_scale_system,
                    board_system,
                    (spawn_system, mino_system).chain(),
                    score_system,
                    stats_text_system,
                    game_over_system,
                    ghost_system,
                )
                    .in_set(Set::Sync),
            )
            .add_systems(
                Update,
                (
                    flash_system,
                    line_system,
                    particle_system,
                    shake_system,
                    result_system,
                    trail_system,
                    stats_system,
                )
                    .in_set(Set::Effect),
            )
            .add_systems(
                Update,
                (
                    smooth_system,
                    trauma_system,
                    // 動かす → 大きさ・不透明度を寿命に合わせる → 寿命を進めて消す。
                    (velocity_system, scale_system, fade_system, lifetime_system).chain(),
                )
                    .in_set(Set::Animate),
            );
    }
}

/// GUI の Update の実行順。`core::Set::Refill` のあとに、上から順に実行する。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    /// 状態(`Board`・`Mino`・`ScoreBoard`・`GameOver`)を、画面の Entity に反映する。ゴーストも更新する。
    Sync,
    /// `Locked` と、ミノの目標の変化から、演出の Entity を作る。
    Effect,
    /// 目標への移動、画面の揺れ、速度・大きさ・不透明度・寿命を進める。
    Animate,
}
