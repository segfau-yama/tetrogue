/// スピンの判定。
pub trait SpinService {
    type Mino;
    type Board;

    /// 直前の操作が回転で、ミノが上下左右のどこにも動けないとき、スピンと判定し `Some(mino)` を返す(そうでなければ `None`)。
    /// Mini は区別せず、すべてのミノを同じに扱う。
    fn check_spin(mino: &Self::Mino, board: &Self::Board) -> Option<Self::Mino>;
}
