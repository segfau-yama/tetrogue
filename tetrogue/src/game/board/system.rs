use crate::game::board::component::{DefeatCause, Defeated, MinoColors};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::ScoreTable;
use crate::game::core::services::game_over::GameOver;
use crate::game::shared::component::{BoardSize, Player};
use crate::game::shared::config::BoardConfig;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// プレイヤーに、盤面の大きさ、色(`MinoColors`)、点数表(`ScoreTable`)の既定値を付ける。`Player` が追加されたときに動く。値は `board.toml`。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert((
        BoardSize::new(config.width, config.visible_rows, config.hidden_rows),
        MinoColors::default(),
        ScoreTable::default(),
    ));
}

/// 操作中のミノを置けなければ(ブロックアウト)、盤面(`Field`)に `Defeated` を付ける。
pub fn defeat_system(
    mut commands: Commands,
    field: Single<(Entity, &Board), Without<Defeated>>,
    minos: Query<&Mino>,
) {
    let (entity, board) = *field;
    if let Some(mino) = minos
        .iter()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        && GameOver::check_block_out(mino, board)
    {
        commands
            .entity(entity)
            .insert(Defeated::new(DefeatCause::BlockOut));
    }
}
