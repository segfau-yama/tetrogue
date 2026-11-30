use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::last_operation::LastOperation;
use crate::adapter_bevy::core::models::mino::{Direction, Mino, MinoKind};
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::tetris_core::services::spin::SpinService;

/// 盤面の (i, j) が埋まっているか。左右の壁と床は埋まっているものとし、盤面の上端より上は空きとする。
fn filled(board: &Board, i: i32, j: i32) -> bool {
    if j < 0 || j >= board.width as i32 || i >= board.cells.len() as i32 {
        true
    } else if i < 0 {
        false
    } else {
        board.cells[i as usize][j as usize] != Cell::Empty
    }
}

/// T-Spin の判定。状態は持たない。
pub struct BevySpinService;

impl SpinService for BevySpinService {
    type Board = Board;
    type Mino = Mino;
    type Operation = LastOperation;
    type Spin = TSpin;

    fn rotated(operation: LastOperation, before: &Mino, after: &Mino) -> LastOperation {
        if before == after {
            operation
        } else {
            // 5番目の候補は、横に1、縦に2動く。その場の回転では `index` は変わらない。
            let (di, dj) = (
                (after.index.i - before.index.i).abs(),
                (after.index.j - before.index.j).abs(),
            );
            LastOperation::Rotation {
                fifth_kick: di == 2 && dj == 1,
            }
        }
    }

    fn moved(operation: LastOperation, before: &Mino, after: &Mino) -> LastOperation {
        if before.index == after.index {
            operation
        } else {
            LastOperation::None
        }
    }

    fn judge(board: &Board, mino: &Mino, operation: &LastOperation) -> TSpin {
        let LastOperation::Rotation { fifth_kick } = *operation else {
            return TSpin::None;
        };
        if mino.kind != MinoKind::T {
            return TSpin::None;
        }
        let (i, j) = (mino.index.i, mino.index.j);
        let top_left = filled(board, i, j);
        let top_right = filled(board, i, j + 2);
        let bottom_right = filled(board, i + 2, j + 2);
        let bottom_left = filled(board, i + 2, j);
        let corners = [top_left, top_right, bottom_right, bottom_left];
        if corners.iter().filter(|&&corner| corner).count() < 3 {
            return TSpin::None;
        }
        // 前側は T の突き出たマスの両隣。
        let (front_a, front_b) = match mino.direction {
            Direction::North => (top_left, top_right),
            Direction::East => (top_right, bottom_right),
            Direction::South => (bottom_right, bottom_left),
            Direction::West => (bottom_left, top_left),
        };
        if (front_a && front_b) || fifth_kick {
            TSpin::Full
        } else {
            TSpin::Mini
        }
    }
}
