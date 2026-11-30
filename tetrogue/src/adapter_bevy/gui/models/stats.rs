use bevy::prelude::Component;
use std::time::Duration;

/// 統計。置いたミノの数、消したライン数、経過時間。
/// ミノが固定された1回につき `locked` で1度だけ数える。ホールドでは数えない。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiStats {
    pub pieces: u32,
    pub lines: u32,
    pub elapsed: Duration,
}

impl GuiStats {
    /// ミノが1つ固定されたあとの統計。`cleared_lines` はそのとき消えたライン数。
    pub fn locked(self, cleared_lines: usize) -> Self {
        Self {
            pieces: self.pieces.saturating_add(1),
            lines: self.lines.saturating_add(cleared_lines as u32),
            ..self
        }
    }

    /// `delta` だけ時間が進んだあとの統計。
    pub fn advanced(self, delta: Duration) -> Self {
        Self {
            elapsed: self.elapsed.saturating_add(delta),
            ..self
        }
    }

    /// 1秒あたりに置いたミノの数。経過時間が 0 なら 0。
    pub fn pieces_per_second(&self) -> f32 {
        let seconds = self.elapsed.as_secs_f32();
        if seconds > 0.0 {
            self.pieces as f32 / seconds
        } else {
            0.0
        }
    }
}
