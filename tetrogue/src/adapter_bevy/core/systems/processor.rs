use crate::adapter_bevy::core::components::{GameOver, Gravity, Shift, SoftDrop};
use crate::adapter_bevy::core::config::HandlingConfig;
use crate::adapter_bevy::core::events::{LockResult, Locked};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyGameOverService, BevyHoldService, BevyPlacementService,
    BevySpawnService, BevySpinService,
};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::models::score_board::ScoreBoardModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;
use crate::tetris_core::services::spin::SpinService;
use bevy::prelude::*;
use num_complex::Complex;

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `SoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進め、落ちたセルごとに得点を足す。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックダウンを進める(`tick_lock_down`)。固定は `lock_system` が行う。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    player: Single<(&Board, &mut ScoreBoard, &mut Gravity, &SoftDrop), Without<GameOver>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, mut score_board, mut gravity, soft_drop) = player.into_inner();
    let soft_drop = soft_drop.0;
    let infinite = soft_drop && handling.sdf == 0.0;
    let delta = if soft_drop && !infinite {
        time.delta().mul_f32(handling.sdf)
    } else {
        time.delta()
    };
    let times = gravity.0.tick(delta).times_finished_this_tick();
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let start = if infinite {
        BevyPlacementService::ghost(*mino, board)
    } else {
        *mino
    };
    let fallen = (0..times)
        .try_fold(start, |current, _| {
            let dropped = Mino::fall(current);
            if BevyCollisionService::check_collide(&dropped, board) {
                Err(current)
            } else {
                Ok(dropped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    // 接地していれば、実時間でロックダウンを進める。接地していなければ、タイマーは進めない。
    let ticked = if BevyCollisionService::check_collide(&Mino::fall(fallen), board) {
        Mino::tick_lock_down(fallen, time.delta())
    } else {
        fallen
    };
    let cells = if soft_drop {
        (ticked.index().i - mino.index().i).max(0)
    } else {
        0
    };
    let scored = (0..cells).fold(*score_board, |score_board, _| {
        ScoreBoard::add_soft_drop(score_board)
    });
    score_board.set_if_neq(scored);
    mino.set_if_neq(ticked);
}

/// 接地した操作中のミノのロックダウンが確定していれば(`lock` が `Some`)、固定の流れを行う。
/// 順番は、スピンの判定、固定、ロックアウトの判定、ライン消去、ホールドの解除、Next の補充、次のミノの出現。
/// ハードドロップと自動落下(ロックダウンの満了、やり直しの使い切り)の、どちらで確定したミノもここで固定する。
/// 空中のミノは、`count` が 0 でも固定しない。固定したミノの Entity は消し、自動移動を止める(DCD)。
/// 固定したときは、固定したミノ・マス・消えた行・判定と加点の結果を、`Locked` で知らせる(ホールドでは出ない)。
/// 出したミノが置けるか(ブロックアウト)は、`game_over_system` が確かめる。
pub fn lock_system(
    mut commands: Commands,
    mut locked_messages: MessageWriter<Locked>,
    handling: Res<HandlingConfig>,
    player: Single<(Entity, &mut Board, &mut ScoreBoard, &mut Shift), Without<GameOver>>,
    mut minos: Query<(Entity, &mut Mino)>,
) {
    let (player, mut board, mut score_board, mut shift) = player.into_inner();
    let Some((locking, mino)) = minos
        .iter()
        .map(|(entity, mino)| (entity, *mino))
        .find(|(_, mino)| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    if !BevyCollisionService::check_collide(&Mino::fall(mino), &board) {
        return;
    }
    let spin = BevySpinService::check_spin(&mino, &board);
    let Some(locked) = BevyPlacementService::lock(&mino, (*board).clone()) else {
        return;
    };
    if BevyGameOverService::check_lock_out(&mino, &locked) {
        commands.entity(player).insert(GameOver);
    }
    let rows = locked
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.contains(&Complex::ZERO))
        .map(|(row, _)| row)
        .collect();
    let (cleared, scored) = BevyPlacementService::clear(locked, *score_board, spin);
    locked_messages.write(Locked {
        mino,
        cells: mino.cells(),
        rows,
        result: LockResult::new(&score_board, &scored),
    });
    board.set_if_neq(cleared);
    score_board.set_if_neq(scored);
    // 固定したミノはなくなる。残りの Next と Hold から、次のミノを出す。
    commands.entity(locking).despawn();
    let waiting = minos
        .iter()
        .filter(|(entity, _)| *entity != locking)
        .map(|(_, mino)| *mino)
        .collect::<Vec<_>>();
    let spawned = BevySpawnService::next(BevySpawnService::fill_next(
        BevyHoldService::unlock_hold(waiting.clone()),
    ));
    for ((_, mut mino), new) in minos
        .iter_mut()
        .filter(|(entity, _)| *entity != locking)
        .zip(&spawned)
    {
        mino.set_if_neq(*new);
    }
    for new in spawned.iter().skip(waiting.len()) {
        commands.spawn(*new);
    }
    let cut = shift.cut(&handling);
    shift.set_if_neq(cut);
}

/// next 状態のミノが `NEXT_LEN` 個未満なら、`fill_next` で1巡分を補充する。
pub fn refill_system(mut commands: Commands, minos: Query<&Mino>) {
    let waiting = minos.iter().copied().collect::<Vec<_>>();
    for new in BevySpawnService::fill_next(waiting.clone())
        .iter()
        .skip(waiting.len())
    {
        commands.spawn(*new);
    }
}

/// 操作中のミノを置けなければ、`GameOver` を付ける。
pub fn game_over_system(
    mut commands: Commands,
    player: Single<(Entity, &Board), Without<GameOver>>,
    minos: Query<&Mino>,
) {
    let (entity, board) = *player;
    if let Some(mino) = minos
        .iter()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        && BevyGameOverService::check_block_out(mino, board)
    {
        commands.entity(entity).insert(GameOver);
    }
}
