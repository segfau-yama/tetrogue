use bevy::prelude::Component;

/// ソフトドロップのキーが押されているか。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CuiSoftDrop(pub bool);
