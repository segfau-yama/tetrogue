use bevy::prelude::*;

/// 寿命に合わせて、大きさを `from` から `to` に変える(x と y を別々に)。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    from: Vec2,
    to: Vec2,
}

impl Scale {
    pub fn new(from: Vec2, to: Vec2) -> Self {
        Self { from, to }
    }

    /// 寿命の割合 `fraction`(0 から 1)での大きさ。
    pub fn at(&self, fraction: f32) -> Vec2 {
        self.from.lerp(self.to, fraction.clamp(0.0, 1.0))
    }
}
