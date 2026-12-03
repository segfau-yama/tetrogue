use crate::adapter_bevy::core::models::mino::{Index, Mino};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use bevy::prelude::Message;

/// ミノが固定された1回につき1度だけ出る通知。ホールドでは出ない。
/// ハードドロップと、接地後の固定(自動落下)のどちらでも、`lock_system` が出す。
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    /// 固定したミノ。
    pub mino: Mino,
    /// 固定したマス(隠し行も含む)。
    pub cells: Vec<Index>,
    /// 消えた行の、消去前の盤面での番号(隠し行も数える)。上から順。
    pub rows: Vec<usize>,
    /// 判定と加点の結果。スピン、ライン数、Back-to-Back、REN、Perfect Clear、加点。
    /// 表示は、これを使い、同じ計算をしない。ドロップの点は含まない。
    pub result: LockResult,
}

/// ミノを1つ固定したときの結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockResult {
    /// スピンで固定したとき真。
    pub spin: bool,
    /// 消えたライン数。
    pub lines: usize,
    /// 点数に 1.5 倍を掛けたとき真。
    pub back_to_back: bool,
    /// REN。消去が続いた回数から 1 を引いた数。消去がなければ 0。
    pub ren: u32,
    pub perfect_clear: bool,
    /// この固定で加えた点数(ドロップの点は含まない)。レベルの倍率を含む。
    pub points: u64,
}

impl LockResult {
    /// `BevyPlacementService::clear` の前後の得点板から、結果を求める。
    /// `before` はライン消去の前(ドロップの点を加えたあと)、`after` は消去を記録して加点したあと。
    pub fn new(before: &ScoreBoard, after: &ScoreBoard) -> Self {
        let lines = after.last_lines() as usize;
        let cleared = lines > 0;
        // Back-to-Back の対象は、4 ライン消去と、1 ライン以上を消したスピン。
        let eligible = lines >= 4 || (after.spin() && cleared);
        Self {
            spin: after.spin(),
            lines,
            back_to_back: eligible && before.back_to_back(),
            ren: if cleared {
                after.combo().saturating_sub(1)
            } else {
                0
            },
            perfect_clear: cleared && after.perfect_clear(),
            points: after.score().saturating_sub(before.score()),
        }
    }
}
