/// 盤面を見る回転のルール。
/// 通常の回転(その場で置けるときだけ回す)も、SRS(壁蹴りの候補を順に試す)も、このトレイトを実装する。
/// どのメソッドも、回転後に接触しない位置を探し、回転できなければ、受け取ったミノをそのまま返す。
pub trait RotationService {
    type Mino;
    type Board;

    /// 時計回りに90度回転する。
    fn rotate_cw(mino: Self::Mino, board: &Self::Board) -> Self::Mino;
    /// 反時計回りに90度回転する。
    fn rotate_ccw(mino: Self::Mino, board: &Self::Board) -> Self::Mino;
    /// 180度回転する。
    fn rotate_half(mino: Self::Mino, board: &Self::Board) -> Self::Mino;
}
