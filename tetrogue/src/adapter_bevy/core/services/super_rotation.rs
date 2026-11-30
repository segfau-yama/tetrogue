use super::{BevyNormalRotationService, BevyPlacementService};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::tetris_core::models::mino::MinoService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;

/// SRS の壁蹴りの候補。回転前→回転後の向きごとに、(x, y) を順に試す。
/// x は右が正、y は上が正。北・東・南・西を SRS の 0・R・2・L とする。
/// 90度回転以外の組み合わせと O は、その場だけを試す。
fn kicks(kind: MinoKind, from: Direction, to: Direction) -> &'static [(i32, i32)] {
    use Direction::{East, North, South, West};
    match (kind, from, to) {
        (MinoKind::O, _, _) => &[(0, 0)],
        (MinoKind::I, North, East) => &[(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
        (MinoKind::I, East, North) => &[(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
        (MinoKind::I, East, South) => &[(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
        (MinoKind::I, South, East) => &[(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
        (MinoKind::I, South, West) => &[(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
        (MinoKind::I, West, South) => &[(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
        (MinoKind::I, West, North) => &[(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
        (MinoKind::I, North, West) => &[(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
        (_, North, East) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
        (_, East, North) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
        (_, East, South) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
        (_, South, East) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
        (_, South, West) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
        (_, West, South) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
        (_, West, North) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
        (_, North, West) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
        _ => &[(0, 0)],
    }
}

/// 回転済みのミノを候補の順にずらし、最初に置けたものを返す。どれも置けなければ `mino` を返す。
fn kick(board: &Board, mino: Mino, rotated: Mino) -> Mino {
    kicks(mino.kind, mino.direction, rotated.direction)
        .iter()
        .map(|&(dx, dy)| Mino {
            index: Index {
                i: rotated.index.i - dy,
                j: rotated.index.j + dx,
            },
            ..rotated
        })
        .find(|candidate| BevyPlacementService::is_valid(board, candidate))
        .unwrap_or(mino)
}

/// SRS の回転。壁蹴りの候補を順に試す。状態は持たない。
pub struct BevySuperRotationService;

impl RotationService for BevySuperRotationService {
    type Board = Board;
    type Mino = Mino;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        kick(board, mino, MinoService::rotate_cw(mino))
    }

    fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        kick(board, mino, MinoService::rotate_ccw(mino))
    }

    /// 180度回転の壁蹴りはないので、通常の回転と同じにする。
    fn rotate_half(board: &Board, mino: Mino) -> Mino {
        BevyNormalRotationService::rotate_half(board, mino)
    }
}
