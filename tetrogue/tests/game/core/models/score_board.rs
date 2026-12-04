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
}
