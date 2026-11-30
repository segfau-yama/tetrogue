/// Board / Mino / T-Spin / 連続の状態 / スコアにまたがる、得点の計算。
/// 得点は、ライン消去、T-Spin、Back-to-Back、REN、Perfect Clear、ドロップで決まる。
pub trait ScoreService {
    type Board;
    type Mino;
    type Spin;
    type Chain;
    type Score;
    type Result;

    /// ミノを1つ固定したあとの (スコア, 連続の状態, 固定の結果)。
    /// `board` は固定したあと、ライン消去の前の盤面。揃った行の数と Perfect Clear は、ここから求める。
    /// ドロップの点は含まない。
    fn lock(
        score: Self::Score,
        chain: Self::Chain,
        board: &Self::Board,
        spin: &Self::Spin,
    ) -> (Self::Score, Self::Chain, Self::Result);
    /// ソフトドロップで `before` から `after` に落ちたときの、加点後のスコア。
    fn soft_drop(score: Self::Score, before: &Self::Mino, after: &Self::Mino) -> Self::Score;
    /// ハードドロップで `before` から `after` に落ちたときの、加点後のスコア。
    fn hard_drop(score: Self::Score, before: &Self::Mino, after: &Self::Mino) -> Self::Score;
}
