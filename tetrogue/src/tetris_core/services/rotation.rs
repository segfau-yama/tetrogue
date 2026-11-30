/// Board と Mino にまたがる回転のルール。壁蹴りをするかは実装による。
/// どのメソッドも、回転できなければ、受け取ったミノをそのまま返す。
pub trait RotationService {
    type Board;
    type Mino;

    /// 時計回りに回転する。
    fn rotate_cw(board: &Self::Board, mino: Self::Mino) -> Self::Mino;
    /// 反時計回りに回転する。
    fn rotate_ccw(board: &Self::Board, mino: Self::Mino) -> Self::Mino;
    /// 180度回転する。
    fn rotate_half(board: &Self::Board, mino: Self::Mino) -> Self::Mino;
}
