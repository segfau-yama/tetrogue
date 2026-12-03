use bevy::prelude::*;

/// 寿命に合わせて、色の不透明度を `alpha` から 0 に下げる。最初の `hold`(寿命の割合)は、そのまま保つ。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fade {
    alpha: f32,
    hold: f32,
}

impl Fade {
    pub fn new(alpha: f32, hold: f32) -> Self {
        Self { alpha, hold }
    }

    /// 寿命の割合 `fraction`(0 から 1)での不透明度。
    pub fn alpha_at(&self, fraction: f32) -> f32 {
        let past = ((fraction - self.hold) / (1.0 - self.hold)).clamp(0.0, 1.0);
        self.alpha * (1.0 - past)
    }
}
