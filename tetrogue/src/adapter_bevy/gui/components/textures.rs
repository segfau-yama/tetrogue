use bevy::prelude::*;

/// 画像のハンドル。`textures_setup_system` が `AssetServer` で読み込む。
/// `AssetServer` がないとき(`MinimalPlugins` のテストなど)は、既定のハンドルのまま。
#[derive(Resource, Clone, Debug, Default)]
pub struct Textures {
    block: Handle<Image>,
    background: Handle<Image>,
}

impl Textures {
    pub fn new(block: Handle<Image>, background: Handle<Image>) -> Self {
        Self { block, background }
    }

    /// ブロックの画像。色は `Sprite` の色の乗算で付ける。
    pub fn block(&self) -> &Handle<Image> {
        &self.block
    }

    /// 背景の画像。
    pub fn background(&self) -> &Handle<Image> {
        &self.background
    }
}
