use bevy::prelude::Component;
use serde::Deserialize;

/// 有効な回転のルール。値を書き換えて切り替える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum GuiRotationRule {
    /// 壁蹴りなし。
    Normal,
    /// SRS。
    Super,
}
