use bevy::prelude::Resource;
use serde::Deserialize;
use std::time::Duration;

/// 左右の自動移動(DAS・ARR・DCD)とソフトドロップ(SDF)の設定。
#[derive(Resource, Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HandlingConfig {
    pub das_ms: u32,
    pub arr_ms: u32,
    pub dcd_ms: u32,
    pub sdf: f32,
}

impl HandlingConfig {
    /// `handling.toml` を読み込む。形式や値が正しくなければ panic する。
    pub fn load() -> Self {
        let config: Self = toml::from_str(include_str!("handling.toml"))
            .expect("handling.toml の形式が正しくない");
        assert!(
            config.sdf.is_finite() && config.sdf >= 0.0,
            "sdf は有限で0以上にする"
        );
        assert!(config.das_ms <= 60000, "das_ms は60000以下にする");
        assert!(config.dcd_ms <= 60000, "dcd_ms は60000以下にする");
        config
    }

    pub fn das(&self) -> Duration {
        Duration::from_millis(self.das_ms.into())
    }

    pub fn arr(&self) -> Duration {
        Duration::from_millis(self.arr_ms.into())
    }

    pub fn dcd(&self) -> Duration {
        Duration::from_millis(self.dcd_ms.into())
    }
}
