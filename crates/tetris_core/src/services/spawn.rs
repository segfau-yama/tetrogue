/// ミノの補充と出現。ミノは配列で持ち、状態(next / move / hold)で役割を分ける。
pub trait SpawnService {
    type Minos;
    type Board;

    /// next 状態のミノの数が表示数より少なければ、補充した配列を返す。
    fn fill_next(minos: Self::Minos) -> Self::Minos;
    /// move 状態のミノがなければ、next 状態のうちカウントが 0 のミノを、盤面から決めた出現位置で move 状態にする。
    fn next(minos: Self::Minos, board: &Self::Board) -> Self::Minos;
}
