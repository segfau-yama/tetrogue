use bevy::prelude::*;

/// 目標の位置。`smooth_system` が、`Transform` の位置を目標に近づける。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Smooth {
    target: Vec3,
}

impl Smooth {
    pub fn new(target: Vec3) -> Self {
        Self { target }
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }
}
