use crate::game::core::models::board::Board;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::Resource;
use serde::Deserialize;
use std::time::Duration;

/// 盤面の初期値と重力。値は、プレイヤーの Entity を作るときに、`Board` などのデータになる。
#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardConfig {
    pub width: usize,
    pub visible_rows: usize,
    pub hidden_rows: usize,
    pub gravity_seconds: f32,
}

impl BoardConfig {
    /// `board.toml` を読み込む。形式や値が正しくなければ panic する。
    pub fn load() -> Self {
        Self::parse(include_str!("../../../config/board.toml"))
    }

    /// toml の文字列から作る。盤面の大きさは `Board::check_size`(`Board::new` と同じ)、重力の間隔は0より大きいことを確かめる。
    pub fn parse(text: &str) -> Self {
        let config: Self = toml::from_str(text).expect("board.toml の形式が正しくない");
        Board::check_size(config.width, config.visible_rows, config.hidden_rows);
        assert!(
            config.gravity_seconds.is_finite() && config.gravity_seconds > 0.0,
            "gravity_seconds は0より大きくする"
        );
        config
    }
}

/// キー割り当て。1つの操作に複数のキーを割り当てられる。
#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlConfig {
    pub shift_left: Vec<KeyCode>,
    pub shift_right: Vec<KeyCode>,
    pub soft_drop: Vec<KeyCode>,
    pub hard_drop: Vec<KeyCode>,
    pub rotate_ccw: Vec<KeyCode>,
    pub rotate_cw: Vec<KeyCode>,
    pub rotate_half: Vec<KeyCode>,
    pub hold: Vec<KeyCode>,
    pub quit: Vec<KeyCode>,
    pub menu_up: Vec<KeyCode>,
    pub menu_down: Vec<KeyCode>,
    pub menu_left: Vec<KeyCode>,
    pub menu_right: Vec<KeyCode>,
    pub menu_confirm: Vec<KeyCode>,
}

impl ControlConfig {
    /// `control.toml` を読み込む。形式が正しくなければ panic する。
    pub fn load() -> Self {
        toml::from_str(include_str!("../../../config/control.toml"))
            .expect("control.toml の形式が正しくない")
    }
}

/// 左右の自動移動(DAS・ARR・DCD)とソフトドロップ(SDF)の設定。時間の単位はミリ秒。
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
        let config: Self = toml::from_str(include_str!("../../../config/handling.toml"))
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

/// 敵の能力値の式の係数(`enemy.toml`)。式は `enemy/component.rs` の `EnemyStats::of` に置く。
#[derive(Resource, Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EnemyConfig {
    pub base_hp: u64,
    pub hp_per_floor: u64,
    pub hp_per_floor_squared: u64,
    pub boss_hp_percent: u64,
    pub base_interval_ms: u64,
    pub interval_step_ms: u64,
    pub min_interval_ms: u64,
    pub boss_interval_percent: u64,
    pub floors_per_extra_line: u32,
    pub boss_extra_lines: u32,
    pub delay_ms: u64,
    pub boss_delay_ms: u64,
    pub base_gold: u64,
    pub gold_per_floor: u64,
    pub boss_gold_percent: u64,
}

impl EnemyConfig {
    /// `enemy.toml` を読み込む。形式や値が正しくなければ panic する。
    pub fn load() -> Self {
        Self::parse(include_str!("../../../config/enemy.toml"))
    }

    /// toml の文字列から作る。HP と間隔の係数が0以下で敵が成り立たない値を拒否する。
    /// 階ごとの能力値が成り立つか(HP が0にならないか)は、`EnemyStats::check` が確かめる。
    pub fn parse(text: &str) -> Self {
        let config: Self = toml::from_str(text).expect("enemy.toml の形式が正しくない");
        assert!(config.base_hp > 0, "base_hp は0より大きくする");
        assert!(
            config.boss_gold_percent > 0,
            "boss_gold_percent は0より大きくする"
        );
        assert!(
            config.boss_hp_percent > 0,
            "boss_hp_percent は0より大きくする"
        );
        assert!(
            config.min_interval_ms > 0,
            "min_interval_ms は0より大きくする"
        );
        assert!(
            config.floors_per_extra_line > 0,
            "floors_per_extra_line は0より大きくする"
        );
        config
    }
}

/// 戦闘の基準値(`battle.toml`)。プレイヤーの `OffsetRate` の初期値になる。
#[derive(Resource, Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BattleConfig {
    pub points_per_line: u64,
}

impl BattleConfig {
    /// `battle.toml` を読み込む。形式や値が正しくなければ panic する。
    pub fn load() -> Self {
        Self::parse(include_str!("../../../config/battle.toml"))
    }

    /// toml の文字列から作る。
    pub fn parse(text: &str) -> Self {
        let config: Self = toml::from_str(text).expect("battle.toml の形式が正しくない");
        assert!(
            config.points_per_line > 0,
            "points_per_line は0より大きくする"
        );
        config
    }
}
