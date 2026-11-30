use super::effects::FrameMaterial;
use super::plugin::GuiSet;
use super::systems::{
    board_shake_system, clear_text_animate_system, effect_animate_system, game_over_view_system,
    hold_view_system, lock_effect_system, locked_view_system, mino_view_system, next_view_system,
    perfect_clear_animate_system, ren_view_system, result_text_animate_system, score_view_system,
    setup_text_view_system, setup_view_system, slide_view_system, stats_view_system,
};
use super::view::{BlockImages, base_color};
use bevy::prelude::*;
use bevy::sprite_render::Material2dPlugin;

/// ゲームの状態を読んで描画する。状態は変えない。`GuiPlugin` と一緒に追加する。
/// 描画の system は `GuiSet::Output` に置く。
pub struct GuiViewPlugin;

impl Plugin for GuiViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<FrameMaterial>::default())
            .add_systems(PreStartup, load_block_images)
            .init_resource::<BlockImages>()
            .insert_resource(ClearColor(base_color()))
            .add_systems(Startup, (setup_view_system, setup_text_view_system))
            .add_systems(
                Update,
                (
                    // 描き直し、滑り、演出の受け取り、揺れ、演出の進行の順。演出の受け取りは滑りの判別のあと。
                    (
                        locked_view_system,
                        mino_view_system,
                        slide_view_system,
                        lock_effect_system,
                        board_shake_system,
                        effect_animate_system,
                        clear_text_animate_system,
                        result_text_animate_system,
                        perfect_clear_animate_system,
                        ren_view_system,
                    )
                        .chain(),
                    hold_view_system,
                    next_view_system,
                    game_over_view_system,
                    stats_view_system,
                    score_view_system,
                )
                    .in_set(GuiSet::Output),
            );
    }
}

/// ブロックの画像を読み込む。描画の system より前に1回だけ動かす。
fn load_block_images(mut blocks: ResMut<BlockImages>, asset_server: Res<AssetServer>) {
    blocks.block = asset_server.load("gui/block.png");
}
