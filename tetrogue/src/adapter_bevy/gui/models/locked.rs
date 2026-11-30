use crate::adapter_bevy::core::models::mino::Index;
use crate::adapter_bevy::core::models::score::LockScore;
use crate::adapter_bevy::gui::models::GuiMino;
use bevy::prelude::Message;

/// ミノが固定された1回につき1度だけ出る、演出用の通知。ホールドでは出ない。
/// ハードドロップと、接地後の固定(自動落下)で出る。ゲームの状態は変えない。
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct GuiLocked {
    /// 固定された更新の最初のミノ。ハードドロップなら、落とす前の位置。
    pub from: GuiMino,
    /// 固定されたミノ。
    pub landed: GuiMino,
    /// ハードドロップによる固定なら真。
    pub hard_drop: bool,
    /// 固定したマス(隠し行も含む)。
    pub cells: Vec<Index>,
    /// 消えた行の、消去前の盤面での番号(隠し行も数える)。上から順。
    pub rows: Vec<usize>,
    /// 判定と加点の結果。スピンの種類、ライン数、Back-to-Back、REN、Perfect Clear、加点。
    /// 演出は、これを使い、同じ計算をしない。ドロップの点は含まない。
    pub result: LockScore,
}
