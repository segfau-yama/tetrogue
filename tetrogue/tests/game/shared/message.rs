use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::models::score_board::ScoreBoard;
use tetrogue::game::shared::message::LockResult;

#[test]
fn 消去なしの固定は結果が空() {
    let before = ScoreBoard::default();
    assert_eq!(LockResult::new(&before, &before), LockResult::default());
}

#[test]
fn ライン消去の結果は行数と点数と_ren_を持つ() {
    let before = ScoreBoard::new(0, 0, 1, false, 0, None, false);
    let after = ScoreBoard::new(150, 1, 2, false, 1, None, false);
    let result = LockResult::new(&before, &after);
    assert_eq!(result.lines, 1);
    assert_eq!(result.ren, 1);
    assert_eq!(result.points, 150);
    assert!(!result.spin && !result.back_to_back && !result.perfect_clear);
}

#[test]
fn スピンと_back_to_back_とパーフェクトクリアを引き継ぐ() {
    let before = ScoreBoard::new(0, 0, 0, true, 0, None, false);
    let after = ScoreBoard::new(5000, 4, 1, true, 4, Some(MinoKind::T), true);
    let result = LockResult::new(&before, &after);
    assert!(result.spin);
    assert!(result.back_to_back);
    assert!(result.perfect_clear);
    assert_eq!(result.lines, 4);
}

#[test]
fn ドロップの点は結果に含めない() {
    // ライン消去の前(ドロップの点を加えたあと)の得点との差だけを数える。
    let before = ScoreBoard::new(72, 0, 0, false, 0, None, false);
    let after = ScoreBoard::new(172, 1, 1, false, 1, None, false);
    assert_eq!(LockResult::new(&before, &after).points, 100);
}
