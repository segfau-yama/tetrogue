use bevy::prelude::{Component, Timer};

/// 自動で1マス落ちるまでの時間を計るタイマー。
#[derive(Component, Clone, Debug)]
pub struct CuiGravity(pub Timer);
