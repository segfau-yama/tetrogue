/// ミノの供給(次に補充するミノの列を作る)。順番の作り方は、実装の型が決める。
pub trait SupplyService {
    type Minos;

    /// 補充するミノをまとめて返す。
    fn supply() -> Self::Minos;
}
