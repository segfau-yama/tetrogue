use bevy::prelude::Component;

/// ゲームオーバーになった Entity に付ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuiGameOver;
