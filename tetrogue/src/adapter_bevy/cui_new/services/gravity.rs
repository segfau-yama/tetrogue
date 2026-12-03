use super::CuiServices;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::placement::PlacementService;
use std::time::Duration;

/// 操作中のミノが接地しているか(1マス落とすと、盤面と重なるか)。
pub fn is_grounded(board: &CuiBoard, mino: CuiMino) -> bool {
    CuiServices::check_collide(&CuiMino::fall(mino), board)
}

/// 操作中のミノを `times` マス落とし、接地していれば、ロックダウンのタイマーを進める。
/// 戻り値は (新しいミノ, 固定するか)。固定するかは、`PlacementService::lock` が `Some` を返すかで決める。
/// `to_ground` が真なら、先に着地まで落とす。落とせなくなったところで止める。
/// `delta` は実時間で、接地しているときだけ `tick_lock_down` に渡す。接地していなければ、タイマーは進めず、固定もしない。
pub fn fall(
    board: &CuiBoard,
    mino: CuiMino,
    to_ground: bool,
    times: u32,
    delta: Duration,
) -> (CuiMino, bool) {
    let start = if to_ground {
        CuiServices::ghost(mino, board)
    } else {
        mino
    };
    let fallen = (0..times)
        .try_fold(start, |current, _| {
            let dropped = CuiMino::fall(current);
            if CuiServices::check_collide(&dropped, board) {
                Err(current)
            } else {
                Ok(dropped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    if !is_grounded(board, fallen) {
        return (fallen, false);
    }
    let ticked = CuiMino::tick_lock_down(fallen, delta);
    let locked = CuiServices::lock(&ticked, board.clone()).is_some();
    (ticked, locked)
}
