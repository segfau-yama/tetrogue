use super::BevyCollisionService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::rotation::RotationService;

/// SRS の回転。壁蹴りの候補を順に試す。状態は持たない。
/// 壁蹴りの候補は、回転前→回転後の向きごとに (x, y) を順に試す。x は右が正、y は上が正。
/// 北・東・南・西を SRS の 0・R・2・L とする。時計回りの4通りを `rotate_cw`、反時計回りの4通りを `rotate_ccw` に書く。
/// O は、その場だけを試す。180度回転に表はないので、壁蹴りをしない。
pub struct BevySuperRotationService;

impl RotationService for BevySuperRotationService {
    type Mino = Mino;
    type Board = Board;

    fn rotate_cw(mino: Mino, board: &Board) -> Mino {
        use Direction::{East, North, South, West};
        let rotated = <Mino as MinoModel>::rotate_cw(mino);
        let kicks: &[(i32, i32)] = match (mino.kind(), mino.direction()) {
            (MinoKind::O, _) => &[(0, 0)],
            (MinoKind::I, North) => &[(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
            (MinoKind::I, East) => &[(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
            (MinoKind::I, South) => &[(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
            (MinoKind::I, West) => &[(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
            (_, North) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
            (_, East) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
            (_, South) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
            (_, West) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
        };
        kicks
            .iter()
            .map(|&(dx, dy)| {
                Mino::new(
                    rotated.kind(),
                    Index {
                        i: rotated.index().i - dy,
                        j: rotated.index().j + dx,
                    },
                    rotated.direction(),
                    rotated.state(),
                )
            })
            .find(|candidate| !BevyCollisionService::check_collide(candidate, board))
            .unwrap_or(mino)
    }

    fn rotate_ccw(mino: Mino, board: &Board) -> Mino {
        use Direction::{East, North, South, West};
        let rotated = <Mino as MinoModel>::rotate_ccw(mino);
        let kicks: &[(i32, i32)] = match (mino.kind(), mino.direction()) {
            (MinoKind::O, _) => &[(0, 0)],
            (MinoKind::I, East) => &[(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
            (MinoKind::I, South) => &[(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
            (MinoKind::I, West) => &[(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
            (MinoKind::I, North) => &[(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
            (_, East) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
            (_, South) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
            (_, West) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
            (_, North) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
        };
        kicks
            .iter()
            .map(|&(dx, dy)| {
                Mino::new(
                    rotated.kind(),
                    Index {
                        i: rotated.index().i - dy,
                        j: rotated.index().j + dx,
                    },
                    rotated.direction(),
                    rotated.state(),
                )
            })
            .find(|candidate| !BevyCollisionService::check_collide(candidate, board))
            .unwrap_or(mino)
    }

    fn rotate_half(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(mino));
        if BevyCollisionService::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }
}
