use bevy::prelude::Component;

/// ホールドできる、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、戦闘の開始時にあれば、HOLD の枠を作る(戦闘中は変えない)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold;

/// HOLD の枠の Entity の印。地、外枠、見出し(`Text2d`)を持つ。`Hold` がある戦闘でだけ作る。
#[derive(Component)]
pub struct HoldPanel;
