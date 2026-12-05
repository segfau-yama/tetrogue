use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};

#[test]
fn 初期値はすべて_0_でレベル_1() {
    let initial = ScoreBoard::default();
    assert_eq!(initial.score(), 0);
    assert_eq!(initial.lines(), 0);
    assert_eq!(initial.combo(), 0);
    assert!(!initial.back_to_back());
    assert_eq!(initial.last_lines(), 0);
    assert_eq!(initial.spin(), None);
    assert!(!initial.perfect_clear());
    assert_eq!(initial.level(), 1);
    assert_eq!(initial, ScoreBoard::new(0, 0, 0, false, 0, None, false));
}

#[test]
fn new_とアクセサ() {
    let sb = ScoreBoard::new(10, 20, 3, true, 2, Some(MinoKind::T), true);
    assert_eq!(sb.score(), 10);
    assert_eq!(sb.lines(), 20);
    assert_eq!(sb.combo(), 3);
    assert!(sb.back_to_back());
    assert_eq!(sb.last_lines(), 2);
    assert_eq!(sb.spin(), Some(MinoKind::T));
    assert!(sb.perfect_clear());
    assert_eq!(sb.level(), 3);
}

#[test]
fn レベルは消去ライン数から求める() {
    let level = |lines| ScoreBoard::new(0, lines, 0, false, 0, None, false).level();
    assert_eq!(level(0), 1);
    assert_eq!(level(9), 1);
    assert_eq!(level(10), 2);
    assert_eq!(level(95), 10);
}

#[test]
fn 既定の得点板は既定の点数表を持つ() {
    assert_eq!(ScoreBoard::default().table(), ScoreTable::default());
    assert_eq!(ScoreTable::default().line_points(), [0, 100, 300, 500, 800]);
    assert_eq!(ScoreTable::default().b2b_percent(), 150);
    assert_eq!(ScoreTable::default().clear_percent(), 100);
}

#[test]
fn スピンの倍率は_種類ごとに持ち_既定は_100() {
    let base = ScoreTable::default();
    assert!(
        MinoKind::ALL
            .iter()
            .all(|&kind| base.spin_percent(kind) == 100)
    );
    // 1つの種類を変えても、ほかの種類は変わらない(`id` ではなく、`ALL` の並びで持つ)。
    for changed in MinoKind::ALL {
        let table = base.with_spin_percent(changed, 160);
        for kind in MinoKind::ALL {
            let expected = if kind == changed { 160 } else { 100 };
            assert_eq!(table.spin_percent(kind), expected, "{changed:?} {kind:?}");
        }
    }
}

#[test]
fn 点数表は項目ごとに差し替えられ_ほかの項目は変わらない() {
    let base = ScoreTable::default();
    let spin = base.with_spin_percent(MinoKind::T, 140);
    assert_eq!(spin.spin_percent(MinoKind::T), 140);
    assert_eq!(spin.with_spin_percent(MinoKind::T, 100), base);
    let combo = base.with_combo_points(7);
    assert_eq!(combo.combo_points(), 7);
    assert_eq!(combo.with_combo_points(base.combo_points()), base);
    let b2b = base.with_b2b_percent(300);
    assert_eq!(b2b.b2b_percent(), 300);
    assert_eq!(b2b.with_b2b_percent(base.b2b_percent()), base);
    let perfect = base.with_perfect_clear_points([5, 6, 7, 8], 9);
    assert_eq!(perfect.perfect_clear_points(), [5, 6, 7, 8]);
    assert_eq!(perfect.perfect_clear_b2b_quad_points(), 9);
    assert_eq!(
        perfect.with_perfect_clear_points(
            base.perfect_clear_points(),
            base.perfect_clear_b2b_quad_points()
        ),
        base
    );
    let clear = base.with_clear_percent(150);
    assert_eq!(clear.clear_percent(), 150);
    assert_eq!(clear.with_clear_percent(base.clear_percent()), base);
}
