use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::*;

/// 最後に反映した `Mino`(ロックダウンの残りと接地のタイマーを除く)。`mino_system` が、見た目に関わる変化だけを処理するために使う。
#[derive(Component, Default)]
pub struct Look {
    seen: Option<Mino>,
}

impl Look {
    /// `key` が前と違えば、覚えて真を返す。同じなら偽。
    pub fn update(&mut self, key: Mino) -> bool {
        if self.seen == Some(key) {
            return false;
        }
        self.seen = Some(key);
        true
    }
}
