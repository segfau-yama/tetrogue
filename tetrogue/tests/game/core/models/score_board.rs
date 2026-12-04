use std::time::Duration;
use tetris_core::models::score_board::ScoreBoardModel;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};

/// 直前の消去を記録した得点板(得点 0、レベル 1、コンボなし)。
fn recorded(lines: u32, spin: Option<MinoKind>, perfect_clear: bool) -> ScoreBoard {
    ScoreBoard::new(0, 0, 0, false, lines, spin, perfect_clear)
}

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
fn 戦闘ごとのリセットは初期値で置き換えて行う() {
    let played = <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(
        5000, 30, 4, true, 4, None, false,
    ));
    assert_ne!(played, ScoreBoard::default());
    let reset = ScoreBoard::default();
    assert_eq!(reset.score(), 0);
    assert_eq!(reset.level(), 1);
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
fn ライン消去の点数() {
    let score = |lines| <ScoreBoard as ScoreBoardModel>::add_clear(recorded(lines, None, false));
    assert_eq!(score(0).score(), 0);
    assert_eq!(score(1).score(), 100);
    assert_eq!(score(2).score(), 300);
    assert_eq!(score(3).score(), 500);
    assert_eq!(score(4).score(), 800);
    assert_eq!(score(4).lines(), 4);
}

#[test]
fn 消去の点数はレベルをかける() {
    let sb = ScoreBoard::new(0, 10, 0, false, 1, None, false);
    assert_eq!(<ScoreBoard as ScoreBoardModel>::add_clear(sb).score(), 200);
}

#[test]
fn コンボは続けた消去で加点し_消去なしで戻る() {
    let second =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 0, 1, false, 1, None, false));
    assert_eq!(second.combo(), 2);
    assert_eq!(second.score(), 150);
    let reset =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 0, 3, false, 0, None, false));
    assert_eq!(reset.combo(), 0);
}

#[test]
fn スピンの点数() {
    let spin = <ScoreBoard as ScoreBoardModel>::add_clear(recorded(1, Some(MinoKind::T), false));
    assert_eq!(spin.score(), 800);
    let no_clear =
        <ScoreBoard as ScoreBoardModel>::add_clear(recorded(0, Some(MinoKind::T), false));
    assert_eq!(no_clear.score(), 400);
}

#[test]
fn back_to_back_は4ラインとスピンで続き_1_5倍になる() {
    let first = <ScoreBoard as ScoreBoardModel>::add_clear(recorded(4, None, false));
    assert!(first.back_to_back());
    assert_eq!(first.score(), 800);
    let second =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 4, 1, true, 4, None, false));
    assert_eq!(second.score(), 1200 + 50);
    let broken =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 4, 0, true, 1, None, false));
    assert!(!broken.back_to_back());
    let kept =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 4, 0, true, 0, None, false));
    assert!(kept.back_to_back());
}

#[test]
fn パーフェクトクリアの加点() {
    let single = <ScoreBoard as ScoreBoardModel>::add_clear(recorded(1, None, true));
    assert_eq!(single.score(), 100 + 800);
    let quad_b2b =
        <ScoreBoard as ScoreBoardModel>::add_clear(ScoreBoard::new(0, 0, 0, true, 4, None, true));
    assert_eq!(quad_b2b.score(), 1200 + 3200);
}

#[test]
fn 点数表で基礎点_スピン点_コンボ点_b2b倍率を変えられる() {
    let line_points = [0, 200, 500, 900, 1200];
    let spin_points = [600, 1000, 1500, 2000];
    let pc_points = [1000, 1500, 2000, 2500];
    let table = ScoreTable::new(line_points, spin_points, pc_points, 5000, 100, 200);
    let sb = ScoreBoard::new(0, 0, 1, true, 4, None, true).with_table(table);
    assert_eq!(sb.table().line_points(), line_points);
    assert_eq!(sb.table().spin_points(), spin_points);
    assert_eq!(sb.table().perfect_clear_points(), pc_points);
    assert_eq!(sb.table().perfect_clear_b2b_quad_points(), 5000);
    assert_eq!(sb.table().combo_points(), 100);
    assert_eq!(sb.table().b2b_percent(), 200);
    // B2B 4ライン: 1200 * 200 / 100 = 2400, コンボ(2回目=1REN): +100, PC B2B Quad: +5000
    let cleared = <ScoreBoard as ScoreBoardModel>::add_clear(sb);
    assert_eq!(cleared.score(), 2400 + 100 + 5000);

    let spin_sb = ScoreBoard::new(0, 0, 0, false, 2, Some(MinoKind::S), true).with_table(table);
    // 2ラインスピン(1500) + 2ラインPC(1500)
    let spin_cleared = <ScoreBoard as ScoreBoardModel>::add_clear(spin_sb);
    assert_eq!(spin_cleared.score(), 1500 + 1500);
}

#[test]
fn ソフトドロップとハードドロップの点数() {
    let sb = ScoreBoard::default();
    assert_eq!(
        <ScoreBoard as ScoreBoardModel>::add_soft_drop(sb).score(),
        1
    );
    assert_eq!(
        <ScoreBoard as ScoreBoardModel>::add_hard_drop(sb, 7).score(),
        14
    );
    assert_eq!(<ScoreBoard as ScoreBoardModel>::add_hard_drop(sb, 0), sb);
}

#[test]
fn 加算は上限で止まる() {
    let max = ScoreBoard::new(u64::MAX, 0, 0, false, 0, None, false);
    assert_eq!(
        <ScoreBoard as ScoreBoardModel>::add_soft_drop(max).score(),
        u64::MAX
    );
    assert_eq!(
        <ScoreBoard as ScoreBoardModel>::add_hard_drop(max, 10).score(),
        u64::MAX
    );
}

#[test]
fn 落下間隔はレベルが上がると短くなり_上限で止まる() {
    let interval = |lines| {
        <ScoreBoard as ScoreBoardModel>::fall_interval(&ScoreBoard::new(
            0, lines, 0, false, 0, None, false,
        ))
    };
    assert_eq!(interval(0), Duration::from_secs(1));
    assert!(interval(10) < interval(0));
    assert!(interval(190) < interval(100));
    assert_eq!(interval(190), interval(1000));
}

#[test]
fn 既定の得点板は既定の点数表を持つ() {
    assert_eq!(ScoreBoard::default().table(), ScoreTable::default());
    assert_eq!(ScoreTable::default().line_points(), [0, 100, 300, 500, 800]);
    assert_eq!(ScoreTable::default().b2b_percent(), 150);
}
