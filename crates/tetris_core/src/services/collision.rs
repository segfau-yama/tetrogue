/// ミノと盤面の接触の判定。
pub trait CollisionService {
    type Mino;
    type Board;

    /// ミノが盤面の外にはみ出すか、固定済みのブロックと重なるか。
    fn check_collide(mino: &Self::Mino, board: &Self::Board) -> bool;
}
