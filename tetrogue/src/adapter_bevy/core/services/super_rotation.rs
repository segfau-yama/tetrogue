use super::normal_rotation::rotate_or_keep;
use super::{BevyCollisionService, BevyNormalRotationService};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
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

/// SRS の回転。壁蹴りの候補を順に試す。状態は持たない。
pub struct BevySuperRotationService;

impl RotationService for BevySuperRotationService {
    type Mino = Mino;
    type Board = Board;

    /// 回転前の向きは、ミノが記録している(`last_rotation`)。回転の記録がなければ、そのまま返す。
    fn super_rotation(mino: Mino, board: &Board) -> Mino {
        let Some(from) = mino.last_rotation else {
            return mino;
        };
        kicks(mino.kind, from, mino.direction)
            .iter()
            .map(|&(dx, dy)| Mino {
                index: Index {
                    i: mino.index.i - dy,
                    j: mino.index.j + dx,
                },
                ..mino
            })
            .find(|candidate| !BevyCollisionService::check_collide(candidate, board))
            .unwrap_or(mino)
    }
}

impl BevySuperRotationService {
    /// 時計回りに回し、壁蹴りを試す。回転できなければ、受け取ったミノをそのまま返す。
    pub fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        let rotated = Self::super_rotation(<Mino as MinoModel>::rotate_cw(mino), board);
        rotate_or_keep(board, mino, rotated)
    }

    /// 反時計回りに回し、壁蹴りを試す。回転できなければ、受け取ったミノをそのまま返す。
    pub fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        let rotated = Self::super_rotation(<Mino as MinoModel>::rotate_ccw(mino), board);
        rotate_or_keep(board, mino, rotated)
    }

    /// 180度回転の壁蹴りはないので、通常の回転と同じにする。
    pub fn rotate_half(board: &Board, mino: Mino) -> Mino {
        BevyNormalRotationService::rotate_half(board, mino)
    }
}
