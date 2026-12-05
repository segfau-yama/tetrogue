use crate::game::run::component::BOSS_EVERY;
use crate::game::shared::config::EnemyConfig;
use bevy::prelude::Component;
use std::time::Duration;

/// 階とボスから決まる、敵の能力値。式は `of` の1か所だけに置き、係数は `EnemyConfig`(`enemy.toml`)から読む。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemyStats {
    /// 最大 HP。
    pub hp: u64,
    /// 攻撃バーが満ちるまでの時間。
    pub interval: Duration,
    /// 1回の攻撃のライン数。
    pub lines: u32,
    /// 攻撃を積んでから、盤面へせり上がるまでの時間。
    pub delay: Duration,
    /// 倒したときに得るゴールド。
    pub gold: u64,
}

impl EnemyStats {
    /// `EnemyConfig::parse` では確かめられないこと、つまり係数の組み合わせで、1階と最初のボスの階の HP が0にならないか(割合の端数で0になることがある)を確かめる。成り立たなければ panic する。起動時に呼ぶ。
    pub fn check(config: &EnemyConfig) {
        for (floor, boss) in [(1, false), (BOSS_EVERY, true)] {
            assert!(
                Self::of(config, floor, boss).hp > 0,
                "{floor}階の敵の HP が0になる。enemy.toml の係数を見直す"
            );
        }
    }

    /// 階 `floor`(1 から)の、ボスか通常の敵の能力値。上限はなく、階が上がるほど HP と送るライン数が増え、攻撃の間隔が短くなる(間隔は `min_interval_ms` まで)。
    /// `step = floor - 1`。
    pub fn of(config: &EnemyConfig, floor: u32, boss: bool) -> Self {
        let step = u64::from(floor.saturating_sub(1));
        let base_hp = config
            .base_hp
            .saturating_add(config.hp_per_floor.saturating_mul(step))
            .saturating_add(
                config
                    .hp_per_floor_squared
                    .saturating_mul(step.saturating_mul(step)),
            );
        let base_interval = config
            .base_interval_ms
            .saturating_sub(config.interval_step_ms.saturating_mul(step));
        let base_gold = config
            .base_gold
            .saturating_add(config.gold_per_floor.saturating_mul(step));
        let (hp_percent, interval_percent, extra_lines, delay_ms, gold_percent) = if boss {
            (
                config.boss_hp_percent,
                config.boss_interval_percent,
                config.boss_extra_lines,
                config.boss_delay_ms,
                config.boss_gold_percent,
            )
        } else {
            (100, 100, 0, config.delay_ms, 100)
        };
        Self {
            hp: (u128::from(base_hp) * u128::from(hp_percent) / 100).min(u128::from(u64::MAX))
                as u64,
            interval: Duration::from_millis(
                (u128::from(base_interval) * u128::from(interval_percent) / 100)
                    .min(u128::from(u64::MAX)) as u64,
            )
            .max(Duration::from_millis(config.min_interval_ms)),
            lines: (1 + (step / u64::from(config.floors_per_extra_line)) as u32)
                .saturating_add(extra_lines),
            delay: Duration::from_millis(delay_ms),
            gold: (u128::from(base_gold) * u128::from(gold_percent) / 100).min(u128::from(u64::MAX))
                as u64,
        }
    }
}

/// 敵の Entity の印。どの階の敵か、ボスかどうかを持つ(ボスのデバフは、これを見て足す)。
/// 戦闘ごとに作り(`DespawnOnExit(Battle)`)、`Health`、`AttackBar`、`Bounty` と、右半分の領域の見た目(地、外枠、バー、敵の見た目、文字)を持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    floor: u32,
    boss: bool,
}

impl Enemy {
    pub fn new(floor: u32, boss: bool) -> Self {
        Self { floor, boss }
    }

    pub fn floor(&self) -> u32 {
        self.floor
    }

    pub fn is_boss(&self) -> bool {
        self.boss
    }
}

/// 敵を倒したときに得るゴールド。敵を作るときに、`EnemyStats::gold` から付ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounty(u64);

impl Bounty {
    pub fn new(gold: u64) -> Self {
        Self(gold)
    }

    pub fn gold(&self) -> u64 {
        self.0
    }
}

/// 敵の HP。現在値は 0 から最大値の間。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    current: u64,
    max: u64,
}

impl Health {
    /// 満タンの HP。`max` が 0 だと、始めから倒れているので、パニックする。
    pub fn new(max: u64) -> Self {
        assert!(max > 0, "最大 HP は 0 より大きくする");
        Self { current: max, max }
    }

    pub fn current(&self) -> u64 {
        self.current
    }

    pub fn max(&self) -> u64 {
        self.max
    }

    /// 現在値を `amount` 減らす。0 で止まる。
    pub fn damage(self, amount: u64) -> Self {
        Self {
            current: self.current.saturating_sub(amount),
            ..self
        }
    }

    /// HP が 0 なら真(倒した)。
    pub fn is_dead(&self) -> bool {
        self.current == 0
    }

    /// 最大値に対する現在値の割合(0〜1)。
    pub fn fraction(&self) -> f32 {
        self.current as f32 / self.max as f32
    }
}

/// 攻撃バー。時間が `interval` たまるたびに満ちて、`lines` ラインの攻撃を出す(送り込むまでの時間は `delay`)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackBar {
    interval: Duration,
    /// 前の攻撃から、たまった時間。常に `interval` 未満。
    elapsed: Duration,
    lines: u32,
    delay: Duration,
}

impl AttackBar {
    /// 空の攻撃バー。`interval` が 0 だと満ちる回数が決まらず、`lines` が 0 だと攻撃にならないので、パニックする。
    pub fn new(interval: Duration, lines: u32, delay: Duration) -> Self {
        assert!(!interval.is_zero(), "攻撃の間隔は 0 より大きくする");
        assert!(lines > 0, "攻撃のライン数は 0 より大きくする");
        Self {
            interval,
            elapsed: Duration::ZERO,
            lines,
            delay,
        }
    }

    pub fn interval(&self) -> Duration {
        self.interval
    }

    pub fn lines(&self) -> u32 {
        self.lines
    }

    pub fn delay(&self) -> Duration {
        self.delay
    }

    /// 次の攻撃までの残り時間。
    pub fn remaining(&self) -> Duration {
        self.interval - self.elapsed
    }

    /// バーの満ち具合(0〜1 未満)。
    pub fn fraction(&self) -> f32 {
        self.elapsed.as_secs_f32() / self.interval.as_secs_f32()
    }

    /// 時間を `delta` 進める。戻り値は (新しい状態, 満ちた回数)。余りの時間は、次に持ち越す。
    pub fn tick(self, delta: Duration) -> (Self, u32) {
        let total = self.elapsed.saturating_add(delta).as_nanos();
        let interval = self.interval.as_nanos();
        let times = u32::try_from(total / interval).unwrap_or(u32::MAX);
        let elapsed = Duration::from_nanos((total % interval) as u64);
        (Self { elapsed, ..self }, times)
    }
}

/// 攻撃バーのゲージの印(`Gauge` と一緒に付く)。`attack_bar_system` が満ち具合を決める。
#[derive(Component)]
pub struct AttackGauge;

/// 攻撃バーの文字(`Text2d`)。次の攻撃のライン数と残り時間。
#[derive(Component)]
pub struct AttackText;

/// HP バーのゲージの印(`Gauge` と一緒に付く)。`health_system` が満ち具合を決める。
#[derive(Component)]
pub struct HealthGauge;

/// HP バーの文字(`Text2d`)。現在値 / 最大値。
#[derive(Component)]
pub struct HealthText;

/// 敵の見た目(シルエット)のスプライトの印(`Enemy` の子)。演出がフラッシュ・揺れ・踏み込み・破片飛散の対象にする。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemyFigure;
