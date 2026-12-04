use crate::fixtures::board;
use num_complex::Complex;
use tetrogue::game::core::models::board::Board;

#[test]
fn new_は幅と行数と隠し行をデータで持つ() {
    let wide = Board::new(12, 5, 3);
    assert_eq!(wide.width(), 12);
    assert_eq!(wide.rows().len(), 8);
    assert_eq!(wide.hidden_rows(), 3);
    assert!(wide.rows().iter().all(|line| line.len() == 12));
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
#[should_panic]
fn 消える数_0_は拒否する() {
    let _ = Board::new(10, 5, 1).with_clear_threshold(0);
}

#[test]
#[should_panic]
fn 消える数が幅を超えれば拒否する() {
    let _ = Board::new(10, 5, 1).with_clear_threshold(11);
}

#[test]
#[should_panic]
fn with_rows_は行数が違う入力を拒否する() {
    let _ = Board::new(4, 2, 1).with_rows(vec![vec![Complex::ZERO; 4]; 2]);
}

#[test]
#[should_panic]
fn with_rows_は幅が違う入力を拒否する() {
    let _ = Board::new(4, 2, 1).with_rows(vec![vec![Complex::ZERO; 5]; 3]);
}
