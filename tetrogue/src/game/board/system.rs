use crate::game::board::component::{DefeatCause, Defeated};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::game_over::GameOver;
use crate::game::shared::config::BoardConfig;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// 戦闘の開始時(`OnEnter(Battle)`)に、プレイヤーの Entity を作る。盤面(`Board`)とスコア(`ScoreBoard`)だけを持たせる。
/// 戦闘が終わる(`OnExit(Battle)`)と消えるので、戦闘ごとに盤面とスコアが新しくなる。
/// ほかの関心事のルールの値(`LockDown`、`NextVisible` など)は、`Board` の追加を見て、それぞれの Plugin が付ける。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    commands.spawn((
        Board::new(config.width, config.visible_rows, config.hidden_rows),
        ScoreBoard::default(),
        DespawnOnExit(AppState::Battle),
    ));
}

/// 操作中のミノを置けなければ(ブロックアウト)、`Defeated` を付ける。
pub fn defeat_system(
    mut commands: Commands,
    player: Single<(Entity, &Board), Without<Defeated>>,
    minos: Query<&Mino>,
) {
    let (entity, board) = *player;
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
