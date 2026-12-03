/// ホールド。ミノは配列で持ち、状態(next / move / hold)で役割を分ける。
pub trait HoldService {
    type Minos;
    type Board;

    /// hold 状態のミノが lock されていなければ、move 状態のミノを hold 状態にして lock する。
    /// すでに hold 状態のミノがあれば、そのミノを、盤面から決めた出現位置で move 状態にする。
    /// lock されているときや、move 状態のミノがないときは、配列をそのまま返す。
    fn hold(minos: Self::Minos, board: &Self::Board) -> Self::Minos;
    /// hold 状態のミノの lock を解除する。
    fn unlock_hold(minos: Self::Minos) -> Self::Minos;
}
