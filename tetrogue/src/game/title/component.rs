use bevy::prelude::Component;

/// 「ラン開始」の項目の印。決定すると、新しいランを始める。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Start;

/// 「ショップ」の項目の印。決定すると、ショップを開く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shop;

/// 「設定」の項目の印。決定すると、設定画面を開く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings;

/// 「終了」の項目の印。決定すると、アプリを終了する。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quit;

/// 左下の永続レリック行が、まだ定義を反映していない印。`OnEnter(Title)` は `Startup` より先に動くため、`Update`(`title_relics_system`)で定義がそろってから1回だけ中身を入れ、この印を外す。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PendingRelics;
