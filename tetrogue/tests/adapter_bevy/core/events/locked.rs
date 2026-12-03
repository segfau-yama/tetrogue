use tetrogue::adapter_bevy::core::events::LockResult;
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;

/// 消去を記録する前後の得点板。引数は (得点, コンボ, Back-to-Back, 直前の消去ライン数, スピン, Perfect Clear)。
fn board(
    (score, combo, back_to_back, last_lines, spin, perfect_clear): (
        u64,
        u32,
        bool,
        u32,
        bool,
        bool,
    ),
) -> ScoreBoard {
    ScoreBoard::new(
        score,
        0,
        combo,
        back_to_back,
        last_lines,
        spin,
        perfect_clear,
    )
}

#[test]
fn no_clear_has_zero_ren_and_no_bonus() {
    let before = board((100, 0, true, 0, false, false));
    // Perfect Clear の記録が残っていても、消去がなければ偽。
    let after = board((100, 0, true, 0, false, true));
    assert_eq!(LockResult::new(&before, &after), LockResult::default());
}

#[test]
fn points_are_the_increase_and_ren_is_combo_minus_one() {
    let before = board((1000, 2, false, 0, false, false));
    let after = board((1150, 3, false, 1, false, false));
    assert_eq!(
        LockResult::new(&before, &after),
        LockResult {
            spin: false,
            lines: 1,
            back_to_back: false,
            ren: 2,
            perfect_clear: false,
            points: 150,
        }
    );
}

#[test]
fn back_to_back_applies_to_quads_and_cleared_spins_only() {
    let before = board((0, 0, true, 0, false, false));
    let quad = LockResult::new(&before, &board((1200, 1, true, 4, false, false)));
    assert!(quad.back_to_back);
    let spin = LockResult::new(&before, &board((1200, 1, true, 1, true, false)));
    assert!(spin.back_to_back && spin.spin);
    // スピンでも、消去がなければ対象ではない。
    let spin_without_clear = LockResult::new(&before, &board((0, 0, true, 0, true, false)));
    assert!(!spin_without_clear.back_to_back);
    // ふつうの消去は対象ではない。
    let double = LockResult::new(&before, &board((300, 1, false, 2, false, false)));
    assert!(!double.back_to_back);
    // 前の固定が Back-to-Back でなければ、偽。
    let none = board((0, 0, false, 0, false, false));
    assert!(!LockResult::new(&none, &board((800, 1, true, 4, false, false))).back_to_back);
}

#[test]
fn perfect_clear_needs_a_cleared_line() {
    let before = board((0, 0, false, 0, false, false));
    let after = board((900, 1, false, 1, false, true));
    assert!(LockResult::new(&before, &after).perfect_clear);
}
