use super::CuiServices;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiLockDown, CuiMino};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::placement::PlacementService;
use std::time::Duration;

/// 操作中のミノを `times` マス落とし、接地後の猶予を進める。戻り値は (新しいミノ, 新しい猶予, 固定するか)。
/// `to_ground` が真なら、先に着地まで落とす。落とせなくなったところで止める。
/// `delta` は実時間で、接地していれば、ロックタイマーを `delta` 進めて `delay` に達したら固定する。
pub fn fall(
    board: &CuiBoard,
    mino: CuiMino,
    lock_down: CuiLockDown,
    to_ground: bool,
    times: u32,
    delta: Duration,
    delay: Duration,
) -> (CuiMino, CuiLockDown, bool) {
    let start = if to_ground {
        CuiServices::ghost(mino, board)
    } else {
        mino
    };
    // 先に落としたときだけ、その行で `fell` を呼ぶ。
    let first_lock_down = if start == mino {
        lock_down
    } else {
        lock_down.fell(start.lowest_row())
    };
    let (new_mino, new_lock_down) = (0..times)
        .try_fold((start, first_lock_down), |(current, lock), _| {
            let dropped = CuiMino::fall(current);
            if CuiServices::check_collide(&dropped, board) {
                Err((current, lock))
            } else {
                Ok((dropped, lock.fell(dropped.lowest_row())))
            }
        })
        .unwrap_or_else(|stopped| stopped);
    let grounded = CuiServices::check_collide(&CuiMino::fall(new_mino), board);
    let (new_lock_down, locked) = new_lock_down.tick(grounded, delta, delay);
    (new_mino, new_lock_down, locked)
}
