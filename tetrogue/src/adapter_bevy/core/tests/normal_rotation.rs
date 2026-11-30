use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::tetris_core::services::rotation::RotationService;
use Direction::{East, North, South, West};

fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino {
        direction,
        ..Mino::new(kind, Index { i, j })
    }
}

#[test]
fn rotates_in_three_directions_when_space_is_free() {
    let board = Board::new(6, 6, 0);
    let start = mino(MinoKind::T, 2, 2, North);
    assert_eq!(
        BevyNormalRotationService::rotate_cw(&board, start).direction,
        East
    );
    assert_eq!(
        BevyNormalRotationService::rotate_ccw(&board, start).direction,
        West
    );
    assert_eq!(
        BevyNormalRotationService::rotate_half(&board, start).direction,
        South
    );
}

#[test]
fn does_not_kick_where_super_rotation_does() {
    // 東向きの T が左壁際。時計回りは、SRS なら壁蹴りで回れるが、通常の回転では回れない。
    let board = Board::new(6, 6, 0);
    let start = mino(MinoKind::T, 2, -1, East);
    assert_ne!(BevySuperRotationService::rotate_cw(&board, start), start);
    assert_eq!(BevyNormalRotationService::rotate_cw(&board, start), start);
}
