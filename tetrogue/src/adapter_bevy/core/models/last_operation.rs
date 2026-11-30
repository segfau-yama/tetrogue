/// 固定される直前の、最後の操作。T-Spin の判定に使う。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LastOperation {
    /// 回転以外(左右移動、落下、新しいミノの出現、ホールド)のあと、または何も操作していない。
    #[default]
    None,
    /// 回転に成功した。`fifth_kick` は、SRS の5番目の候補(横に1、縦に2の移動)で成功したとき真。
    Rotation { fifth_kick: bool },
}
