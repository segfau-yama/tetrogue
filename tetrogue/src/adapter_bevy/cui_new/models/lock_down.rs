use bevy::prelude::Component;
use std::time::Duration;

/// 接地後の猶予(Extended Placement)の状態。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuiLockDown {
    /// 接地してからの時間。接地していなければ `None`。
    timer: Option<Duration>,
    /// タイマーを戻せる残りの回数。
    resets: u8,
    /// `resets` の上限。
    limit: u8,
    /// これまでに到達した最も低い行(`Index::i` の最大値)。
    lowest: i32,
}

impl CuiLockDown {
    /// 新しいミノの状態。`row` はミノの最も低い行。
    pub fn new(row: i32, limit: u8) -> Self {
        Self {
            timer: None,
            resets: limit,
            limit,
            lowest: row,
        }
    }

    /// 次のミノが出たとき(固定、ホールド)に、`limit` を保って新しく始める。
    pub fn renew(self, row: i32) -> Self {
        Self::new(row, self.limit)
    }

    /// ミノが落ちて `row` になった。これまでより低ければ、残りの回数を上限に戻す。
    pub fn fell(self, row: i32) -> Self {
        if row > self.lowest {
            Self {
                resets: self.limit,
                lowest: row,
                ..self
            }
        } else {
            self
        }
    }

    /// プレイヤーの移動・回転が成功した。`grounded` は、動いたあとに接地しているか。
    pub fn moved(self, grounded: bool) -> Self {
        match (grounded, self.timer) {
            (false, _) => Self {
                timer: None,
                ..self
            },
            // 接地していなかったミノが接地した。
            (true, None) => Self {
                timer: Some(Duration::ZERO),
                ..self
            },
            (true, Some(_)) if self.resets > 0 => Self {
                timer: Some(Duration::ZERO),
                resets: self.resets - 1,
                ..self
            },
            (true, Some(_)) => self,
        }
    }

    /// 時間を `delta` 進める。戻り値は (新しい状態, 固定するか)。
    /// 接地していなければタイマーを止め、接地した更新ではタイマーを 0 から始める。
    pub fn tick(self, grounded: bool, delta: Duration, delay: Duration) -> (Self, bool) {
        if !grounded {
            return (
                Self {
                    timer: None,
                    ..self
                },
                false,
            );
        }
        let timer = self
            .timer
            .map_or(Duration::ZERO, |elapsed| elapsed.saturating_add(delta));
        (
            Self {
                timer: Some(timer),
                ..self
            },
            timer >= delay,
        )
    }
}
