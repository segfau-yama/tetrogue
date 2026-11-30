/// Board / Mino / 最後の操作にまたがる T-Spin のルール。
/// 最後の操作は、固定される直前に、回転が成功したかを表す。
pub trait SpinService {
    type Board;
    type Mino;
    type Operation;
    type Spin;

    /// 回転を1回行ったあとの最後の操作。`before` が回転前、`after` が回転後のミノ。
    /// 回転が成功した(ミノが変わった)ときだけ「回転」を記録し、失敗したときは `operation` をそのまま返す。
    fn rotated(
        operation: Self::Operation,
        before: &Self::Mino,
        after: &Self::Mino,
    ) -> Self::Operation;
    /// 左右移動か落下を行ったあとの最後の操作。実際に動いたときだけ記録を消し、動かなかったときは `operation` をそのまま返す。
    fn moved(
        operation: Self::Operation,
        before: &Self::Mino,
        after: &Self::Mino,
    ) -> Self::Operation;
    /// 固定するミノの T-Spin の種類。`board` は固定する前(ライン消去の前)の盤面。
    fn judge(board: &Self::Board, mino: &Self::Mino, operation: &Self::Operation) -> Self::Spin;
}
