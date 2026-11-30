use super::mino::MinoKind;

/// ホールド枠。`used` は、現在のミノがロックされるまで再使用できないことを表す。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold {
    pub kind: Option<MinoKind>,
    pub used: bool,
}
