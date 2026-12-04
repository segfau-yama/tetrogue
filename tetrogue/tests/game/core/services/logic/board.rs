use crate::fixtures::board;
use num_complex::Complex;
use tetris_core::logic::board::BoardLogic;
use tetrogue::game::core::models::board::{Board, GARBAGE};
use tetrogue::game::core::services::logic::board::BoardService;

#[test]
fn add_line_は最下段に1マス空いた行を足して全体を上げる() {
    let b = board(&["#...", "...."], 1);
    let raised = BoardService::add_line(b);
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
    let raised = BoardService::add_line(Board::new(7, 2, 1));
    let last = raised.rows().last().expect("行がある");
    assert_eq!(last.len(), 7);
    assert_eq!(last.iter().filter(|&&c| c == Complex::ZERO).count(), 1);
}

#[test]
fn add_line_は上にあった行を1行上げる() {
    let b = board(&["....", ".#..", "####"], 1);
    let raised = BoardService::add_line(b);
    assert_eq!(raised.rows()[0], board(&[".#..", "...."], 1).rows()[0]);
    assert_eq!(raised.rows()[1], board(&["####", "...."], 1).rows()[0]);
}

#[test]
fn clear_line_は全部埋まった行だけを消して詰める() {
    let b = board(&["....", "#.#.", "####", "###."], 1);
    let cleared = BoardService::clear_line(b);
    assert_eq!(
        cleared.rows(),
        board(&["....", "....", "#.#.", "###."], 1).rows()
    );
}

#[test]
fn clear_line_は幅を変えた盤面でも働く() {
    let narrow = board(&["....", "####", "#..."], 1);
    assert_eq!(
        BoardService::clear_line(narrow).rows(),
        board(&["....", "....", "#..."], 1).rows()
    );
    let wide = board(&["########.", "........."], 1);
    assert_eq!(BoardService::clear_line(wide.clone()), wide);
    let full = board(&["........", "########", "########"], 1);
    let cleared = BoardService::clear_line(full);
    assert!(BoardService::check_perfect_clear(&cleared));
    assert_eq!(cleared.hidden_rows(), 1);
}

#[test]
fn clear_line_は揃った行がなければ変えない() {
    let b = board(&["....", "#.#.", "###."], 1);
    assert_eq!(BoardService::clear_line(b.clone()), b);
}

#[test]
fn check_top_out_は最上段のブロックを見る() {
    assert!(BoardService::check_top_out(&board(&["..#.", "...."], 1)));
    assert!(!BoardService::check_top_out(&board(&["....", "####"], 1)));
}

#[test]
fn check_perfect_clear_は空の盤面だけ真() {
    assert!(BoardService::check_perfect_clear(&board(
        &["....", "...."],
        1
    )));
    assert!(!BoardService::check_perfect_clear(&board(
        &["....", "...#"],
        1
    )));
}

#[test]
fn 消える数が幅なら_すべて埋まった行だけが消える() {
    let b = board(&["....", "###.", "####"], 1);
    assert_eq!(b.clear_rows(), vec![2]);
    let cleared = BoardService::clear_line(b);
    assert_eq!(cleared.rows(), board(&["....", "....", "###."], 1).rows());
}

#[test]
fn 消える数が幅より小さければ_その数以上埋まった行が消える() {
    let b = board(&["....", "##..", "###.", "####"], 1).with_clear_threshold(3);
    assert_eq!(b.clear_rows(), vec![2, 3]);
    let cleared = BoardService::clear_line(b);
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
    assert!(BoardService::check_perfect_clear(
        &BoardService::clear_line(b)
    ));
}

#[test]
fn 消える数はせり上がりでも保たれる() {
    let b = board(&["....", "...."], 1).with_clear_threshold(2);
    assert_eq!(BoardService::add_line(b).clear_threshold(), 2);
}

#[test]
fn check_perfect_clear_は新しい盤面で真() {
    assert!(BoardService::check_perfect_clear(&Board::new(12, 5, 3)));
}
