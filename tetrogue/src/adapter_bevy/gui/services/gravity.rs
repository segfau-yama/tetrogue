use super::GuiServices;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiLockDown, GuiMino};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::placement::PlacementService;
use std::time::Duration;

/// 操作中のミノを `times` マス落とし、接地後の猶予を進める。戻り値は (新しいミノ, 新しい猶予, 固定するか)。
/// `to_ground` が真なら、先に着地まで落とす。落とせなくなったところで止める。
/// `delta` は実時間で、接地していれば、ロックタイマーを `delta` 進めて `delay` に達したら固定する。
pub fn fall(
    board: &GuiBoard,
    mino: GuiMino,
    lock_down: GuiLockDown,
    to_ground: bool,
    times: u32,
    delta: Duration,
    delay: Duration,
) -> (GuiMino, GuiLockDown, bool) {
    let start = if to_ground {
        GuiServices::ghost(mino, board)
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
            let dropped = GuiMino::fall(current);
            if GuiServices::is_valid(board, &dropped) {
                Ok((dropped, lock.fell(dropped.lowest_row())))
            } else {
                Err((current, lock))
            }
        })
        .unwrap_or_else(|stopped| stopped);
    let grounded = !GuiServices::is_valid(board, &GuiMino::soft_drop(new_mino));
    let (new_lock_down, locked) = new_lock_down.tick(grounded, delta, delay);
    (new_mino, new_lock_down, locked)
}
