use bevy::prelude::*;

/// 得点の数字の文字(UI)。
#[derive(Component)]
pub struct ScoreText;

/// 結果の文字(UI)を並べる枠。`result_system` が、一時的な文字をこの子に出す。
#[derive(Component)]
pub struct ResultLog;

/// ゲームオーバーの覆い(UI)。`GameOver` があるときだけ表示する。
#[derive(Component)]
pub struct GameOverCover;
