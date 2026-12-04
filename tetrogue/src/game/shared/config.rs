use crate::game::core::models::board::Board;
use crate::game::core::services::spawn::NEXT_LEN;
use crate::game::mino::component::LockDown;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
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

/// レリックの種類。ルールを開放する。保存データ(`Profile`)が参照するので、`shared/` に置く。
/// 表示用の文字(名前、説明、略号)は、画面側の関数が持つ。
/// 保存名は `snake_case` で固定している。改名するときは `#[serde(alias = "旧名")]` を足し、消すときは variant を残し、`ALL`(候補の元)から外す。
/// 知らない variant を含む `save.toml` は、`Profile` 全体の読み込みに失敗し、`.broken` に退避される。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelicKind {
    /// 回転を SRS(壁蹴りあり)にする。
    Srs,
    /// ロックダウン(接地後の猶予とやり直し)。重ねられる。
    LockDown,
    /// ホールド。
    Hold,
    /// Next の表示。重ねられる。
    Next,
    /// ミノの順番を7種1巡にする。
    SevenBag,
    /// ゴースト(着地位置の影)。
    Ghost,
    /// ミノを種類ごとの色にする。
    Color,
}

impl RelicKind {
    /// すべての種類。画面に出す順。
    pub const ALL: [RelicKind; 7] = [
        RelicKind::Srs,
        RelicKind::LockDown,
        RelicKind::Hold,
        RelicKind::Next,
        RelicKind::SevenBag,
        RelicKind::Ghost,
        RelicKind::Color,
    ];
}

/// レリックの数値(`relic.toml`)。重ねられる上限と、ロックダウンの式の係数。
/// 上限は `limit` だけが返す。ロックダウンの式は `lock_down` だけが持つ。
#[derive(Resource, Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RelicConfig {
    /// ロックダウンを重ねられる上限。
    pub lock_down_max: u32,
    /// Next 表示を重ねられる上限。
    pub next_max: u32,
    /// ロックダウンの猶予(ミリ秒)。
    pub lock_time_ms: u32,
    /// ロックダウンを1つ重ねるごとに増える、やり直しの回数。
    pub lock_resets_per_stack: u32,
}

impl RelicConfig {
    /// `relic.toml` を読み込む。形式や値が正しくなければ panic する。
    pub fn load() -> Self {
        Self::parse(include_str!("../../../config/relic.toml"))
    }

    /// toml の文字列から作る。上限は1以上、Next の上限は内部の待ち行列(`NEXT_LEN`)以下、猶予は 0 より大きく 60000 以下、
    /// ロックダウンの回数の式が `u32` に収まることを確かめる。
    pub fn parse(text: &str) -> Self {
        let config: Self = toml::from_str(text).expect("relic.toml の形式が正しくない");
        assert!(config.lock_down_max >= 1, "lock_down_max は1以上にする");
        assert!(config.next_max >= 1, "next_max は1以上にする");
        assert!(
            config.next_max as usize <= NEXT_LEN,
            "next_max は NEXT_LEN({NEXT_LEN})以下にする"
        );
        assert!(
            (1..=60000).contains(&config.lock_time_ms),
            "lock_time_ms は 0 より大きく 60000 以下にする"
        );
        assert!(
            config
                .lock_resets_per_stack
                .checked_mul(config.lock_down_max - 1)
                .and_then(|resets| resets.checked_add(1))
                .is_some(),
            "lock_resets_per_stack * (lock_down_max - 1) + 1 は u32 に収める"
        );
        config
    }

    /// `kind` を重ねられる上限。ロックダウンと Next は設定の値、ほかは1。
    pub fn limit(&self, kind: RelicKind) -> u32 {
        match kind {
            RelicKind::LockDown => self.lock_down_max,
            RelicKind::Next => self.next_max,
            _ => 1,
        }
    }

    /// ロックダウンのレリックを `stacks` 個重ねたときの、ミノのロックダウン。
    /// 0個なら古典ルール(回数 0・猶予 0)。1個以上なら、猶予は `lock_time_ms`、機会の数は `lock_resets_per_stack * (stacks - 1) + 1`
    /// (1つ目はやり直し0回で、2つ目から `lock_resets_per_stack` 回ずつ増える)。
    pub fn lock_down(&self, stacks: u32) -> LockDown {
        if stacks == 0 {
            return LockDown::default();
        }
        let count = self
            .lock_resets_per_stack
            .saturating_mul(stacks - 1)
            .saturating_add(1);
        LockDown::new(count, Duration::from_millis(self.lock_time_ms.into()))
    }
}
