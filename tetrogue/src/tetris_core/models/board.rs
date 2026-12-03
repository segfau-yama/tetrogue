/// 盤面固有の動き。
/// 状態を変えるメソッドは、盤面を受け取り、変換した盤面を返す。
/// 判定するメソッドは、盤面を参照で受け取る。
pub trait BoardModel {
    type Board;

    /// せり上がり。最下段に、1マスだけ空いた行を足し、全体を1行上げる。
    /// 押し出された最上段にブロックがあれば、盤面の上端を超えたことを記録する。
    fn add_line(board: Self::Board) -> Self::Board;
    /// 揃った行を消して詰める。
    fn clear_line(board: Self::Board) -> Self::Board;
    /// せり上がりで、ブロックが盤面の上端を超えたか。
    fn check_top_out(board: &Self::Board) -> bool;
    /// 盤面にブロックが1つも残っていないか。
    fn check_perfect_clear(board: &Self::Board) -> bool;
}
