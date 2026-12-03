use bevy::prelude::*;

/// 目標の位置と大きさ。`smooth_system` が、`Transform` を目標に近づける。
/// 目標を変えたときの、変える前の目標(`previous`)も持つ。目標が1フレームで大きく飛んだかを、これで調べる。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Smooth {
    target: Vec3,
    scale: f32,
    previous: Vec3,
}

impl Smooth {
    /// 目標を作る。`previous` は目標と同じ(飛んでいない)。
    pub fn new(target: Vec3, scale: f32) -> Self {
        Self {
            target,
            scale,
            previous: target,
        }
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// 目標を変える前の目標。位置が変わらなかったときは、目標と同じ。
    pub fn previous(&self) -> Vec3 {
        self.previous
    }

    /// 目標を変えたもの。位置が変わったときだけ、今の目標を `previous` にする。
    pub fn retargeted(&self, target: Vec3, scale: f32) -> Self {
        Self {
            target,
            scale,
            previous: if target == self.target {
                target
            } else {
                self.target
            },
        }
    }
}
