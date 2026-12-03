use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::Message;

/// ハードドロップでミノが落ちた1回につき1度だけ出る。固定は、同じ更新の `lock_system` が行い、`Locked` を出す。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HardDropped {
    /// 落とす前のミノ。
    pub from: Mino,
    /// 着地したミノ。
    pub landed: Mino,
}
