/// ミノ固有の動き。
/// どのメソッドも、ミノを受け取り、変換したミノを返す。
/// 盤面との衝突判定は含まない。判定は `CollisionService::check_collide` で行い、接触するなら結果を捨てる。
///
/// ミノは「直前の操作が回転だったか」を持つ。
/// `rotate_cw` / `rotate_ccw` はそれを記録し、`left_shift` / `right_shift` / `soft_drop` / `fall` は解除する。
pub trait MinoModel {
    type Mino;

    /// 左に1マス移動する。回転の記録を解除する。
    fn left_shift(mino: Self::Mino) -> Self::Mino;
    /// 右に1マス移動する。回転の記録を解除する。
    fn right_shift(mino: Self::Mino) -> Self::Mino;
    /// ソフトドロップで1マス下げる。回転の記録を解除する。
    fn soft_drop(mino: Self::Mino) -> Self::Mino;
    /// 重力で1マス下げる。回転の記録を解除する。
    fn fall(mino: Self::Mino) -> Self::Mino;
    /// 時計回りに90度回転する(補正位置は試さない)。回転だったことを記録する。
    fn rotate_cw(mino: Self::Mino) -> Self::Mino;
    /// 反時計回りに90度回転する(補正位置は試さない)。回転だったことを記録する。
    fn rotate_ccw(mino: Self::Mino) -> Self::Mino;
    /// ロックダウンを確定させる。以降、`PlacementService::lock` で固定できる。
    fn lock_down(mino: Self::Mino) -> Self::Mino;
    /// 接地中の移動・回転で、ロックダウンのやり直しを1回使う。やり直しが残っていなければ、ロックダウンは確定したままになる。
    fn reset_lock_down(mino: Self::Mino) -> Self::Mino;
}
