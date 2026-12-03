use bevy::prelude::Component;
use std::time::Duration;

// 能力値の式で使う、調整用の値。階 `floor` は 1 から始まり、`step = floor - 1`。
/// HP。`BASE_HP + HP_PER_FLOOR * step + HP_PER_FLOOR_SQUARED * step^2`。
pub const BASE_HP: u64 = 1000;
pub const HP_PER_FLOOR: u64 = 300;
pub const HP_PER_FLOOR_SQUARED: u64 = 20;
/// ボスの HP は、通常の敵の何パーセントか。
pub const BOSS_HP_PERCENT: u64 = 300;
/// 攻撃の間隔(ミリ秒)。`BASE_INTERVAL_MS - INTERVAL_STEP_MS * step` を、`MIN_INTERVAL_MS` 以上にする。
pub const BASE_INTERVAL_MS: u64 = 12_000;
pub const INTERVAL_STEP_MS: u64 = 300;
pub const MIN_INTERVAL_MS: u64 = 3_000;
/// ボスの攻撃の間隔は、通常の敵の何パーセントか(短いほど頻繁に攻撃する)。
pub const BOSS_INTERVAL_PERCENT: u64 = 70;
/// 1回の攻撃のライン数。`1 + step / FLOORS_PER_EXTRA_LINE`。ボスは `BOSS_EXTRA_LINES` を足す。
pub const FLOORS_PER_EXTRA_LINE: u32 = 3;
pub const BOSS_EXTRA_LINES: u32 = 1;
/// 攻撃を積んでから、盤面へせり上がるまでの時間(ミリ秒)。
pub const DELAY_MS: u64 = 6_000;
pub const BOSS_DELAY_MS: u64 = 4_000;

/// 階とボスから決まる、敵の能力値。式は `of` の1か所だけに置く。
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
}

impl EnemyStats {
    /// 階 `floor`(1 から)の、ボスか通常の敵の能力値。上限はなく、階が上がるほど HP と送るライン数が増え、攻撃の間隔が短くなる(間隔は `MIN_INTERVAL_MS` まで)。
    pub fn of(floor: u32, boss: bool) -> Self {
        let step = u64::from(floor.saturating_sub(1));
        let base_hp = BASE_HP
            .saturating_add(HP_PER_FLOOR.saturating_mul(step))
            .saturating_add(HP_PER_FLOOR_SQUARED.saturating_mul(step.saturating_mul(step)));
        let base_interval = BASE_INTERVAL_MS.saturating_sub(INTERVAL_STEP_MS.saturating_mul(step));
        let (hp_percent, interval_percent, extra_lines, delay_ms) = if boss {
            (
                BOSS_HP_PERCENT,
                BOSS_INTERVAL_PERCENT,
                BOSS_EXTRA_LINES,
                BOSS_DELAY_MS,
            )
        } else {
            (100, 100, 0, DELAY_MS)
        };
        Self {
            hp: (u128::from(base_hp) * u128::from(hp_percent) / 100).min(u128::from(u64::MAX))
                as u64,
            interval: Duration::from_millis(
                (base_interval * interval_percent / 100).max(MIN_INTERVAL_MS),
            ),
            lines: (1 + (step / u64::from(FLOORS_PER_EXTRA_LINE)) as u32)
                .saturating_add(extra_lines),
            delay: Duration::from_millis(delay_ms),
        }
    }
}

/// 敵。どの階の敵か、ボスかどうかを持つ(ボスのデバフは、これを見て足す)。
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

/// 敵の領域の枠(右半分)。
#[derive(Component)]
pub struct EnemyPanel;

/// 攻撃バーの、満ちた部分(world のスプライト)。
#[derive(Component)]
pub struct AttackFill;

/// 攻撃バーの文字(UI)。次の攻撃のライン数と残り時間。
#[derive(Component)]
pub struct AttackText;

/// HP バーの、残っている部分(world のスプライト)。
#[derive(Component)]
pub struct HealthFill;

/// HP バーの文字(UI)。現在値 / 最大値。
#[derive(Component)]
pub struct HealthText;
