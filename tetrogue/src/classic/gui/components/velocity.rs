use bevy::prelude::*;

/// 速度(1秒あたり)と加速度。`velocity_system` が、`Transform` の位置を動かす。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Velocity {
    value: Vec2,
    acceleration: Vec2,
}

impl Velocity {
    pub fn new(value: Vec2, acceleration: Vec2) -> Self {
        Self {
            value,
            acceleration,
        }
    }

    pub fn value(&self) -> Vec2 {
        self.value
    }

    /// `seconds` 秒進めて、その間の移動量を返す。
    pub fn step(&mut self, seconds: f32) -> Vec2 {
        self.value += self.acceleration * seconds;
        self.value * seconds
    }
}
