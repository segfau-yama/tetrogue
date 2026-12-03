use crate::adapter_bevy::cui_old::legacy::models::mino::MinoKind;
use bevy::prelude::Resource;
use serde::Deserialize;

/// 盤面と進行の設定。
#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardConfig {
    pub width: usize,
    pub visible_rows: usize,
    pub hidden_rows: usize,
    pub next_visible_count: usize,
    pub gravity_seconds: f32,
}

impl BoardConfig {
    /// `board.toml` を読み込む。内容が正しくなければ panic する。
    pub fn load() -> Self {
        let config: Self =
            toml::from_str(include_str!("board.toml")).expect("board.toml の形式が正しくない");
        assert!(config.width >= 4, "width は4以上にする");
        assert!(config.visible_rows >= 1, "visible_rows は1以上にする");
        assert!(config.hidden_rows >= 1, "hidden_rows は1以上にする");
        assert!(
            config.next_visible_count <= MinoKind::ALL.len(),
            "next_visible_count は7以下にする"
        );
        assert!(
            config.gravity_seconds.is_finite() && config.gravity_seconds > 0.0,
            "gravity_seconds は0より大きくする"
        );
        config
    }
}
