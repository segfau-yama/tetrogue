use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::score::{Chain, LockScore, Score};
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::adapter_bevy::core::services::BevyScoreService;
use crate::tetris_core::services::score::ScoreService;
use TSpin::{Full, Mini};

const NONE: TSpin = TSpin::None;

/// 幅 4 の盤面。下から `full` 行が揃っていて、`leftover` が真なら、その上の行に 1 マス残る。
/// `hidden_leftover` が真なら、一番上の行(隠し行)に 1 マス残る。
fn board(full: usize, leftover: bool, hidden_leftover: bool) -> Board {
    let cells = (0..6)
        .map(|row| {
            let from_bottom = 5 - row;
            let line = if from_bottom < full {
                vec![Cell::Mino(MinoKind::Z); 4]
            } else if (leftover && from_bottom == full) || (hidden_leftover && row == 0) {
                vec![
                    Cell::Mino(MinoKind::Z),
                    Cell::Empty,
                    Cell::Empty,
                    Cell::Empty,
                ]
            } else {
                vec![Cell::Empty; 4]
            };
            line
        })
        .collect();
    Board {
        cells,
        ..Board::new(4, 4, 2)
    }
}

/// 1 回の固定。(T-Spin、消えるライン数、最後に 1 マス残るか)。
type Step = (TSpin, usize, bool);

/// 順に固定したときの結果と、最後のスコア・連続の状態。
fn play(chain: Chain, steps: &[Step]) -> (Vec<LockScore>, Score, Chain) {
    steps.iter().fold(
        (Vec::new(), Score(0), chain),
        |(results, score, chain), &(spin, lines, leftover)| {
            let (score, chain, result) =
                BevyScoreService::lock(score, chain, &board(lines, leftover, false), &spin);
            ([results, vec![result]].concat(), score, chain)
        },
    )
}

fn points(chain: Chain, steps: &[Step]) -> Vec<u64> {
    play(chain, steps)
        .0
        .iter()
        .map(|result| result.points)
        .collect()
}

fn fresh() -> Chain {
    Chain::default()
}

#[test]
fn line_clear_table() {
    for (lines, expected) in [(0, 0), (1, 100), (2, 300), (3, 500), (4, 800)] {
        assert_eq!(
            points(fresh(), &[(NONE, lines, true)]),
            [expected],
            "{lines}"
        );
    }
}

#[test]
fn t_spin_mini_table() {
    for (lines, expected) in [(0, 100), (1, 200), (2, 400)] {
        assert_eq!(
            points(fresh(), &[(Mini, lines, true)]),
            [expected],
            "{lines}"
        );
    }
}

#[test]
fn t_spin_table() {
    for (lines, expected) in [(0, 400), (1, 800), (2, 1200), (3, 1600)] {
        assert_eq!(
            points(fresh(), &[(Full, lines, true)]),
            [expected],
            "{lines}"
        );
    }
}

#[test]
fn impossible_spin_line_counts_stay_on_the_last_table_entry() {
    assert_eq!(points(fresh(), &[(Mini, 3, true)]), [400]);
    assert_eq!(points(fresh(), &[(Full, 4, true)]), [1600]);
}

#[test]
fn result_reports_what_happened() {
    let (results, score, chain) = play(fresh(), &[(Full, 2, true)]);
    assert_eq!(
        results,
        [LockScore {
            spin: Full,
            lines: 2,
            back_to_back: false,
            ren: 0,
            perfect_clear: false,
            points: 1200,
        }]
    );
    assert_eq!(score, Score(1200));
    assert_eq!(
        chain,
        Chain {
            back_to_back: true,
            combo: 1
        }
    );
}

// --- Back-to-Back ---

#[test]
fn back_to_back_starts_with_the_second_eligible_clear() {
    let (results, _, _) = play(fresh(), &[(NONE, 4, true), (NONE, 4, true)]);
    assert!(!results[0].back_to_back && results[1].back_to_back);
    // 1 回目は 800、2 回目は 1.5 倍の 1200 に REN 1 の 50 を足す。
    assert_eq!(
        results.iter().map(|r| r.points).collect::<Vec<_>>(),
        [800, 1250]
    );
}

#[test]
fn back_to_back_continues_with_spins_and_quads_mixed() {
    // Quad のあとの T-Spin Double は 1200 * 1.5 = 1800、REN 1 で 50。
    assert_eq!(
        points(fresh(), &[(NONE, 4, true), (Full, 2, true)]),
        [800, 1850]
    );
    // T-Spin Single のあとの T-Spin Single は 800 * 1.5 = 1200、REN 1 で 50。
    assert_eq!(
        points(fresh(), &[(Full, 1, true), (Full, 1, true)]),
        [800, 1250]
    );
    // Mini も対象。
    assert_eq!(
        points(fresh(), &[(Mini, 1, true), (Mini, 1, true)]),
        [200, 350]
    );
}

#[test]
fn single_double_triple_break_back_to_back() {
    for lines in 1..=3 {
        let (results, _, chain) = play(fresh(), &[(NONE, 4, true), (NONE, lines, true)]);
        assert!(!results[1].back_to_back);
        assert!(!chain.back_to_back);
        // 続けて Quad を消しても、最初の 1 回なので倍率は付かない(REN は 2)。
        let (after, _, _) = play(
            fresh(),
            &[(NONE, 4, true), (NONE, lines, true), (NONE, 4, true)],
        );
        assert!(!after[2].back_to_back);
        assert_eq!(after[2].points, 800 + 100);
    }
}

#[test]
fn zero_line_spin_and_plain_locks_keep_back_to_back_without_a_multiplier() {
    for (spin, expected) in [(Full, 400), (Mini, 100), (NONE, 0)] {
        let (results, _, chain) = play(fresh(), &[(NONE, 4, true), (spin, 0, true)]);
        assert!(!results[1].back_to_back);
        assert_eq!(results[1].points, expected);
        assert!(chain.back_to_back);
        // 続けて Quad を消すと、倍率が付く(REN は消去が途切れたので 0)。
        let (after, _, _) = play(
            fresh(),
            &[(NONE, 4, true), (spin, 0, true), (NONE, 4, true)],
        );
        assert!(after[2].back_to_back);
        assert_eq!(after[2].points, 1200);
    }
}

#[test]
fn a_non_eligible_lock_before_any_eligible_clear_does_not_start_back_to_back() {
    let (_, _, chain) = play(fresh(), &[(NONE, 0, true), (Full, 0, true)]);
    assert!(!chain.back_to_back);
}

// --- REN ---

#[test]
fn ren_starts_at_zero_and_counts_up_by_fifty() {
    let (results, _, chain) = play(fresh(), &[(NONE, 1, true); 4]);
    assert_eq!(
        results.iter().map(|r| r.ren).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(
        results.iter().map(|r| r.points).collect::<Vec<_>>(),
        [100, 150, 200, 250]
    );
    assert_eq!(chain.combo, 4);
}

#[test]
fn ren_ends_with_a_lock_without_clearing_including_a_zero_line_spin() {
    for (spin, bonus) in [(NONE, 0), (Full, 400), (Mini, 100)] {
        let (results, _, chain) = play(
            fresh(),
            &[
                (NONE, 1, true),
                (NONE, 1, true),
                (spin, 0, true),
                (NONE, 1, true),
            ],
        );
        assert_eq!(results[2].points, bonus);
        assert_eq!(results[2].ren, 0);
        assert_eq!(chain.combo, 1);
        // 途切れたあとの 1 回目は 0 REN。
        assert_eq!((results[3].ren, results[3].points), (0, 100));
    }
}

#[test]
fn zero_line_locks_never_get_a_ren_bonus() {
    let chain = Chain {
        back_to_back: false,
        combo: 5,
    };
    assert_eq!(points(chain, &[(NONE, 0, true)]), [0]);
    assert_eq!(points(chain, &[(Full, 0, true)]), [400]);
}

#[test]
fn ren_is_not_multiplied_by_back_to_back() {
    // REN 3 の Quad は、800 * 1.5 + 50 * 3。
    let chain = Chain {
        back_to_back: true,
        combo: 3,
    };
    assert_eq!(points(chain, &[(NONE, 4, true)]), [1200 + 150]);
}

// --- Perfect Clear ---

#[test]
fn perfect_clear_bonus_for_one_to_four_lines() {
    for (lines, line_points, bonus) in [
        (1, 100, 800),
        (2, 300, 1200),
        (3, 500, 1800),
        (4, 800, 2000),
    ] {
        let (results, _, _) = play(fresh(), &[(NONE, lines, false)]);
        assert!(results[0].perfect_clear, "{lines}");
        assert_eq!(results[0].points, line_points + bonus, "{lines}");
    }
}

#[test]
fn back_to_back_quad_perfect_clear_is_4400_at_zero_ren() {
    let chain = Chain {
        back_to_back: true,
        combo: 0,
    };
    let (results, score, _) = play(chain, &[(NONE, 4, false)]);
    assert!(results[0].perfect_clear && results[0].back_to_back);
    assert_eq!((results[0].ren, results[0].points), (0, 1200 + 3200));
    assert_eq!(score, Score(4400));
}

#[test]
fn back_to_back_bonus_applies_only_to_quads() {
    let chain = Chain {
        back_to_back: true,
        combo: 0,
    };
    // T-Spin Double の PC は、1.5 倍の 1800 に 1200。
    assert_eq!(points(chain, &[(Full, 2, false)]), [1800 + 1200]);
    // 前が途切れていれば、4 ラインでも 2000。
    assert_eq!(points(fresh(), &[(NONE, 4, false)]), [800 + 2000]);
}

#[test]
fn t_spin_perfect_clear_adds_the_bonus_for_the_cleared_lines() {
    assert_eq!(points(fresh(), &[(Full, 1, false)]), [800 + 800]);
    assert_eq!(points(fresh(), &[(Full, 3, false)]), [1600 + 1800]);
    assert_eq!(points(fresh(), &[(Mini, 2, false)]), [400 + 1200]);
}

#[test]
fn blocks_left_anywhere_including_hidden_rows_prevent_a_perfect_clear() {
    let (_, _, result) = BevyScoreService::lock(Score(0), fresh(), &board(4, false, true), &NONE);
    assert!(!result.perfect_clear);
    assert_eq!(result.points, 800);
    let (_, _, result) = BevyScoreService::lock(Score(0), fresh(), &board(4, true, false), &NONE);
    assert!(!result.perfect_clear);
    assert_eq!(result.points, 800);
}

#[test]
fn a_perfect_clear_needs_a_cleared_line() {
    let (_, _, result) = BevyScoreService::lock(Score(0), fresh(), &board(0, false, false), &NONE);
    assert!(!result.perfect_clear);
    assert_eq!(result.points, 0);
}

#[test]
fn perfect_clear_combines_with_ren() {
    let chain = Chain {
        back_to_back: false,
        combo: 2,
    };
    // 300 + REN 2 の 100 + PC 1200。
    assert_eq!(points(chain, &[(NONE, 2, false)]), [300 + 100 + 1200]);
}

// --- ドロップ ---

fn t_at(i: i32) -> Mino {
    Mino {
        kind: MinoKind::T,
        index: Index { i, j: 3 },
        direction: Direction::North,
    }
}

#[test]
fn soft_drop_is_one_point_per_cell_and_hard_drop_two() {
    assert_eq!(
        BevyScoreService::soft_drop(Score(10), &t_at(3), &t_at(6)),
        Score(13)
    );
    assert_eq!(
        BevyScoreService::hard_drop(Score(10), &t_at(3), &t_at(8)),
        Score(20)
    );
}

#[test]
fn a_drop_of_zero_cells_or_upward_adds_nothing() {
    assert_eq!(
        BevyScoreService::soft_drop(Score(10), &t_at(3), &t_at(3)),
        Score(10)
    );
    assert_eq!(
        BevyScoreService::hard_drop(Score(10), &t_at(3), &t_at(3)),
        Score(10)
    );
    assert_eq!(
        BevyScoreService::hard_drop(Score(10), &t_at(5), &t_at(3)),
        Score(10)
    );
}

// --- 上限 ---

#[test]
fn score_saturates() {
    assert_eq!(Score(u64::MAX - 10).added(800), Score(u64::MAX));
    assert_eq!(Score(u64::MAX).added(1), Score(u64::MAX));
    assert_eq!(
        BevyScoreService::hard_drop(Score(u64::MAX - 1), &t_at(0), &t_at(10)),
        Score(u64::MAX)
    );
    assert_eq!(
        BevyScoreService::soft_drop(Score(u64::MAX), &t_at(0), &t_at(10)),
        Score(u64::MAX)
    );
    let (score, _, _) = BevyScoreService::lock(
        Score(u64::MAX - 100),
        fresh(),
        &board(4, true, false),
        &NONE,
    );
    assert_eq!(score, Score(u64::MAX));
}

#[test]
fn combo_does_not_overflow() {
    let chain = Chain {
        back_to_back: false,
        combo: u32::MAX,
    };
    let (_, chain, result) = BevyScoreService::lock(Score(0), chain, &board(1, true, false), &NONE);
    assert_eq!(chain.combo, u32::MAX);
    assert_eq!(result.ren, u32::MAX - 1);
}
