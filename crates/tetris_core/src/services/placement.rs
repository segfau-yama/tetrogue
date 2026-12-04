/// ミノの着地・固定・ライン消去。
pub trait PlacementService {
    type Mino;
    type Board;
    type ScoreBoard;

    /// 着地位置のミノ(ゴースト)を返す。
    fn ghost(mino: Self::Mino, board: &Self::Board) -> Self::Mino;
    /// 着地位置に移動し、ロックダウンを確定(`lock_down`)したミノと、
    /// 落下したセル数を `add_hard_drop` で加算した得点板を返す。
    fn hard_drop(
        mino: Self::Mino,
        board: &Self::Board,
        score_board: Self::ScoreBoard,
    ) -> (Self::Mino, Self::ScoreBoard);
    /// ロックダウンが確定している(move 状態で回数が 0 の)ときだけ、盤面にミノを固定した盤面を返す。
    /// 固定しないときは `None` を返す。
    fn lock(mino: &Self::Mino, board: Self::Board) -> Option<Self::Board>;
    /// ライン消去した盤面と、
    /// 消去ライン数・スピン・パーフェクトクリアを記録して `add_clear` で更新した得点板を返す。
    fn clear(
        board: Self::Board,
        score_board: Self::ScoreBoard,
        spin: Option<&Self::Mino>,
    ) -> (Self::Board, Self::ScoreBoard);
}
