use std::time::Duration;
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;
use tetrogue::tetris_core::models::score_board::ScoreBoardModel;

/// 行数だけ指定した得点板。
fn at_lines(lines: u32) -> ScoreBoard {
    ScoreBoard::new(0, lines, 0, false, 0, false, false)
}

/// 直前の固定の結果を記録して、`add_clear` で更新した得点板。
fn clear(board: ScoreBoard, lines: u32, spin: bool, perfect_clear: bool) -> ScoreBoard {
    ScoreBoard::add_clear(ScoreBoard::new(
        board.score(),
        board.lines(),
        board.combo(),
        board.back_to_back(),
        lines,
        spin,
        perfect_clear,
    ))
}

/// 順に固定したときの、各固定の加点。
fn gains(steps: &[(u32, bool, bool)]) -> Vec<u64> {
    steps
        .iter()
        .fold(
            (ScoreBoard::default(), Vec::new()),
            |(board, gains), &(lines, spin, pc)| {
                let next = clear(board, lines, spin, pc);
                (next, [gains, vec![next.score() - board.score()]].concat())
            },
        )
        .1
}

fn fresh(lines: u32, spin: bool) -> u64 {
    gains(&[(lines, spin, false)])[0]
}

#[test]
fn constructor_and_accessors_round_trip() {
    let board = ScoreBoard::new(10, 11, 12, true, 3, true, true);
    assert_eq!(
        (
            board.score(),
            board.lines(),
            board.combo(),
            board.back_to_back(),
            board.last_lines(),
            board.spin(),
            board.perfect_clear()
        ),
        (10, 11, 12, true, 3, true, true)
    );
    assert_eq!(
        ScoreBoard::default(),
        ScoreBoard::new(0, 0, 0, false, 0, false, false)
    );
}

#[test]
fn line_clear_table() {
    assert_eq!(
        [0, 1, 2, 3, 4].map(|lines| fresh(lines, false)),
        [0, 100, 300, 500, 800]
    );
}

#[test]
fn spin_table() {
    assert_eq!(
        [0, 1, 2, 3].map(|lines| fresh(lines, true)),
        [400, 800, 1200, 1600]
    );
}

#[test]
fn clear_updates_lines_combo_and_the_record() {
    let board = clear(ScoreBoard::default(), 2, false, false);
    assert_eq!(
        (board.lines(), board.combo(), board.last_lines()),
        (2, 1, 2)
    );
    assert!(!board.back_to_back());
}

#[test]
fn level_comes_from_the_total_cleared_lines() {
    assert_eq!(
        [0, 9, 10, 19, 20, 95].map(|lines| at_lines(lines).level()),
        [1, 1, 2, 2, 3, 10]
    );
}

#[test]
fn points_are_multiplied_by_the_level_before_the_clear() {
    assert_eq!(clear(at_lines(10), 1, false, false).score(), 200);
    // 10 ライン目をまたぐ消去は、消す前のレベルで計算する。
    let after = clear(at_lines(9), 2, false, false);
    assert_eq!((after.score(), after.lines(), after.level()), (300, 11, 2));
}

#[test]
fn back_to_back_starts_with_the_second_eligible_clear() {
    // 1 回目の 4 ライン消去は 800、2 回目は 1.5 倍の 1200 に、REN の 50 を足す。
    assert_eq!(gains(&[(4, false, false), (4, false, false)]), [800, 1250]);
}

#[test]
fn back_to_back_continues_with_spins_and_quads_mixed() {
    // 4 ライン、スピン 2 ライン(1200 の 1.5 倍 + REN 50)、4 ライン(800 の 1.5 倍 + REN 100)。
    assert_eq!(
        gains(&[(4, false, false), (2, true, false), (4, false, false)]),
        [800, 1850, 1300]
    );
}

#[test]
fn single_double_triple_break_back_to_back() {
    let broken = clear(
        clear(ScoreBoard::default(), 4, false, false),
        1,
        false,
        false,
    );
    assert!(!broken.back_to_back());
    assert_eq!(
        clear(broken, 4, false, false).score() - broken.score(),
        800 + 100
    );
}

#[test]
fn locks_without_a_clear_keep_back_to_back_but_get_no_multiplier() {
    let board = clear(ScoreBoard::default(), 4, false, false);
    let plain = clear(board, 0, false, false);
    assert!(plain.back_to_back());
    assert_eq!(plain.score(), board.score());
    // 0 ライン消去のスピンは点が入るが、Back-to-Back の倍率は付かない。
    let spin = clear(board, 0, true, false);
    assert_eq!(spin.score() - board.score(), 400);
    assert!(spin.back_to_back());
}

#[test]
fn combo_adds_fifty_per_ren_and_ends_without_a_clear() {
    assert_eq!(gains(&[(1, false, false); 4]), [100, 150, 200, 250]);
    assert_eq!(
        gains(&[(1, false, false), (0, false, false), (1, false, false)]),
        [100, 0, 100]
    );
    let ended = clear(
        clear(ScoreBoard::default(), 1, false, false),
        0,
        true,
        false,
    );
    assert_eq!(ended.combo(), 0);
}

#[test]
fn combo_is_not_multiplied_by_back_to_back() {
    assert_eq!(
        gains(&[(4, false, false), (4, false, false), (4, false, false)]),
        [800, 1250, 1300]
    );
}

#[test]
fn perfect_clear_bonus_for_one_to_four_lines() {
    assert_eq!(
        [1, 2, 3, 4].map(|lines| gains(&[(lines, false, true)])[0]),
        [100 + 800, 300 + 1200, 500 + 1800, 800 + 2000]
    );
}

#[test]
fn back_to_back_quad_perfect_clear_is_3200_bonus() {
    // 2 回目の 4 ライン消去は B2B で 1200、PC は 3200、REN 50。
    assert_eq!(
        gains(&[(4, false, false), (4, false, true)])[1],
        1200 + 3200 + 50
    );
}

#[test]
fn a_perfect_clear_needs_a_cleared_line() {
    assert_eq!(gains(&[(0, false, true)]), [0]);
}

#[test]
fn drops_add_one_point_per_soft_drop_and_two_per_cell_of_hard_drop() {
    let board = ScoreBoard::add_soft_drop(ScoreBoard::add_soft_drop(ScoreBoard::default()));
    assert_eq!(board.score(), 2);
    assert_eq!(ScoreBoard::add_hard_drop(board, 5).score(), 12);
    assert_eq!(ScoreBoard::add_hard_drop(board, 0).score(), 2);
}

#[test]
fn score_saturates() {
    let max = ScoreBoard::new(u64::MAX - 1, 0, 0, false, 0, false, false);
    assert_eq!(ScoreBoard::add_hard_drop(max, 10).score(), u64::MAX);
    assert_eq!(clear(max, 4, false, true).score(), u64::MAX);
}

#[test]
fn combo_does_not_overflow() {
    let max = ScoreBoard::new(0, 0, u32::MAX, false, 0, false, false);
    assert_eq!(clear(max, 1, false, false).combo(), u32::MAX);
}

#[test]
fn fall_interval_follows_the_guideline_formula() {
    let at = |lines| ScoreBoard::fall_interval(&at_lines(lines));
    assert_eq!(at(0), Duration::from_secs(1));
    let level_two = at(10).as_secs_f64();
    assert!((level_two - 0.793).abs() < 1e-9, "{level_two}");
    let level_ten = at(90).as_secs_f64();
    assert!((level_ten - 0.0).abs() < 1.0 && level_ten < level_two);
}

#[test]
fn fall_interval_gets_shorter_with_each_level_and_stops_at_the_cap() {
    let at = |level: u32| ScoreBoard::fall_interval(&at_lines((level - 1) * 10));
    assert!((1..20).all(|level| at(level + 1) < at(level)));
    assert_eq!(at(20), at(99));
}
