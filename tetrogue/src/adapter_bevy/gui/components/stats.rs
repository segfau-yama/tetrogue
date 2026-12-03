use bevy::prelude::*;
use std::time::Duration;

/// 経過時間と置いたミノの数(gui 側の統計)。`Locked` と `Time` から数える。ゲームオーバー後は止める。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    elapsed: Duration,
    pieces: u32,
}

impl Stats {
    /// 時間を進める。
    pub fn tick(&mut self, delta: Duration) {
        self.elapsed += delta;
    }

    /// ミノを1つ置いた。
    pub fn place(&mut self) {
        self.pieces += 1;
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn pieces(&self) -> u32 {
        self.pieces
    }

    /// 1秒あたりに置いたミノの数。時間が 0 なら 0。
    pub fn pps(&self) -> f32 {
        let seconds = self.elapsed.as_secs_f32();
        if seconds > 0.0 {
            self.pieces as f32 / seconds
        } else {
            0.0
        }
    }
}
