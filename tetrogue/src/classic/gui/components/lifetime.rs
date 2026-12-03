use bevy::prelude::*;
use std::time::Duration;

/// 寿命。`lifetime_system` が進め、終わると Entity を消す。`Fade` と `Scale` は、寿命のうちの経過の割合に合わせて動く。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Lifetime {
    timer: Timer,
}

impl Lifetime {
    pub fn new(seconds: f32) -> Self {
        Self {
            timer: Timer::from_seconds(seconds, TimerMode::Once),
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    /// 経過の割合(0 から 1)。
    pub fn fraction(&self) -> f32 {
        self.timer.fraction()
    }

    pub fn finished(&self) -> bool {
        self.timer.is_finished()
    }
}
