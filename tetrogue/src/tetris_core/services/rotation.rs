/// 盤面を見る回転のルール。
pub trait RotationService {
    type Mino;
    type Board;

    /// `MinoModel::rotate_cw` / `rotate_ccw` で回転したミノを受け取る。
    /// 回転後に盤面と接触するなら、補正位置を順に試し、最初に接触しなかったミノを返す。
    /// 回転後にそのまま接触しないなら、受け取ったミノをそのまま返す。
    /// どの位置でも接触するときは、受け取ったミノをそのまま返すので、呼び出し側が接触を確かめて捨てる。
    fn super_rotation(mino: Self::Mino, board: &Self::Board) -> Self::Mino;
}
