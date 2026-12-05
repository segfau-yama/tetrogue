use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::game::core::services::collision::Collision;
use crate::game::core::services::logic::mino::MinoService;
use tetris_core::logic::mino::MinoLogic;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::rotation::RotationService;

/// SRS(スーパーローテーションシステム)の回転。回転したあと、壁蹴りの候補を順に試す。状態は持たない。
/// どのメソッドも、置ける候補がなければ、受け取ったミノをそのまま返す。
///
/// 北・東・南・西は、SRS の 0・R・2・L。O は形が変わらないので、その場だけを試す。
/// 180度回転は、ガイドラインに表がないので、壁蹴りをしない(`NormalRotation` と同じ)。
pub struct SrsRotation;

impl RotationService for SrsRotation {
    type Mino = Mino;
    type Board = Board;

    fn rotate_cw(mino: Mino, board: &Board) -> Mino {
        kicked(mino, MinoService::rotate_cw(mino), board)
    }

    fn rotate_ccw(mino: Mino, board: &Board) -> Mino {
        kicked(mino, MinoService::rotate_ccw(mino), board)
    }

    fn rotate_half(mino: Mino, board: &Board) -> Mino {
        let rotated = MinoService::rotate_cw(MinoService::rotate_cw(mino));
        if Collision::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }
}

/// 回転したミノ `rotated` を、壁蹴りの候補の順にずらして、最初に置ける位置のミノを返す。置けなければ `mino`。
/// 表の `(x, y)` は x が右、y が上に正の値。このゲームの座標は行が下に増えるので、行は `y` を引く。
fn kicked(mino: Mino, rotated: Mino, board: &Board) -> Mino {
    kicks(mino.kind(), mino.direction(), rotated.direction())
        .iter()
        .map(|&(x, y)| {
            Mino::new(
                rotated.kind(),
                Index {
                    i: rotated.index().i - y,
                    j: rotated.index().j + x,
                },
                rotated.direction(),
                rotated.lock_down(),
            )
        })
        .find(|candidate| !Collision::check_collide(candidate, board))
        .unwrap_or(mino)
}

/// 向き `from` から `to` への回転で試す、壁蹴りの候補(`(x, y)`、x が右、y が上に正)。先頭は、その場。
/// ガイドラインの SRS の表。J・L・S・T・Z は共通で、I だけ別。
#[rustfmt::skip]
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
        // 90度の回転以外(同じ向き、180度)は、その場だけ。
        _ => &[(0, 0)],
    }
}
