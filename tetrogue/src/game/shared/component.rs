use bevy::prelude::*;

/// プレイヤーの Entity の印。ランの間ずっと残り(`DespawnOnExit(InRun)`)、戦闘をまたいで同じ Entity を使う。`run` が、ランの最初の戦闘で作る。
/// 追加されたとき(`On<Add<Player>>`)、各関心事が、自分のルールの Component(`BoardSize`、`MinoColors`、`GravityInterval`、`LockDown`、`NextVisible`、`OffsetRate` など)の既定値を付ける。
/// 盤面(`Board`)、得点板(`ScoreBoard`)、キューなどの戦闘ごとの値は、戦闘の開始時に、この Entity へ入れ直す。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player;
