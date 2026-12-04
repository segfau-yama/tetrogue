use bevy::prelude::*;

/// プレイヤーの Entity の印。ランの間ずっと残り(`DespawnOnExit(InRun)`)、戦闘をまたいで同じ Entity を使う。`run` が、ランの最初の戦闘で作る。
/// 追加されたとき(`On<Add<Player>>`)、各関心事が、自分のルールの Component の既定値を付ける。
/// 戦闘ごとの値は、この Entity には置かず、戦闘の開始時に各関心事が自分の Entity に作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player;
