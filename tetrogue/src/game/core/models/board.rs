use bevy::prelude::Component;
use num_complex::Complex;
use rand::Rng;
use std::iter::repeat_n;
use tetris_core::models::board::BoardModel;

/// 盤面のセルの値(実数)。せり上がりのブロックは、ミノの種類(`MinoKind::id`、1〜7)とは別の値にする。
pub const GARBAGE: i32 = 8;
/// 盤面の幅の最小値。最も幅が広いミノ(I)が出現できる幅。
pub const MIN_WIDTH: usize = 4;

/// 盤面。行 0 が上端で、上から `hidden_rows` 行は画面外。
/// セルは実数で表す(0 が空き、0 以外は `MinoKind::id` か `GARBAGE`)。
/// 行が消える条件も、盤面のデータで持つ: 行の 0 以外のセルの数が `clear_threshold` 以上なら、その行が消える(既定は幅。すべて埋まった行だけが消える)。
/// フィールドは非公開。読み取りはアクセサ、変更は `BoardModel` か、`Board::from_rows`・`with_clear_threshold` で新しい値を作る。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Board {
    cells: Vec<Vec<Complex<i32>>>,
    width: usize,
    hidden_rows: usize,
    clear_threshold: usize,
}

impl Board {
    /// 盤面の大きさがミノの出現できる値かを確かめる(幅が `MIN_WIDTH` 以上、表示行と隠し行が1以上)。満たさなければ `assert!` で拒否する。
    /// `Board::new` と、盤面の大きさを持つ側(`BoardSize`、`BoardConfig`)が、同じ確かめ方を使う。
    pub fn check_size(width: usize, visible_rows: usize, hidden_rows: usize) {
        assert!(width >= MIN_WIDTH, "盤面の幅は{MIN_WIDTH}以上にする");
        assert!(visible_rows >= 1, "表示する行は1以上にする");
        assert!(hidden_rows >= 1, "隠し行は1以上にする");
    }

    /// 空の盤面を作る。高さは `visible_rows + hidden_rows`。
    /// ミノが出現できない値(幅が `MIN_WIDTH` 未満、表示行か隠し行が 0)は `assert!` で拒否する。
    pub fn new(width: usize, visible_rows: usize, hidden_rows: usize) -> Self {
        Self::check_size(width, visible_rows, hidden_rows);
        Self {
            cells: vec![vec![Complex::ZERO; width]; visible_rows + hidden_rows],
            width,
            hidden_rows,
            clear_threshold: width,
        }
    }

    /// セルを指定して盤面を作る(固定やテスト、途中の盤面の復元に使う)。幅は先頭の行の長さ。
    /// `new` と同じく、ミノが出現できない値も拒否する。
    /// 行がない、行の長さが不揃い、`hidden_rows` が 0 か行数以上の入力も、`assert!` で拒否する。
    pub fn from_rows(rows: Vec<Vec<Complex<i32>>>, hidden_rows: usize) -> Self {
        let width = rows.first().map_or(0, Vec::len);
        assert!(width >= MIN_WIDTH, "盤面の幅は{MIN_WIDTH}以上にする");
        assert!(
            rows.iter().all(|line| line.len() == width),
            "行の長さを揃える"
        );
        assert!(hidden_rows >= 1, "隠し行は1以上にする");
        assert!(hidden_rows < rows.len(), "表示する行は1以上にする");
        Self {
            cells: rows,
            width,
            hidden_rows,
            clear_threshold: width,
        }
    }

    /// 行が消える、0 以外のセルの数(`clear_threshold`)を指定した盤面を返す。1 以上、幅以下でなければ `assert!` で拒否する。
    pub fn with_clear_threshold(self, clear_threshold: usize) -> Self {
        assert!(
            (1..=self.width).contains(&clear_threshold),
            "行が消える数は1以上、幅以下にする"
        );
        Self {
            clear_threshold,
            ..self
        }
    }

    /// 行ごとのセル。先頭が上端(行 0)。
    pub fn rows(&self) -> &[Vec<Complex<i32>>] {
        &self.cells
    }

    pub fn width(&self) -> usize {
        self.width
    }

    /// 画面に表示しない、上から数えた行の数。
    pub fn hidden_rows(&self) -> usize {
        self.hidden_rows
    }

    /// 行が消える、0 以外のセルの数。
    pub fn clear_threshold(&self) -> usize {
        self.clear_threshold
    }

    /// 消える行の番号(上から順)。0 以外のセルの数が `clear_threshold` 以上の行。
    /// 消える行の判定はここだけで行い、`clear_line`(消去)、`Placement::clear`(ライン数)、`lock_system`(`Locked::rows`)が使う。
    pub fn clear_rows(&self) -> Vec<usize> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, line)| {
                line.iter().filter(|&&cell| cell != Complex::ZERO).count() >= self.clear_threshold
            })
            .map(|(row, _)| row)
            .collect()
    }
}

impl BoardModel for Board {
    type Board = Board;

    fn add_line(board: Board) -> Board {
        let hole = rand::rng().random_range(0..board.width);
        let line = (0..board.width)
            .map(|j| {
                if j == hole {
                    Complex::ZERO
                } else {
                    Complex::new(GARBAGE, 0)
                }
            })
            .collect();
        let cells = board.cells.into_iter().skip(1).chain([line]).collect();
        Board { cells, ..board }
    }

    fn clear_line(board: Board) -> Board {
        let rows = board.clear_rows();
        let (cleared, remaining): (Vec<_>, Vec<_>) = board
            .cells
            .into_iter()
            .enumerate()
            .partition(|(row, _)| rows.contains(row));
        let cells = repeat_n(vec![Complex::ZERO; board.width], cleared.len())
            .chain(remaining.into_iter().map(|(_, line)| line))
            .collect();
        Board { cells, ..board }
    }

    fn check_top_out(board: &Board) -> bool {
        board
            .cells
            .first()
            .is_some_and(|line| line.iter().any(|&cell| cell != Complex::ZERO))
    }

    fn check_perfect_clear(board: &Board) -> bool {
        board
            .cells
            .iter()
            .all(|line| line.iter().all(|&cell| cell == Complex::ZERO))
    }
}
