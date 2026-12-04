use bevy::prelude::Component;

/// 「ラン開始」の項目の印。決定すると、新しいランを始める。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Start;

/// 「ショップ」の項目の印。決定すると、ショップを開く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shop;

/// 「終了」の項目の印。決定すると、アプリを終了する。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quit;
