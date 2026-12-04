use bevy::prelude::Component;

/// 「もどる」の項目の印。決定すると、タイトルへ戻る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leave;
