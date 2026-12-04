use crate::fixtures::{board, cells, mino, mino_with_lock, next_mino};
use num_complex::Complex;
use std::time::Duration;
use tetris_core::logic::board::BoardLogic;
use tetris_core::logic::mino::MinoLogic;
use tetris_core::services::placement::PlacementService;
use tetris_core::services::spawn::SpawnService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::core::services::logic::board::BoardService;
use tetrogue::game::core::services::logic::mino::MinoService;
use tetrogue::game::core::services::placement::Placement;
use tetrogue::game::core::services::spawn::random::RandomSpawn;

fn ghost(mino: Mino, board: &Board) -> Mino {
    <Placement as PlacementService>::ghost(mino, board)
}

fn lock(mino: &Mino, board: Board) -> Option<Board> {
    <Placement as PlacementService>::lock(mino, board)
}

#[test]
fn ghost_は着地位置を返す() {
    let b = Board::new(10, 5, 1);
    let g = ghost(mino(MinoKind::T, 0, 3, Direction::North), &b);
    assert_eq!(g.index(), Index { i: 4, j: 3 });
    assert_eq!(g.direction(), Direction::North);
}

#[test]
fn ghost_は固定済みのブロックの上に止まる() {
    let b = board(&["....", "....", "....", ".#..", "####"], 1);
    let g = ghost(mino(MinoKind::O, 0, 0, Direction::North), &b);
    assert_eq!(cells(&g), vec![(1, 1), (1, 2), (2, 1), (2, 2)]);
}

#[test]
fn ghost_は着地済みなら動かない() {
    let b = Board::new(10, 5, 1);
    let landed = mino(MinoKind::T, 4, 3, Direction::North);
    assert_eq!(ghost(landed, &b), landed);
}

#[test]
fn hard_drop_は着地して確定し_落下したセル数だけ加点する() {
    let b = Board::new(10, 5, 1);
    let start = mino_with_lock(MinoKind::T, 0, 3, Direction::North, 5, 300, 500);
    let (dropped, score) =
        <Placement as PlacementService>::hard_drop(start, &b, ScoreBoard::default());
    assert_eq!(dropped.index(), Index { i: 4, j: 3 });
    assert!(matches!(dropped.state(), MinoState::Move { count: 0, .. }));
    assert_eq!(score.score(), 8);
}

#[test]
fn hard_drop_は着地済みなら加点しない() {
    let b = Board::new(10, 5, 1);
    let landed = mino(MinoKind::T, 4, 3, Direction::North);
    let (dropped, score) =
        <Placement as PlacementService>::hard_drop(landed, &b, ScoreBoard::default());
    assert_eq!(dropped.index(), landed.index());
    assert_eq!(score.score(), 0);
}

#[test]
fn lock_は回数が_0_のミノを盤面に固定する() {
    let t = mino(MinoKind::T, 1, 0, Direction::North);
    let locked = lock(&t, Board::new(4, 2, 1)).expect("固定される");
    let id = Complex::new(MinoKind::T.id(), 0);
    assert_eq!(locked.rows()[0], vec![Complex::ZERO; 4]);
    assert_eq!(
        locked.rows()[1],
        vec![Complex::ZERO, id, Complex::ZERO, Complex::ZERO]
    );
    assert_eq!(locked.rows()[2], vec![id, id, id, Complex::ZERO]);
}

#[test]
fn ロックダウンなしでは接地した瞬間に固定される() {
    // 古典ルール: 出現したミノは回数 0・猶予 0。着地していれば、待たずに固定できる。
    let b = Board::new(10, 5, 1);
    let spawned = <RandomSpawn as SpawnService>::next(
        vec![next_mino(MinoKind::O, Index { i: 0, j: 0 }, 0)],
        &b,
    );
    let spawned = spawned[0];
    let landed = ghost(spawned, &b);
    assert!(lock(&landed, b).is_some());
}

#[test]
fn データで猶予を与えるとロックダウンとして働く() {
    let b = Board::new(10, 5, 1);
    let grounded = mino_with_lock(MinoKind::O, 4, 4, Direction::North, 3, 500, 500);
    // 回数が残っている間は固定されない。
    assert!(lock(&grounded, b.clone()).is_none());
    // 猶予が尽きると固定される。
    let expired = MinoService::tick_lock_down(grounded, Duration::from_millis(500));
    assert!(lock(&expired, b.clone()).is_some());
    // 猶予が残っていれば固定されない。
    let waiting = MinoService::tick_lock_down(grounded, Duration::from_millis(100));
    assert!(lock(&waiting, b.clone()).is_none());
    // やり直しを使い切ると固定される(回数 3 から、2回で 1、3回目で 0)。
    let reset_twice = (0..2).fold(grounded, |m, _| MinoService::reset_lock_down(m));
    assert!(lock(&reset_twice, b.clone()).is_none());
    let reset_thrice = MinoService::reset_lock_down(reset_twice);
    assert!(lock(&reset_thrice, b).is_some());
}

#[test]
fn lock_は_move_状態以外では固定しない() {
    let b = Board::new(10, 5, 1);
    let next = next_mino(MinoKind::T, Index { i: 4, j: 3 }, 0);
    assert!(lock(&next, b).is_none());
}

#[test]
fn lock_は盤面の外のセルを書き込まない() {
    let b = Board::new(4, 2, 1);
    let outside = mino(MinoKind::T, 2, 0, Direction::North);
    let locked = lock(&outside, b).expect("固定される");
    assert_eq!(locked.rows().len(), 3);
    assert_eq!(locked.rows()[2][0], Complex::ZERO);
    assert_eq!(locked.rows()[2][1], Complex::new(MinoKind::T.id(), 0));
}

#[test]
fn hard_drop_してそのまま固定できる() {
    let b = Board::new(10, 5, 1);
    let start = mino_with_lock(MinoKind::T, 0, 3, Direction::North, 16, 500, 500);
    let (dropped, _) = <Placement as PlacementService>::hard_drop(start, &b, ScoreBoard::default());
    assert!(lock(&dropped, b).is_some());
}

#[test]
fn clear_は揃った行を消して記録し_得点する() {
    let b = board(&["....", "####", "####", "#..#"], 1);
    let (cleared, sb) = <Placement as PlacementService>::clear(b, ScoreBoard::default(), None);
    assert_eq!(
        cleared.rows(),
        board(&["....", "....", "....", "#..#"], 1).rows()
    );
    assert_eq!(sb.last_lines(), 2);
    assert_eq!(sb.lines(), 2);
    assert_eq!(sb.score(), 300);
    assert!(!sb.perfect_clear());
}

#[test]
fn clear_は幅を変えた盤面でもライン消去する() {
    let narrow = board(&["....", "####"], 1);
    let (cleared, sb) = <Placement as PlacementService>::clear(narrow, ScoreBoard::default(), None);
    assert_eq!(cleared.rows(), board(&["....", "...."], 1).rows());
    assert_eq!(sb.last_lines(), 1);
    let wide = board(&["...............", "###############"], 1);
    let (_, sb) = <Placement as PlacementService>::clear(wide, ScoreBoard::default(), None);
    assert_eq!(sb.last_lines(), 1);
}

#[test]
fn clear_は全部埋まっていない行を消さない() {
    let b = board(&["....", "###."], 1);
    let (cleared, sb) =
        <Placement as PlacementService>::clear(b.clone(), ScoreBoard::default(), None);
    assert_eq!(cleared, b);
    assert_eq!(sb.last_lines(), 0);
    assert_eq!(sb.score(), 0);
}

#[test]
fn clear_は消える数に合わせてライン数を数える() {
    let b = board(&["....", "###.", "####"], 1).with_clear_threshold(3);
    let (cleared, sb) = <Placement as PlacementService>::clear(b, ScoreBoard::default(), None);
    assert_eq!(sb.last_lines(), 2);
    assert_eq!(cleared.clear_threshold(), 3);
    assert!(BoardService::check_perfect_clear(&cleared));
}

#[test]
fn lock_は消える数を引き継ぐ() {
    let b = Board::new(10, 5, 1).with_clear_threshold(7);
    let t = mino_with_lock(MinoKind::T, 4, 3, Direction::North, 0, 0, 0);
    assert_eq!(lock(&t, b).unwrap().clear_threshold(), 7);
}

#[test]
fn clear_はスピンとパーフェクトクリアを記録する() {
    let b = board(&["....", "####"], 1);
    let spin = mino(MinoKind::T, 0, 0, Direction::North);
    let (cleared, sb) =
        <Placement as PlacementService>::clear(b, ScoreBoard::default(), Some(&spin));
    assert_eq!(sb.spin(), Some(MinoKind::T));
    assert!(sb.perfect_clear());
    assert_eq!(sb.score(), 800 + 800);
    assert!(
        cleared
            .rows()
            .iter()
            .all(|line| line.iter().all(|&c| c == Complex::ZERO))
    );
}

#[test]
fn clear_は得点板のテーブルと倍率を引き継ぐ() {
    let b = board(&["....", "####"], 1);
    let table = ScoreTable::new(
        [0, 250, 300, 500, 800],
        [400, 800, 1200, 1600],
        [1000, 1200, 1800, 2000],
        3200,
        50,
        150,
    );
    let base = ScoreBoard::default().with_table(table);
    let (_, sb) = <Placement as PlacementService>::clear(b, base, None);
    assert_eq!(sb.score(), 250 + 1000);
    assert_eq!(sb.table(), table);
}
