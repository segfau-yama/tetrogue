use crate::game::board::component::{BlindBoard, Colored, DefeatCause, Defeated};
use crate::game::core::adapter::ActiveMinoReadOnly;
use crate::game::core::models::board::Board;
use crate::game::core::services::game_over::GameOver;
use crate::game::shared::component::{BoardSize, Caption, Debuff, Limit, Player, Price, Relic};
use crate::game::shared::config::BoardConfig;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// プレイヤーに、盤面の大きさ(`BoardSize`)を付ける。`Player` が追加されたときに動く。値は `board.toml`。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert(BoardSize::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
}

/// 操作中のミノを置けなければ(ブロックアウト)、盤面(`Field`)に `Defeated` を付ける。
pub fn defeat_system(
    mut commands: Commands,
    field: Single<(Entity, &Board), Without<Defeated>>,
    active: Single<ActiveMinoReadOnly>,
) {
    let (entity, board) = *field;
    if GameOver::check_block_out(&active.mino(), board) {
        commands
            .entity(entity)
            .insert(Defeated::new(DefeatCause::BlockOut));
    }
}

/// レリックの定義(ミノの色)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn relic_define_system(mut commands: Commands) {
    commands.spawn((
        Relic,
        Colored,
        Limit::new(1),
        Price::new(100),
        Caption::new("ミノの色", "COLOR", "ミノが種類ごとの色になる"),
        Name::new("color"),
    ));
}

/// デバフの定義(盤面隠し)を作る(`Startup`)。アプリの間ずっと残る。
pub fn debuff_define_system(mut commands: Commands) {
    commands.spawn((
        Debuff,
        BlindBoard,
        Caption::new("盤面隠し", "BLIND", "積んだブロックが見えなくなる"),
        Name::new("blind_board"),
    ));
}
