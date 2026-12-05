use crate::game::core::models::mino::LockDownState;
use crate::game::shared::config::HandlingConfig;
use bevy::prelude::{Component, Timer, TimerMode};
use std::time::Duration;

/// 重力の基準(ルールの値)。自動で1マス落ちるまでの秒数。ランの間ずっと残り、初期値は `board.toml`。カードやレリックで変える。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct GravityInterval(f32);

impl GravityInterval {
    /// 0 以下や有限でない値は、タイマーが動かなくなるので、パニックする。
    pub fn new(seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "重力の間隔は有限で0より大きくする(seconds: {seconds})"
        );
        Self(seconds)
    }

    pub fn seconds(&self) -> f32 {
        self.0
    }
}

/// 操作の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、操作の状態(`Gravity`、`SoftDrop`、`Shift`)を持つ。見た目はない。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controller;

/// 自動で1マス落ちるまでの時間を計るタイマー。戦闘ごとに、`GravityInterval` から作る。
#[derive(Component, Clone, Debug)]
pub struct Gravity(Timer);

impl Gravity {
    /// 重力の間隔から、繰り返しのタイマーを作る。
    pub fn new(interval: &GravityInterval) -> Self {
        Self(Timer::from_seconds(
            interval.seconds(),
            TimerMode::Repeating,
        ))
    }

    /// 時間を進め、このtickで満了した回数を返す。
    pub fn tick(&mut self, delta: Duration) -> u32 {
        self.0.tick(delta).times_finished_this_tick()
    }

    /// 1マス落ちるまでの時間(秒)。
    pub fn seconds(&self) -> f32 {
        self.0.duration().as_secs_f32()
    }
}

/// ソフトドロップのキーが押されているか。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoftDrop(bool);

impl SoftDrop {
    pub fn new(pressed: bool) -> Self {
        Self(pressed)
    }

    /// ソフトドロップのキーが押されているか。
    pub fn pressed(&self) -> bool {
        self.0
    }
}

/// ロックダウンのルールの値。ミノが出現するとき、この値で `LockDownState` を作る(`count`・`timer`・`lock_time`)。
/// カードやレリックで書き換える。基準(`Default`)は、機会 1(やり直し 0)・猶予 `LOCK_TIME`(0.5 秒)。接地した瞬間には固定されない。
/// 出現時の `timer` は `time` で始まる。不変条件「`count > 0` なら `time > 0`」は `new` が守る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockDownRule {
    count: u32,
    time: Duration,
}

impl Default for LockDownRule {
    /// 基準のルール。機会 1(やり直し 0)・猶予 `LOCK_TIME`。ロックダウンのレリックが、やり直しを増やす。
    fn default() -> Self {
        Self::new(1, LOCK_TIME)
    }
}

impl LockDownRule {
    /// `count` は固定までの機会の数(やり直しの回数 + 1)。0 なら、接地した瞬間に固定する(基準では使わない)。
    /// `time` は接地してから固定するまでの猶予で、操作のたびにここへ戻る。
    /// `count > 0` で `time` が 0 だと、機会があるのに猶予がなく意味をなさないため、パニックする。
    pub fn new(count: u32, time: Duration) -> Self {
        assert!(
            count == 0 || !time.is_zero(),
            "count > 0 のとき time は 0 より大きくする(count: {count})"
        );
        Self { count, time }
    }

    /// 固定までの機会の数。
    pub fn count(&self) -> u32 {
        self.count
    }

    /// 接地してから固定するまでの猶予。
    pub fn time(&self) -> Duration {
        self.time
    }

    /// 出現した操作中のミノの初期 `LockDownState` を作る(`count`・`lock_time`、`timer` は `time` で始める)。
    /// 最下行(`lowest`)は出現した行にし、最下行を更新したときに戻す回数(`count_max`)は `count` にする。
    /// Next から出たミノも、Hold から出たミノも、この関数で初期値を作る。
    pub fn state(&self, lowest: i32) -> LockDownState {
        LockDownState::new(self.count, self.time, self.time, None, lowest, self.count)
    }
}

/// ロックダウンのレリックを重ねられる上限。
pub const LOCK_DOWN_LIMIT: u32 = 5;
/// ロックダウンの猶予(基準のルールの猶予)。
pub const LOCK_TIME: Duration = Duration::from_millis(500);
/// ロックダウンを1つ持つごとに増える、やり直しの回数。固定までの機会の数は `1 + RESETS_PER_STACK * 持っている数`
/// (基準は機会 1。上限の5つで機会 16、15回やり直せて、16回目で固定される)。
pub const RESETS_PER_STACK: u32 = 3;

/// ロックダウンのレリックの効果(1つ分)。増やすやり直しの回数 `resets` を持つ。
/// `Player` の子の分を、`lock_down_system` が基準のルールに足して、`Player` の `LockDownRule` にする。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockDown {
    resets: u32,
}

impl LockDown {
    pub fn new(resets: u32) -> Self {
        Self { resets }
    }

    /// 増やすやり直しの回数。
    pub fn resets(&self) -> u32 {
        self.resets
    }
}

/// 回転を SRS(壁蹴りあり。`SrsRotation`)にする、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、ないときは壁蹴りなし(`NormalRotation`)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Srs;

/// ゴースト(着地位置の影)を出す、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ出す。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ghost;

/// 自動落下を速める効果(ボスのデバフ、またはカードから `Player` に付く)。速度倍率を持つ。ロックダウン猶予には影響しない。
/// 効果を読む system は、定義を誤読しないように `Or<(With<ActiveDebuff>, With<Player>)>` で絞る。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FastFall {
    multiplier: f32,
}

impl FastFall {
    /// 0 以下や有限でない倍率は、タイマーの計算が壊れるので、パニックする。
    pub fn new(multiplier: f32) -> Self {
        assert!(
            multiplier.is_finite() && multiplier > 0.0,
            "加速の倍率は有限で0より大きくする(multiplier: {multiplier})"
        );
        Self { multiplier }
    }

    /// 自動落下の速度倍率。
    pub fn multiplier(&self) -> f32 {
        self.multiplier
    }
}

/// 落下加速カードの効果(1レベル分)。1レベルごとに自動落下の速度倍率へ上乗せする値(`0.5` なら +50%)を持つ。
/// `Player` の子の分を `fast_fall_system` が合算して `Player` の `FastFall` にする。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FallSpeed {
    extra: f32,
}

impl FallSpeed {
    /// 0 以下や有限でない値はパニックする。
    pub fn new(extra: f32) -> Self {
        assert!(
            extra.is_finite() && extra > 0.0,
            "落下加速の上乗せは有限で0より大きくする(extra: {extra})"
        );
        Self { extra }
    }

    /// 1レベルごとに上乗せする速度倍率。
    pub fn extra(&self) -> f32 {
        self.extra
    }
}

/// 反時計回り回転を禁止する効果(ボスのデバフ、またはカードから `Player` に付く)。
/// 効果を読む system は、定義を誤読しないように `Or<(With<ActiveDebuff>, With<Player>)>` で絞る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoRotateCcw;

/// 左右の方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// 左右キーの状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShiftKeys {
    /// 押されているか。
    pub left_held: bool,
    pub right_held: bool,
    /// この更新で押されたか。
    pub left_pressed: bool,
    pub right_pressed: bool,
}

/// この更新で動かす回数。`count` が `usize::MAX` のときは、壁まで動かす。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftMove {
    pub side: Side,
    pub count: usize,
}

/// 左右の自動移動(DAS・ARR・DCD)の状態。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shift {
    side: Option<Side>,
    /// `side` を押し続けた時間。
    held: Duration,
    /// 自動移動を始める時刻。`held` と同じ時間軸で表す。
    start: Duration,
}

impl Shift {
    /// 時間を `delta` 進める。戻り値は (新しい状態, この更新で動かす回数)。動かさないときは `None`。
    pub fn tick(
        self,
        keys: ShiftKeys,
        handling: &HandlingConfig,
        delta: Duration,
    ) -> (Self, Option<ShiftMove>) {
        let pressed = if keys.right_pressed {
            Some(Side::Right)
        } else if keys.left_pressed {
            Some(Side::Left)
        } else {
            None
        };
        if let Some(side) = pressed {
            let next = Self {
                side: Some(side),
                held: Duration::ZERO,
                start: handling.das(),
            };
            return (next, Some(ShiftMove { side, count: 1 }));
        }
        let is_held = |side| match side {
            Side::Left => keys.left_held,
            Side::Right => keys.right_held,
        };
        let Some(side) = self.side else {
            return (Self::default(), None);
        };
        if !is_held(side) {
            let opposite = match side {
                Side::Left => Side::Right,
                Side::Right => Side::Left,
            };
            return if is_held(opposite) {
                let next = Self {
                    side: Some(opposite),
                    held: Duration::ZERO,
                    start: handling.das(),
                };
                (next, None)
            } else {
                (Self::default(), None)
            };
        }
        let t0 = self.held;
        let t1 = self.held.saturating_add(delta);
        let arr = handling.arr().as_nanos();
        let emitted = |t: Duration| {
            if t < self.start {
                0
            } else {
                (t - self.start).as_nanos() / arr + 1
            }
        };
        let count = if arr == 0 {
            if t1 >= self.start { usize::MAX } else { 0 }
        } else {
            usize::try_from(emitted(t1) - emitted(t0)).unwrap_or(usize::MAX)
        };
        let next = Self { held: t1, ..self };
        (next, (count > 0).then_some(ShiftMove { side, count }))
    }

    /// 次のミノが出たとき(固定、ホールド)に呼ぶ。自動移動を `dcd` の間だけ止める。
    pub fn cut(self, handling: &HandlingConfig) -> Self {
        if handling.dcd_ms == 0 || self.side.is_none() {
            return self;
        }
        Self {
            start: self.held.saturating_add(handling.dcd()).max(handling.das()),
            ..self
        }
    }
}

/// ゴースト(着地位置)。4マスぶんの子のスプライトを持つ、持続する Entity。
#[derive(Component)]
pub struct GhostMino;
