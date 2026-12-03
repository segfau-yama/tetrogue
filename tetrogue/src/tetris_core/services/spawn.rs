/// ミノの供給。ミノは配列で持ち、状態(next / move / hold)で役割を分ける。
pub trait SpawnService {
    type Minos;

    /// 7種のミノを、順番をシャッフルして、next 状態の配列で返す。
    fn seven_bag() -> Self::Minos;
    /// next 状態のミノの数が表示数より少なければ、`seven_bag` で補充した配列を返す。
    fn fill_next(minos: Self::Minos) -> Self::Minos;
    /// move 状態のミノがなければ、next 状態のうちカウントが 0 のミノを、出現位置で move 状態にする。
    fn next(minos: Self::Minos) -> Self::Minos;
}
