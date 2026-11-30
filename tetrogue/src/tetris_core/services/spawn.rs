/// Board / Next / Mino にまたがるルール(ミノの供給)。
pub trait SpawnService {
    type Board;
    type Next;
    type Mino;

    /// 7種を1巡分、順番をシャッフルして Next の末尾に追加する。
    fn fill_next(next: Self::Next) -> Self::Next;
    /// Next の先頭のミノを、盤面の出現位置に出す。Next が空のときは呼ばない。
    /// 戻り値は (先頭を除いた Next, 出したミノ)。
    fn spawn(board: &Self::Board, next: Self::Next) -> (Self::Next, Self::Mino);
}
