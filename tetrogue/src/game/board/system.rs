use crate::game::board::component::{BoardSize, DefeatCause, Defeated, MinoColors, Player};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::{ScoreBoard, ScoreTable};
use crate::game::core::services::game_over::GameOver;
use crate::game::shared::config::BoardConfig;
use crate::game::shared::schedule::InRun;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// プレイヤーの Entity を作る(`OnEnter(Battle)`)。ランの最初の戦闘でだけ作り、あとの戦闘では、あるものを使う。
/// ランが終わる(`InRun` を出る)と消える。ルールの値は、`Player` の追加を見て、各関心事が付ける(`rule_setup_system`)。
pub fn player_spawn_system(mut commands: Commands) {
    commands.spawn((Player, DespawnOnExit(InRun)));
}

/// プレイヤーに、盤面の大きさ、色(`MinoColors`)、点数表(`ScoreTable`)の既定値を付ける。`Player` が追加されたときに動く。値は `board.toml`。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert((
        BoardSize::new(config.width, config.visible_rows, config.hidden_rows),
        MinoColors::default(),
        ScoreTable::default(),
    ));
}

/// 戦闘の開始時(`OnEnter(Battle)`)に、戦闘ごとの値を入れ直す。盤面(`BoardSize` から作る)と得点板(`ScoreTable` から点数表を作る)を新しくし、前の戦闘の `Defeated` を外す。
/// 入れ直すのは、プレイヤーの Entity に付ける値だけ。ミノなど別の Entity は、`DespawnOnExit(Battle)` で消えている。
pub fn reset_system(
    mut commands: Commands,
    player: Single<(Entity, &BoardSize, &ScoreTable), With<Player>>,
) {
    let (entity, size, table) = *player;
    commands
        .entity(entity)
        .insert((
            Board::new(size.width(), size.visible_rows(), size.hidden_rows()),
            ScoreBoard::default().with_table(*table),
        ))
        .remove::<Defeated>();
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
