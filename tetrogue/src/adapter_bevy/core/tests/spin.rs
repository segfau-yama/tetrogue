use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::last_operation::LastOperation;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::adapter_bevy::core::services::{
    BevyPlacementService, BevyScoreService, BevySpinService, BevySuperRotationService,
};
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;
use crate::tetris_core::services::score::ScoreService;
use crate::tetris_core::services::spin::SpinService;
use Direction::{East, North, South, West};

const ROTATED: LastOperation = LastOperation::Rotation { fifth_kick: false };
const KICKED: LastOperation = LastOperation::Rotation { fifth_kick: true };

fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino {
        kind,
        index: Index { i, j },
        direction,
    }
}

/// `filled` のマスだけを埋めた盤面。
fn board_with(width: usize, height: usize, hidden: usize, filled: &[Index]) -> Board {
    let cells = (0..height as i32)
        .map(|i| {
            (0..width as i32)
                .map(|j| {
                    if filled.contains(&Index { i, j }) {
                        Cell::Mino(MinoKind::Z)
                    } else {
                        Cell::Empty
                    }
                })
                .collect()
        })
        .collect();
    Board {
        cells,
        ..Board::new(width, height - hidden, hidden)
    }
}

/// `open` のマス以外をすべて埋めた盤面。
fn filled_except(width: usize, height: usize, open: &[Index]) -> Board {
    let cells = (0..height as i32)
        .map(|i| {
            (0..width as i32)
                .map(|j| {
                    if open.contains(&Index { i, j }) {
                        Cell::Empty
                    } else {
                        Cell::Mino(MinoKind::Z)
                    }
                })
                .collect()
        })
        .collect();
    Board {
        cells,
        ..Board::new(width, height, 0)
    }
}

/// T(index が (2, 2))の斜め4マス。左上、右上、右下、左下の順。
const CORNERS: [Index; 4] = [
    Index { i: 2, j: 2 },
    Index { i: 2, j: 4 },
    Index { i: 4, j: 4 },
    Index { i: 4, j: 2 },
];

/// 向きごとの前側の角(`CORNERS` の添字)。
fn front(direction: Direction) -> [usize; 2] {
    match direction {
        North => [0, 1],
        East => [1, 2],
        South => [2, 3],
        West => [3, 0],
    }
}

/// 角のうち `mask` のビットが立っているものだけを埋めた盤面で判定する。
fn judge_with_corners(direction: Direction, mask: usize, operation: LastOperation) -> TSpin {
    let filled: Vec<Index> = (0..4)
        .filter(|bit| mask & (1 << bit) != 0)
        .map(|bit| CORNERS[bit])
        .collect();
    let board = board_with(7, 7, 0, &filled);
    BevySpinService::judge(&board, &mino(MinoKind::T, 2, 2, direction), &operation)
}

#[test]
fn all_corner_combinations_in_all_four_directions() {
    for direction in [North, East, South, West] {
        for mask in 0..16usize {
            let count = mask.count_ones();
            let front_filled = front(direction)
                .iter()
                .filter(|&&corner| mask & (1 << corner) != 0)
                .count();
            let expected = match (count, front_filled) {
                (0..=2, _) => TSpin::None,
                (_, 2) => TSpin::Full,
                _ => TSpin::Mini,
            };
            assert_eq!(
                judge_with_corners(direction, mask, ROTATED),
                expected,
                "{direction:?} {mask:04b}"
            );
        }
    }
}

#[test]
fn front_and_back_examples_in_each_direction() {
    // 前側が1つだけ(後ろ側は2つとも埋まっている)なら Mini。
    // North: 前側は左上・右上、後ろ側は右下・左下。
    assert_eq!(judge_with_corners(North, 0b1110, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(North, 0b1101, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(North, 0b1011, ROTATED), TSpin::Full);
    // East: 前側は右上・右下。
    assert_eq!(judge_with_corners(East, 0b1101, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(East, 0b1011, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(East, 0b0111, ROTATED), TSpin::Full);
    // South: 前側は右下・左下。
    assert_eq!(judge_with_corners(South, 0b1011, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(South, 0b0111, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(South, 0b1110, ROTATED), TSpin::Full);
    // West: 前側は左下・左上。
    assert_eq!(judge_with_corners(West, 0b0111, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(West, 0b1110, ROTATED), TSpin::Mini);
    assert_eq!(judge_with_corners(West, 0b1101, ROTATED), TSpin::Full);
}

#[test]
fn two_corners_are_not_a_spin_and_four_are_a_full_spin() {
    for direction in [North, East, South, West] {
        assert_eq!(judge_with_corners(direction, 0b0011, ROTATED), TSpin::None);
        assert_eq!(judge_with_corners(direction, 0b1111, ROTATED), TSpin::Full);
    }
}

#[test]
fn the_fifth_kick_turns_a_mini_into_a_full_spin_but_not_a_non_spin() {
    for direction in [North, East, South, West] {
        for mask in 0..16usize {
            let plain = judge_with_corners(direction, mask, ROTATED);
            let kicked = judge_with_corners(direction, mask, KICKED);
            let expected = if plain == TSpin::None {
                TSpin::None
            } else {
                TSpin::Full
            };
            assert_eq!(kicked, expected, "{direction:?} {mask:04b}");
        }
    }
}

#[test]
fn without_a_rotation_there_is_no_spin() {
    for direction in [North, East, South, West] {
        assert_eq!(
            judge_with_corners(direction, 0b1111, LastOperation::None),
            TSpin::None
        );
    }
}

#[test]
fn only_t_can_spin() {
    let filled = CORNERS;
    let board = board_with(7, 7, 0, &filled);
    for kind in MinoKind::ALL
        .into_iter()
        .filter(|&kind| kind != MinoKind::T)
    {
        assert_eq!(
            BevySpinService::judge(&board, &mino(kind, 2, 2, North), &KICKED),
            TSpin::None,
            "{kind:?}"
        );
    }
}

#[test]
fn walls_and_the_floor_count_as_filled() {
    // 左の壁: East の T は j = -1 に置ける。左上・左下が壁で、右上だけ埋めれば 3 つになる。
    let left = board_with(6, 6, 0, &[Index { i: 2, j: 1 }]);
    let east_at_left = mino(MinoKind::T, 2, -1, East);
    assert!(BevyPlacementService::is_valid(&left, &east_at_left));
    assert_eq!(
        BevySpinService::judge(&left, &east_at_left, &ROTATED),
        TSpin::Mini
    );
    let left_both = board_with(6, 6, 0, &[Index { i: 2, j: 1 }, Index { i: 4, j: 1 }]);
    assert_eq!(
        BevySpinService::judge(&left_both, &east_at_left, &ROTATED),
        TSpin::Full
    );
    // 壁だけでは 2 つで、T-Spin ではない。
    assert_eq!(
        BevySpinService::judge(&board_with(6, 6, 0, &[]), &east_at_left, &ROTATED),
        TSpin::None
    );
    // 右の壁: West の T は j = width - 2 に置ける。
    let right = board_with(6, 6, 0, &[Index { i: 4, j: 4 }]);
    let west_at_right = mino(MinoKind::T, 2, 4, West);
    assert!(BevyPlacementService::is_valid(&right, &west_at_right));
    assert_eq!(
        BevySpinService::judge(&right, &west_at_right, &ROTATED),
        TSpin::Mini
    );
    // 床: North の T が最下段にあるとき、下の角は床で埋まっている。
    let floor = board_with(6, 6, 0, &[Index { i: 4, j: 1 }]);
    let north_on_floor = mino(MinoKind::T, 4, 1, North);
    assert!(BevyPlacementService::is_valid(&floor, &north_on_floor));
    assert_eq!(
        BevySpinService::judge(&floor, &north_on_floor, &ROTATED),
        TSpin::Mini
    );
    let floor_both = board_with(6, 6, 0, &[Index { i: 4, j: 1 }, Index { i: 4, j: 3 }]);
    assert_eq!(
        BevySpinService::judge(&floor_both, &north_on_floor, &ROTATED),
        TSpin::Full
    );
}

#[test]
fn above_the_top_of_the_board_is_empty() {
    // South の T を i = -1 に置くと、上の角(i = -1)は盤面の上で、空きとして数える。
    let both_below = board_with(6, 6, 0, &[Index { i: 1, j: 1 }, Index { i: 1, j: 3 }]);
    let south = mino(MinoKind::T, -1, 1, South);
    assert!(BevyPlacementService::is_valid(&both_below, &south));
    assert_eq!(
        BevySpinService::judge(&both_below, &south, &ROTATED),
        TSpin::None
    );
    // 同じ形を 1 行下げて、上の角も埋めると T-Spin になる。
    let lowered = board_with(
        6,
        6,
        0,
        &[
            Index { i: 0, j: 1 },
            Index { i: 0, j: 3 },
            Index { i: 2, j: 1 },
            Index { i: 2, j: 3 },
        ],
    );
    assert_eq!(
        BevySpinService::judge(&lowered, &mino(MinoKind::T, 0, 1, South), &ROTATED),
        TSpin::Full
    );
}

// --- 最後の操作の記録 ---

#[test]
fn a_successful_rotation_is_recorded_and_a_failed_one_changes_nothing() {
    let before = mino(MinoKind::T, 5, 3, North);
    let after = mino(MinoKind::T, 5, 3, East);
    for previous in [LastOperation::None, ROTATED, KICKED] {
        assert_eq!(BevySpinService::rotated(previous, &before, &after), ROTATED);
        assert_eq!(
            BevySpinService::rotated(previous, &before, &before),
            previous
        );
    }
}

#[test]
fn half_turns_count_as_rotations() {
    let before = mino(MinoKind::T, 5, 3, North);
    let after = mino(MinoKind::T, 5, 3, South);
    assert_eq!(
        BevySpinService::rotated(LastOperation::None, &before, &after),
        ROTATED
    );
}

#[test]
fn only_a_shift_of_two_rows_and_one_column_is_the_fifth_kick() {
    let before = mino(MinoKind::T, 5, 3, North);
    for (di, dj, expected) in [
        (2, 1, true),
        (2, -1, true),
        (-2, 1, true),
        (-2, -1, true),
        (0, 0, false),
        (1, 0, false),
        (-1, 1, false),
        (1, 1, false),
        (2, 0, false),
        (0, 1, false),
        (1, 2, false),
        (2, 2, false),
    ] {
        let after = mino(MinoKind::T, 5 + di, 3 + dj, East);
        assert_eq!(
            BevySpinService::rotated(LastOperation::None, &before, &after),
            LastOperation::Rotation {
                fifth_kick: expected
            },
            "({di}, {dj})"
        );
    }
}

#[test]
fn moving_clears_the_record_and_standing_still_keeps_it() {
    let before = mino(MinoKind::T, 5, 3, East);
    for (di, dj) in [(0, 1), (0, -1), (1, 0), (3, 0), (0, 4)] {
        let after = mino(MinoKind::T, 5 + di, 3 + dj, East);
        for previous in [ROTATED, KICKED] {
            assert_eq!(
                BevySpinService::moved(previous, &before, &after),
                LastOperation::None,
                "({di}, {dj})"
            );
        }
    }
    for previous in [LastOperation::None, ROTATED, KICKED] {
        assert_eq!(BevySpinService::moved(previous, &before, &before), previous);
    }
}

#[test]
fn several_rotations_keep_the_last_record() {
    // 1 回の更新で複数回転しても、回転 1 回ごとに前後を比べるので、最後の成功した回転が残る。
    let start = mino(MinoKind::T, 5, 3, North);
    let kicked = mino(MinoKind::T, 7, 2, East);
    let after_kick = BevySpinService::rotated(LastOperation::None, &start, &kicked);
    assert_eq!(after_kick, KICKED);
    let in_place = mino(MinoKind::T, 7, 2, South);
    assert_eq!(
        BevySpinService::rotated(after_kick, &kicked, &in_place),
        ROTATED
    );
    // 失敗した回転は記録を変えない。
    assert_eq!(
        BevySpinService::rotated(after_kick, &kicked, &kicked),
        KICKED
    );
}

// --- 実際の SRS の壁蹴り ---

/// T-Spin Triple の盤面。North の T (1, 2) を時計回りに回すと、5番目の候補で East の (3, 1) に入る。
/// 3、4、5 行目が、T のマス以外すべて埋まっている。`open_front` が真なら、前側の角 (5, 3) を空ける。
fn triple_board(open_front: bool) -> Board {
    let start = mino(MinoKind::T, 1, 2, North).cells();
    let goal = mino(MinoKind::T, 3, 1, East).cells();
    let corner = [Index { i: 5, j: 3 }];
    let open: Vec<Index> = start
        .into_iter()
        .chain(goal)
        .chain(corner.into_iter().filter(|_| open_front))
        // 3 行以外が揃わないように、上と下の行を 1 マスずつ空けておく。
        .chain([
            Index { i: 0, j: 0 },
            Index { i: 6, j: 0 },
            Index { i: 7, j: 0 },
        ])
        .collect();
    filled_except(6, 8, &open)
}

#[test]
fn a_real_srs_t_spin_triple_uses_the_fifth_kick() {
    let board = triple_board(false);
    let before = mino(MinoKind::T, 1, 2, North);
    assert!(BevyPlacementService::is_valid(&board, &before));
    let after = BevySuperRotationService::rotate_cw(&board, before);
    assert_eq!(after, mino(MinoKind::T, 3, 1, East));
    let operation = BevySpinService::rotated(LastOperation::None, &before, &after);
    assert_eq!(operation, KICKED);
    let spin = BevySpinService::judge(&board, &after, &operation);
    assert_eq!(spin, TSpin::Full);
    // 固定すると 3 ライン消え、T-Spin Triple の 1600 点になる。
    let locked = BevyPlacementService::lock(board, &after);
    let (score, _, result) =
        BevyScoreService::lock(Default::default(), Default::default(), &locked, &spin);
    assert_eq!((result.lines, result.spin), (3, TSpin::Full));
    assert_eq!(score.0, 1600);
}

#[test]
fn the_same_kick_is_a_full_spin_even_when_only_one_front_corner_is_filled() {
    let board = triple_board(true);
    let before = mino(MinoKind::T, 1, 2, North);
    let after = BevySuperRotationService::rotate_cw(&board, before);
    assert_eq!(after, mino(MinoKind::T, 3, 1, East));
    let operation = BevySpinService::rotated(LastOperation::None, &before, &after);
    assert_eq!(operation, KICKED);
    // 角は 3 つ埋まっていて、前側(右上・右下)は右上だけ。5 番目の候補なので Mini ではなく T-Spin。
    assert_eq!(
        BevySpinService::judge(&board, &after, &operation),
        TSpin::Full
    );
    // 同じ盤面と位置でも、5 番目の候補でなければ Mini。
    assert_eq!(
        BevySpinService::judge(&board, &after, &ROTATED),
        TSpin::Mini
    );
}

#[test]
fn an_earlier_kick_is_not_the_fifth_kick() {
    // 床に接した T を、1 番目の候補(その場)で回す。
    let board = board_with(
        6,
        6,
        0,
        &[
            Index { i: 3, j: 1 },
            Index { i: 3, j: 3 },
            Index { i: 5, j: 1 },
        ],
    );
    let before = mino(MinoKind::T, 3, 1, North);
    let after = BevySuperRotationService::rotate_cw(&board, before);
    assert_ne!(after, before);
    let operation = BevySpinService::rotated(LastOperation::None, &before, &after);
    assert_eq!(operation, ROTATED);
}
