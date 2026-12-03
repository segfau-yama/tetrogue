use bevy::prelude::*;

/// 画面の揺れの強さ(0 から 1)。出来事で足し、時間で減る。揺れの大きさは、強さの2乗に比例する。
/// カメラに付ける。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Trauma {
    value: f32,
}

impl Trauma {
    pub fn value(&self) -> f32 {
        self.value
    }

    /// 強さを足す。1 を超えない。
    pub fn add(&mut self, amount: f32) {
        self.value = (self.value + amount).min(1.0);
    }

    /// `amount` だけ減らす。0 を下回らない。
    pub fn decay(&mut self, amount: f32) {
        self.value = (self.value - amount).max(0.0);
    }
}
