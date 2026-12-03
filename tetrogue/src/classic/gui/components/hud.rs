use bevy::prelude::*;

/// HUD に出す数値の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Score,
    Level,
    Lines,
    Time,
    Pieces,
    Pps,
}

/// 数値の文字(UI)。何の値かを持つ。値が変わったときだけ、文字を更新する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatText(pub Stat);

/// 結果の文字(UI)を並べる枠。`result_system` が、一時的な文字をこの子に出す。
#[derive(Component)]
pub struct ResultLog;

/// ゲームオーバーの覆い(UI)。`GameOver` があるときだけ表示する。
#[derive(Component)]
pub struct GameOverCover;
