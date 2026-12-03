/// ゲームオーバーの判定。
pub trait GameOverService {
    type Mino;
    type Board;

    /// 出現したミノが盤面と重なるか(ブロックアウト)。
    fn check_block_out(mino: &Self::Mino, board: &Self::Board) -> bool;
    /// 固定したミノのセルがすべて表示領域より上にあるか(ロックアウト)。
    fn check_lock_out(mino: &Self::Mino, board: &Self::Board) -> bool;
}
