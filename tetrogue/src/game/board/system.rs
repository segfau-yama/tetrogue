use crate::game::board::component::{BlindBoard, Colored, DefeatCause, Defeated, StartLines};
use crate::game::core::adapter::ActiveMinoReadOnly;
use crate::game::core::models::board::Board;
use crate::game::core::services::game_over::GameOver;
use crate::game::score::component::ClearBonus;
use crate::game::shared::component::{
    BoardSize, Caption, Card, Debuff, Group, Limit, Player, Price, Relic,
};
use crate::game::shared::config::BoardConfig;
use bevy::prelude::*;
use tetris_core::services::game_over::GameOverService;

/// プレイヤーに、盤面の大きさ(`BoardSize`)と開始時のおじゃま行(`StartLines`)を付ける。`Player` が追加されたときに動く。大きさは `board.toml`、開始時のおじゃま行は 0 段。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert((
        BoardSize::new(config.width, config.visible_rows, config.hidden_rows),
        StartLines::default(),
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

/// 代償つき強化カードの定義(開始時ラインの代償)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn card_define_system(mut commands: Commands) {
    commands.spawn((
        Card,
        StartLines::new(2),
        ClearBonus::new(25),
        Group::new("tradeoff"),
        Limit::new(5),
        Caption::new(
            "開始時ラインの代償",
            "START",
            "1レベルごとに開始時のおじゃま行 +2段の代わりに、消去スコア +25%",
        ),
        Name::new("tradeoff_start_lines"),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の子の `StartLines` の合計から、`Player` の `StartLines` を作り直す。
/// 定義(親を持たない)は数えない。
pub fn start_lines_system(
    player: Single<(Entity, &mut StartLines), With<Player>>,
    sources: Query<(&ChildOf, &StartLines), Without<Player>>,
) {
    let (player, mut current) = player.into_inner();
    let total = sources
        .iter()
        .filter(|(child_of, _)| child_of.parent() == player)
        .fold(0usize, |sum, (_, start_lines)| {
            sum.saturating_add(start_lines.lines())
        });
    current.set_if_neq(StartLines::new(total));
}
