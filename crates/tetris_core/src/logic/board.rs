/// 盤面固有の動き。
/// 状態を変えるメソッドは、盤面を受け取り、変換した盤面を返す。
/// 判定するメソッドは、盤面を参照で受け取る。
pub trait BoardLogic {
    type Board;

    /// せり上がり。最下段に、1マスだけ空いた行を足し、全体を1行上げる。
    fn add_line(board: Self::Board) -> Self::Board;
    /// 揃った行を消して詰める。
    fn clear_line(board: Self::Board) -> Self::Board;
    /// 盤面の最上段(行 0)にブロックがあるか。
    fn check_top_out(board: &Self::Board) -> bool;
    /// 盤面にブロックが1つも残っていないか。
    fn check_perfect_clear(board: &Self::Board) -> bool;
}
