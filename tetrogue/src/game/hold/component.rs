use bevy::prelude::Component;

/// ホールド中のミノの印。`MinoKind` と同じ Entity に付ける。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stored;

/// このターンはすでにホールド済みで、次に固定するまで再ホールドできない印。`Stored` の Entity に付ける。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoldLocked;

/// ホールドできる、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、戦闘の開始時にあれば、HOLD の枠を作る(戦闘中は変えない)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold;

/// ホールドを禁止する効果(ボスのデバフ、またはカードから `Player` に付く)。
/// 有効な間は、`Hold` を持っていてもホールドできず、戦闘の開始時に HOLD の枠も作らない。
/// 効果を読む system は、定義を誤読しないように `Or<(With<ActiveDebuff>, With<Player>)>` で絞る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockHold;

/// HOLD の枠の Entity の印。地、外枠、見出し(`Text2d`)を持つ。`Hold` があり、`BlockHold` が有効でない戦闘でだけ作る。
#[derive(Component)]
pub struct HoldPanel;
