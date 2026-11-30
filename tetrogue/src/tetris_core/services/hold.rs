/// Board / Hold / Next / Mino にまたがるルール。1回のロックにつき1回だけホールドできる。
pub trait HoldService {
    type Board;
    type Hold;
    type Next;
    type Mino;

    /// 操作中のミノをホールドし、代わりのミノを盤面の出現位置に出す。
    /// ホールド枠が空なら Next の先頭のミノを、あればホールド中のミノを出す。
    /// 使用済みなら、受け取った値をそのまま返す。
    /// ホールド枠と Next がどちらも空のときは呼ばない。
    fn hold(
        board: &Self::Board,
        hold: Self::Hold,
        next: Self::Next,
        mino: Self::Mino,
    ) -> (Self::Hold, Self::Next, Self::Mino);
    /// ミノがロックされたときに、ホールドの使用済みを解除する。
    fn unlock_hold(hold: Self::Hold) -> Self::Hold;
}
