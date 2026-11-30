use super::turn::{TurnQuery, apply_turn};
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::cui_new::config::{BoardConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiGravity, CuiMino, CuiNext, CuiSoftDrop,
};
use crate::adapter_bevy::cui_new::services::{CuiServices, fall, finish_turn};
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;
use bevy::prelude::*;

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `CuiSoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進める。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックタイマーを進め、満了したら `finish_turn` を呼ぶ。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    config: Res<BoardConfig>,
    mut query: Query<(TurnQuery, &mut CuiGravity, &CuiSoftDrop), Without<CuiGameOver>>,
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
        if locked {
            let new_turn =
                finish_turn(turn.board.clone(), *turn.hold, turn.next.clone(), &new_mino);
            apply_turn(&mut turn, &handling, new_turn);
        } else {
            turn.mino.set_if_neq(new_mino);
            turn.lock_down.set_if_neq(new_lock_down);
        }
    }
}

/// Next が7個未満なら、`fill_next` で1巡分を追加する。
pub fn refill_system(mut query: Query<&mut CuiNext>) {
    for mut next in &mut query {
        if next.0.0.len() < MinoKind::ALL.len() {
            let filled = CuiServices::fill_next(next.clone());
            next.set_if_neq(filled);
        }
    }
}

/// 操作中のミノを置けなければ、`CuiGameOver` を付ける。
pub fn game_over_system(
    mut commands: Commands,
    query: Query<(Entity, &CuiBoard, &CuiMino), Without<CuiGameOver>>,
) {
    for (entity, board, mino) in &query {
        if !CuiServices::is_valid(board, mino) {
            commands.entity(entity).insert(CuiGameOver);
        }
    }
}
