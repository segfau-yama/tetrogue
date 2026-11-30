/// ミノ固有の動き。各エンジンが自前の Mino struct に実装する。
/// どのメソッドも `self` だけを受け取り、動かした後の `Self` を返す。
/// 盤面との衝突判定は行わない。判定は `PlacementService::is_valid` で行い、不可なら結果を捨てる。
pub trait MinoService: Sized {
    /// 左に1マス移動する。
    fn shift_left(self) -> Self;
    /// 右に1マス移動する。
    fn shift_right(self) -> Self;
    /// 時計回りに90度回転する(壁蹴りは含まない)。
    fn rotate_cw(self) -> Self;
    /// 反時計回りに90度回転する(壁蹴りは含まない)。
    fn rotate_ccw(self) -> Self;
    /// 180度回転する(壁蹴りは含まない)。
    fn rotate_half(self) -> Self;
    /// 1マス下げる。
    fn soft_drop(self) -> Self;
}
