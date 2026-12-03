use crate::game::core::models::mino::Index;
use bevy::prelude::*;

/// 敗北した(ブロックアウト、ロックアウト)プレイヤーに付ける。
/// services の `GameOver`(判定の型)と区別するため、`Defeated` と名づける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defeated;

/// 盤面の1マス。起動時に、見える行ぶんを作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    index: Index,
}

impl Cell {
    pub fn new(index: Index) -> Self {
        Self { index }
    }

    /// 盤面上の座標(隠し行を含む行番号)。
    pub fn index(&self) -> Index {
        self.index
    }
}

/// 敗北の覆い(UI)。`Defeated` があるときだけ表示する。
#[derive(Component)]
pub struct DefeatedCover;

/// 敵の領域の枠。いまは枠だけ(段階4で `enemy/` に移す)。
#[derive(Component)]
pub struct EnemyPanel;

/// 画像のハンドル。`textures_setup_system` が `AssetServer` で読み込む。盤面、ミノ、Next の描画が使う。
/// `AssetServer` がないとき(`MinimalPlugins` のテストなど)は、既定のハンドルのまま。
#[derive(Resource, Clone, Debug, Default)]
pub struct Textures {
    block: Handle<Image>,
}

impl Textures {
    pub fn new(block: Handle<Image>) -> Self {
        Self { block }
    }

    /// ブロックの画像。色は `Sprite` の色の乗算で付ける。
    pub fn block(&self) -> &Handle<Image> {
        &self.block
    }
}
