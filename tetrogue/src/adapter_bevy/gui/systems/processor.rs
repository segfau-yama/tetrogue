use super::turn::{TurnQuery, apply_finished};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::config::{BoardConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiGravity, GuiLocked, GuiMino, GuiNext, GuiScore, GuiSoftDrop, GuiStats,
};
use crate::adapter_bevy::gui::services::{GuiServices, fall, finish_turn};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::models::score_board::ScoreBoardModel;
use bevy::prelude::*;

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `GuiSoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進める。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックタイマーを進め、満了したら `finish_turn` を呼ぶ。
/// `GuiSoftDrop` が真の間に実際に落ちたマス数だけ、ソフトドロップの点を加える
/// (自然落下には点がない)。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    config: Res<BoardConfig>,
    mut commands: Commands,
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
            // 落ちたマス数だけ、1 マスにつき 1 点を加える。
            let cells = (new_mino.index.i - from.index.i).max(0);
            let score = (0..cells).fold(turn.score.0, |score, _| {
                <ScoreBoard as ScoreBoardModel>::add_soft_drop(score)
            });
            turn.score.set_if_neq(GuiScore(score));
        }
        if locked {
            let landed = GuiMino::lock_down(new_mino);
            let finished = finish_turn(
                &turn.board,
                *turn.hold,
                turn.next.clone(),
                &landed,
                *turn.score,
            );
            apply_finished(
                &mut turn,
                &mut commands,
                &mut lock_messages,
                &handling,
                &from,
                &landed,
                false,
                finished,
            );
        } else {
            turn.mino.set_if_neq(new_mino);
            turn.lock_down.set_if_neq(new_lock_down);
        }
    }
}

/// Next が7個未満なら、`fill_next` で1巡分を追加する。
pub fn refill_system(mut query: Query<&mut GuiNext>) {
    for mut next in &mut query {
        let filled = GuiServices::fill_next(next.clone());
        next.set_if_neq(filled);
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
