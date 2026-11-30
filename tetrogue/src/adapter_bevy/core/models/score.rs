use super::spin::TSpin;

/// スコア。加算は上限で止まる。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score(pub u64);

impl Score {
    /// `points` を足したスコア。`u64` の上限を超えない。
    pub fn added(self, points: u64) -> Self {
        Self(self.0.saturating_add(points))
    }
}

/// 連続の状態。Back-to-Back と、消去が続いた回数(REN の元)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    /// 直前の消去までが Back-to-Back の対象で、途切れていないとき真。
    pub back_to_back: bool,
    /// 消去が続いた回数。消去のない固定で 0 に戻る。REN はこれから 1 を引いた数。
    pub combo: u32,
}

/// ミノを1つ固定したときの結果。演出が、同じ計算をせずに使えるようにする。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockScore {
    pub spin: TSpin,
    /// 消えたライン数。
    pub lines: usize,
    /// 点数に 1.5 倍を掛けたとき真。
    pub back_to_back: bool,
    /// REN。消去が続いた回数から 1 を引いた数。消去がなければ 0。
    pub ren: u32,
    pub perfect_clear: bool,
    /// この固定で加えた点数(ドロップの点は含まない)。
    pub points: u64,
}
