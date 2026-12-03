use crate::game::core::models::board::GARBAGE;
use crate::game::core::models::mino::{Mino, MinoKind};
use crate::game::shared::config::HandlingConfig;
use bevy::prelude::{Color, Component, Timer};
use num_complex::Complex;
use std::time::Duration;

/// 自動で1マス落ちるまでの時間を計るタイマー。
#[derive(Component, Clone, Debug)]
pub struct Gravity(pub Timer);

/// ソフトドロップのキーが押されているか。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoftDrop(pub bool);

/// ロックダウンのルールの値。ミノが出現するとき、この値で `MinoState::Move` を作る(`count`・`timer`・`lock_time`)。
/// カードやレリックで書き換える。古典ルールは、回数 0・猶予 0(接地した瞬間に固定)。
/// `count > 0` にするときは、`time` も 0 より大きくする。出現時の `timer` は `time` で始まる。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockDown {
    /// 固定までの機会の数(やり直しの回数 + 1)。0 なら、接地した瞬間に固定する。
    pub count: u32,
    /// 接地してから固定するまでの猶予。操作のたびにここへ戻る。
    pub time: Duration,
}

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

/// 画面での見た目。ブロックの色を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Display(pub Color);

/// ミノの種類の色。
impl From<MinoKind> for Display {
    fn from(kind: MinoKind) -> Self {
        Self(match kind {
            MinoKind::I => Color::srgb_u8(0x42, 0xaf, 0xe1),
            MinoKind::O => Color::srgb_u8(0xf7, 0xd3, 0x08),
            MinoKind::T => Color::srgb_u8(0xb9, 0x4b, 0xc6),
            MinoKind::S => Color::srgb_u8(0x66, 0xc6, 0x5c),
            MinoKind::Z => Color::srgb_u8(0xef, 0x62, 0x4d),
            MinoKind::J => Color::srgb_u8(0x11, 0x65, 0xb5),
            MinoKind::L => Color::srgb_u8(0xef, 0x95, 0x35),
        })
    }
}

/// 盤面のセル(実部が 0 なら空きで透明、`GARBAGE` ならせり上がりの灰色、それ以外は `MinoKind::id` の色)の色にする。
/// 知らない値は、せり上がりと同じ灰色にする。
impl From<Complex<i32>> for Display {
    fn from(cell: Complex<i32>) -> Self {
        let garbage = Self(Color::srgb(0.5, 0.5, 0.5));
        match cell.re {
            0 => Self(Color::NONE),
            GARBAGE => garbage,
            id => MinoKind::ALL
                .into_iter()
                .find(|kind| kind.id() == id)
                .map_or(garbage, Self::from),
        }
    }
}

/// ゴースト(着地位置)。4マスぶんの子のスプライトを持つ、持続する Entity。
#[derive(Component)]
pub struct Ghost;

/// 最後に反映した `Mino`(ロックダウンの残りと接地のタイマーを除く)と、そのときの Next の表示数。
/// 描画が、見た目に関わる変化だけを処理するために使う。
#[derive(Component, Default)]
pub struct Look {
    seen: Option<(Mino, usize)>,
}

impl Look {
    /// `key` が前と違えば、覚えて真を返す。同じなら偽。
    pub fn update(&mut self, key: (Mino, usize)) -> bool {
        if self.seen == Some(key) {
            return false;
        }
        self.seen = Some(key);
        true
    }
}
