use crate::adapter_bevy::cui_old::legacy::models::mino::MinoKind;
use crate::adapter_bevy::cui_old::models::{
    CuiBoard, CuiGameOver, CuiGravity, CuiHold, CuiMino, CuiNext,
};
use crate::adapter_bevy::cui_old::services::{CuiServices, finish_turn};
use crate::adapter_bevy::cui_old::legacy::traits::MinoService;
use crate::adapter_bevy::cui_old::legacy::traits::PlacementService;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;
use bevy::prelude::*;

/// タイマーが満了したら、操作中のミノを1マス落とす。落とせなければ `finish_turn` を呼ぶ。
pub fn gravity_system(
    time: Res<Time>,
    mut query: Query<
        (
            &mut CuiBoard,
            &mut CuiMino,
            &mut CuiNext,
            &mut CuiHold,
            &mut CuiGravity,
        ),
        Without<CuiGameOver>,
    >,
) {
    for (mut board, mut mino, mut next, mut hold, mut gravity) in &mut query {
        if !gravity.0.tick(time.delta()).just_finished() {
            continue;
        }
        let dropped = mino.soft_drop();
        if CuiServices::is_valid(&board, &dropped) {
            mino.set_if_neq(dropped);
        } else {
            let (new_board, new_hold, new_next, new_mino) =
                finish_turn(board.clone(), *hold, next.clone(), &mino);
            board.set_if_neq(new_board);
            hold.set_if_neq(new_hold);
            next.set_if_neq(new_next);
            mino.set_if_neq(new_mino);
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
