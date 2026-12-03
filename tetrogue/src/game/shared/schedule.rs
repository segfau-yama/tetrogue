//! system の実行順(Update の `Set`、Startup の `StartupSet`)。段階4で、画面の State(タイトル、戦闘など)もここに置く予定。
//! 実行順と State は、どの関心事の system も参照するため、`shared/` に置く。
use bevy::prelude::SystemSet;

/// Update の実行順。上から順に実行する。
/// 固定の流れ(`check_spin → lock → check_lock_out → clear → fill_next → next → check_block_out`)は、
/// `Lock`(固定からライン消去まで)→ `Next`(補充と出現)→ `FallCheck`(ブロックアウト)の順で行う。
/// 描画の system は `Render` に置く。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    /// 出たミノが置けるかを確かめ、置けないミノを動かさないようにする。
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    Lock,
    Next,
    FallCheck,
    Render,
}

/// Startup の実行順。プレイヤーの Entity、画像、描画の Entity の順。描画の Entity は、プレイヤーのデータから作る。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum StartupSet {
    Player,
    Assets,
    View,
}
