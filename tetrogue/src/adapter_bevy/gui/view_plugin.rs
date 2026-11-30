use super::effects::FrameMaterial;
use super::plugin::GuiSet;
use super::systems::{
    game_over_view_system, hold_view_system, locked_view_system, mino_view_system,
    next_view_system, setup_text_view_system, setup_view_system, stats_view_system,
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
                    locked_view_system,
                    mino_view_system,
                    hold_view_system,
                    next_view_system,
                    game_over_view_system,
                    stats_view_system,
                )
                    .in_set(GuiSet::Output),
            );
    }
}

/// ブロックの画像を読み込む。描画の system より前に1回だけ動かす。
fn load_block_images(mut blocks: ResMut<BlockImages>, asset_server: Res<AssetServer>) {
    blocks.block = asset_server.load("gui/block.png");
}
