use super::turn::{TurnQuery, apply_turn, count_lock};
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::core::services::{BevyScoreService, BevySpinService};
use crate::adapter_bevy::gui::config::{BoardConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiGravity, GuiLocked, GuiMino, GuiNext, GuiOperation, GuiScore,
    GuiSoftDrop, GuiStats,
};
use crate::adapter_bevy::gui::services::{GuiServices, fall, finish_turn};
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::score::ScoreService;
use crate::tetris_core::services::spawn::SpawnService;
use crate::tetris_core::services::spin::SpinService;
use bevy::prelude::*;

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `GuiSoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進める。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックタイマーを進め、満了したら `finish_turn` を呼ぶ。
/// 実際に落ちたら、最後の操作の記録を消す。`GuiSoftDrop` が真の間に実際に落ちたマス数だけ、ソフトドロップの点を加える
/// (自然落下には点がない)。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    config: Res<BoardConfig>,
    mut lock_messages: MessageWriter<GuiLocked>,
    mut query: Query<(TurnQuery, &mut GuiGravity, &GuiSoftDrop), Without<GuiGameOver>>,
) {
    for (mut turn, mut gravity, soft_drop) in &mut query {
        let soft_drop = soft_drop.0;
        let infinite = soft_drop && handling.sdf == 0.0;
        let delta = if soft_drop && !infinite {
            time.delta().mul_f32(handling.sdf)
        } else {
            time.delta()
        };
        let times = gravity.0.tick(delta).times_finished_this_tick();
        let (new_mino, new_lock_down, locked) = fall(
            &turn.board,
            *turn.mino,
            *turn.lock_down,
            infinite,
            times,
            time.delta(),
            config.lock_delay(),
        );
        let from = *turn.mino;
        if soft_drop {
            let score = BevyScoreService::soft_drop(turn.score.0, &from, &new_mino);
            turn.score.set_if_neq(GuiScore(score));
        }
        if locked {
            count_lock(&mut turn, &mut lock_messages, &from, &new_mino, false);
            let new_turn =
                finish_turn(turn.board.clone(), *turn.hold, turn.next.clone(), &new_mino);
            apply_turn(&mut turn, &handling, new_turn);
        } else {
            let operation = BevySpinService::moved(turn.operation.0, &from, &new_mino);
            turn.operation.set_if_neq(GuiOperation(operation));
            turn.mino.set_if_neq(new_mino);
            turn.lock_down.set_if_neq(new_lock_down);
        }
    }
}

/// Next が7個未満なら、`fill_next` で1巡分を追加する。
pub fn refill_system(mut query: Query<&mut GuiNext>) {
    for mut next in &mut query {
        if next.0.0.len() < MinoKind::ALL.len() {
            let filled = GuiServices::fill_next(next.clone());
            next.set_if_neq(filled);
        }
    }
}

/// 操作中のミノを置けなければ、`GuiGameOver` を付ける。
pub fn game_over_system(
    mut commands: Commands,
    query: Query<(Entity, &GuiBoard, &GuiMino), Without<GuiGameOver>>,
) {
    for (entity, board, mino) in &query {
        if !GuiServices::is_valid(board, mino) {
            commands.entity(entity).insert(GuiGameOver);
        }
    }
}

/// ゲームオーバーでない間だけ、経過時間を進める。
/// `GuiSet::Refill` に置くので、その更新で `GuiGameOver` が付いたあとは進まない。
pub fn stats_time_system(time: Res<Time>, mut query: Query<&mut GuiStats, Without<GuiGameOver>>) {
    for mut stats in &mut query {
        let advanced = stats.advanced(time.delta());
        stats.set_if_neq(advanced);
    }
}
