use super::turn::apply_turn;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::cui_new::config::{BoardConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiGravity, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiShift,
    CuiSoftDrop,
};
use crate::adapter_bevy::cui_new::services::{CuiServices, finish_turn};
use crate::tetris_core::models::mino::MinoService;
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
    mut query: Query<
        (
            &mut CuiBoard,
            &mut CuiMino,
            &mut CuiNext,
            &mut CuiHold,
            &mut CuiGravity,
            &mut CuiShift,
            &mut CuiLockDown,
            &CuiSoftDrop,
        ),
        Without<CuiGameOver>,
    >,
) {
    for (
        mut board,
        mut mino,
        mut next,
        mut hold,
        mut gravity,
        mut shift,
        mut lock_down,
        soft_drop,
    ) in &mut query
    {
        let soft_drop = soft_drop.0;
        let infinite = soft_drop && handling.sdf == 0.0;
        let start = if infinite {
            CuiServices::hard_drop(&board, *mino)
        } else {
            *mino
        };
        let delta = if soft_drop && !infinite {
            time.delta().mul_f32(handling.sdf)
        } else {
            time.delta()
        };
        let times = gravity.0.tick(delta).times_finished_this_tick();
        // 落とせなくなったところで止める。
        let (new_mino, new_lock_down) = (0..times)
            .try_fold(
                (start, lock_down.fell(start.lowest_row())),
                |(current, lock), _| {
                    let dropped = current.soft_drop();
                    if CuiServices::is_valid(&board, &dropped) {
                        Ok((dropped, lock.fell(dropped.lowest_row())))
                    } else {
                        Err((current, lock))
                    }
                },
            )
            .unwrap_or_else(|stopped| stopped);
        let grounded = !CuiServices::is_valid(&board, &new_mino.soft_drop());
        let (new_lock_down, locked) =
            new_lock_down.tick(grounded, time.delta(), config.lock_delay());
        if locked {
            let turn = finish_turn(board.clone(), *hold, next.clone(), &new_mino);
            apply_turn(
                &mut board,
                &mut hold,
                &mut next,
                &mut mino,
                &mut shift,
                &mut lock_down,
                &handling,
                turn,
            );
        } else {
            mino.set_if_neq(new_mino);
            lock_down.set_if_neq(new_lock_down);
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
