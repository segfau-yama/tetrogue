use crate::adapter_bevy::cui_new::config::HandlingConfig;
use bevy::prelude::Component;
use std::time::Duration;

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
pub struct CuiShift {
    side: Option<Side>,
    /// `side` を押し続けた時間。
    held: Duration,
    /// 自動移動を始める時刻。`held` と同じ時間軸で表す。
    start: Duration,
}

impl CuiShift {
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
