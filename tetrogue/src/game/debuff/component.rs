use bevy::prelude::Component;

/// 戦闘中に発動しているデバフの画面表示の印。`debuff_view_system` が既存の `ActiveDebuff` Entity に付ける。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DebuffBanner;
