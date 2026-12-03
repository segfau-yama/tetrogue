//! 画面の State(`AppState`)と、system の実行順(Update の `Set`、`OnEnter(Battle)` の `EnterSet`)。
//! State と実行順は、どの関心事の system も参照するため、`shared/` に置く。
use bevy::prelude::{States, SystemSet};
use bevy::state::state::ComputedStates;

/// 画面の State。タイトル → 戦闘 → (勝てば次の階の戦闘 / 負ければラン終了) → タイトル。
/// 戦闘の Entity は `OnEnter(Battle)` で作り、`DespawnOnExit(Battle)` で消す。次の階へは、`Battle` から `Battle` への遷移で進む。
/// カード選択とショップは、段階5で足す。
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Title,
    Battle,
    RunEnd,
}

/// ラン中(いまは `Battle` のとき。段階5で、カード選択などの State も含める)。
/// プレイヤーの Entity は、ランの間だけ残し(`DespawnOnExit(InRun)`)、戦闘をまたいで同じものを使う。
/// `Battle` から `Battle` への遷移(次の階)では、ラン中のまま変わらないので、遷移の処理は走らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InRun;

impl ComputedStates for InRun {
    type SourceStates = AppState;

    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;

    fn compute(source: AppState) -> Option<Self> {
        match source {
            AppState::Battle => Some(Self),
            AppState::Title | AppState::RunEnd => None,
        }
    }
}

/// 戦闘中の Update の実行順。上から順に実行する(`AppState::Battle` の間だけ動く)。
/// 固定の流れ(`check_spin → lock → check_lock_out → clear → fill_next → next → check_block_out`)は、
/// `Lock`(固定からライン消去まで)→ `Battle`(攻撃、ダメージ、相殺、せり上がり)→ `Next`(補充と出現)→ `FallCheck`(ブロックアウト)の順で行う。
/// そのあとの `Judge` で勝敗を決める。描画の system は `Render` に置く。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    /// 出たミノが置けるかを確かめ、置けないミノを動かさないようにする。
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    Lock,
    /// 敵の攻撃、キューへの追加、ダメージ、相殺、せり上がり。
    Battle,
    Next,
    FallCheck,
    /// 敵の HP と敗北から、勝敗を決めて State を進める。
    Judge,
    Render,
}

/// `OnEnter(Battle)` の実行順。プレイヤーと敵の Entity(プレイヤーは、ランの最初の戦闘でだけ作る)、
/// 戦闘ごとに作り直すプレイヤーの Component(盤面、スコア、キューなど)、描画の Entity の順。描画の Entity は、プレイヤーのデータから作る。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterSet {
    Player,
    Reset,
    View,
}
