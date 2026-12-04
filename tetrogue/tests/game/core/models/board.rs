use crate::fixtures::board;
use num_complex::Complex;
use tetris_core::models::board::BoardModel;
use tetrogue::game::core::models::board::{Board, GARBAGE};

#[test]
fn new_は幅と行数と隠し行をデータで持つ() {
    let wide = Board::new(12, 5, 3);
    assert_eq!(wide.width(), 12);
    assert_eq!(wide.rows().len(), 8);
    assert_eq!(wide.hidden_rows(), 3);
    assert!(wide.rows().iter().all(|line| line.len() == 12));
    assert!(<Board as BoardModel>::check_perfect_clear(&wide));
}

#[test]
#[should_panic]
fn new_は幅_0_を拒否する() {
    let _ = Board::new(0, 4, 1);
}

#[test]
fn from_rows_は幅を先頭の行から決める() {
    let b = board(&["....", "...."], 1);
    assert_eq!(b.width(), 4);
    assert_eq!(b.hidden_rows(), 1);
}

#[test]
#[should_panic]
fn from_rows_は行がない入力を拒否する() {
    let _ = Board::from_rows(vec![], 1);
}

#[test]
#[should_panic]
fn from_rows_は不揃いな行を拒否する() {
    let _ = board(&["....", "..."], 1);
}

#[test]
#[should_panic]
fn from_rows_は行数を超える隠し行を拒否する() {
    let _ = board(&["....", "...."], 3);
}

#[test]
fn add_line_は最下段に1マス空いた行を足して全体を上げる() {
    let b = board(&["#...", "...."], 1);
    let raised = <Board as BoardModel>::add_line(b);
    assert_eq!(raised.rows().len(), 2);
    assert_eq!(raised.rows()[0], vec![Complex::ZERO; 4]);
    let last = &raised.rows()[1];
    assert_eq!(last.iter().filter(|&&c| c == Complex::ZERO).count(), 1);
    assert_eq!(
        last.iter()
            .filter(|&&c| c == Complex::new(GARBAGE, 0))
            .count(),
        3
    );
}

#[test]
fn add_line_は幅に応じた行を作る() {
    let raised = <Board as BoardModel>::add_line(Board::new(7, 2, 1));
    let last = raised.rows().last().expect("行がある");
    assert_eq!(last.len(), 7);
    assert_eq!(last.iter().filter(|&&c| c == Complex::ZERO).count(), 1);
}

#[test]
fn add_line_は上にあった行を1行上げる() {
    let b = board(&["....", ".#..", "####"], 1);
    let raised = <Board as BoardModel>::add_line(b);
    assert_eq!(raised.rows()[0], board(&[".#..", "...."], 1).rows()[0]);
    assert_eq!(raised.rows()[1], board(&["####", "...."], 1).rows()[0]);
}

#[test]
fn clear_line_は全部埋まった行だけを消して詰める() {
    let b = board(&["....", "#.#.", "####", "###."], 1);
    let cleared = <Board as BoardModel>::clear_line(b);
    assert_eq!(
        cleared.rows(),
        board(&["....", "....", "#.#.", "###."], 1).rows()
    );
}

#[test]
fn clear_line_は幅を変えた盤面でも働く() {
    let narrow = board(&["....", "####", "#..."], 1);
    assert_eq!(
        <Board as BoardModel>::clear_line(narrow).rows(),
        board(&["....", "....", "#..."], 1).rows()
    );
    let wide = board(&["########.", "........."], 1);
    assert_eq!(<Board as BoardModel>::clear_line(wide.clone()), wide);
    let full = board(&["........", "########", "########"], 1);
    let cleared = <Board as BoardModel>::clear_line(full);
    assert!(<Board as BoardModel>::check_perfect_clear(&cleared));
    assert_eq!(cleared.hidden_rows(), 1);
}

#[test]
fn clear_line_は揃った行がなければ変えない() {
    let b = board(&["....", "#.#.", "###."], 1);
    assert_eq!(<Board as BoardModel>::clear_line(b.clone()), b);
}

#[test]
fn check_top_out_は最上段のブロックを見る() {
    assert!(<Board as BoardModel>::check_top_out(&board(
        &["..#.", "...."],
        1
    )));
    assert!(!<Board as BoardModel>::check_top_out(&board(
        &["....", "####"],
        1
    )));
}

#[test]
fn check_perfect_clear_は空の盤面だけ真() {
    assert!(<Board as BoardModel>::check_perfect_clear(&board(
        &["....", "...."],
        1
    )));
    assert!(!<Board as BoardModel>::check_perfect_clear(&board(
        &["....", "...#"],
        1
    )));
}

#[test]
#[should_panic]
fn new_は幅が出現できない値を拒否する() {
    let _ = Board::new(3, 5, 1);
}

#[test]
#[should_panic]
fn new_は表示行_0_を拒否する() {
    let _ = Board::new(10, 0, 1);
}

#[test]
#[should_panic]
fn new_は隠し行_0_を拒否する() {
    let _ = Board::new(10, 5, 0);
}

#[test]
#[should_panic]
fn from_rows_は幅が出現できない値を拒否する() {
    let _ = board(&["...", "..."], 1);
}

#[test]
#[should_panic]
fn from_rows_は隠し行_0_を拒否する() {
    let _ = board(&["....", "...."], 0);
}

#[test]
#[should_panic]
fn from_rows_は表示行がなくなる隠し行を拒否する() {
    let _ = board(&["....", "...."], 2);
}

#[test]
fn 最小の盤面でもミノが出現できる() {
    let b = Board::new(4, 1, 1);
    assert_eq!(b.width(), 4);
    assert_eq!(b.rows().len(), 2);
}

#[test]
fn 消える数の既定は幅() {
    assert_eq!(Board::new(10, 5, 1).clear_threshold(), 10);
    assert_eq!(board(&["....", "...."], 1).clear_threshold(), 4);
}

#[test]
fn 消える数が幅なら_すべて埋まった行だけが消える() {
    let b = board(&["....", "###.", "####"], 1);
    assert_eq!(b.clear_rows(), vec![2]);
    let cleared = <Board as BoardModel>::clear_line(b);
    assert_eq!(cleared.rows(), board(&["....", "....", "###."], 1).rows());
}

#[test]
fn 消える数が幅より小さければ_その数以上埋まった行が消える() {
    let b = board(&["....", "##..", "###.", "####"], 1).with_clear_threshold(3);
    assert_eq!(b.clear_rows(), vec![2, 3]);
    let cleared = <Board as BoardModel>::clear_line(b);
    assert_eq!(
        cleared.rows(),
        board(&["....", "....", "....", "##.."], 1).rows()
    );
    assert_eq!(cleared.clear_threshold(), 3);
}

#[test]
fn 幅より1小さい数なら_9マスの行が消える() {
    let b = Board::from_rows(
        vec![vec![Complex::ZERO; 10], {
            let mut line = vec![Complex::new(1, 0); 9];
            line.push(Complex::ZERO);
            line
        }],
        1,
    )
    .with_clear_threshold(9);
    assert_eq!(b.clear_rows(), vec![1]);
    assert!(<Board as BoardModel>::check_perfect_clear(
        &<Board as BoardModel>::clear_line(b)
    ));
}

#[test]
fn 消える数はせり上がりでも保たれる() {
    let b = board(&["....", "...."], 1).with_clear_threshold(2);
    assert_eq!(<Board as BoardModel>::add_line(b).clear_threshold(), 2);
}

#[test]
#[should_panic]
fn 消える数_0_は拒否する() {
    let _ = Board::new(10, 5, 1).with_clear_threshold(0);
}

#[test]
#[should_panic]
fn 消える数が幅を超えれば拒否する() {
    let _ = Board::new(10, 5, 1).with_clear_threshold(11);
}
