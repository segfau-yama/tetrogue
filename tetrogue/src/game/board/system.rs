use crate::game::board::component::Defeated;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::game_over::GameOver;
use crate::game::mino::component::{Gravity, LockDown, Shift, SoftDrop};
use crate::game::next::component::NextVisible;
use crate::game::shared::config::BoardConfig;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// プレイヤーの Entity を作る。盤面の幅・行数・隠し行、スコア、ルールの値(`LockDown`、`NextVisible`)は、すべてここの Component のデータになる。
/// ルールの値は古典ルール(ロックダウンなし、Next を表示しない)。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    commands.spawn((
        Board::new(config.width, config.visible_rows, config.hidden_rows),
        ScoreBoard::default(),
        Gravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        Shift::default(),
        SoftDrop::default(),
        LockDown::default(),
        NextVisible::default(),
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
        commands.entity(entity).insert(Defeated);
    }
}
