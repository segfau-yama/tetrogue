//! 画面の State(`AppState`)と、system の実行順(Update の `Set`、`OnEnter(Battle)` の `EnterSet`)。
//! State と実行順は、どの関心事の system も参照するため、`shared/` に置く。
use bevy::prelude::{States, SubStates, SystemSet};
use bevy::state::state::ComputedStates;

/// 画面の State。タイトル → 戦闘 → (勝てば獲得画面(レリック → カード) → 次の階の戦闘 / 負ければラン終了 → ショップ) → タイトル。タイトルからもショップを開ける(タイトル → ショップ → タイトル)。
/// 戦闘の Entity は `OnEnter(Battle)` で作り、`DespawnOnExit(Battle)` で消す。次の階へは、`Reward` から `Battle` への遷移で進むので、戦闘は勝つたびに必ず出る。
/// 獲得画面の中の段は `RewardStep`(レリック → カード。取れるものがなければ、その段はすぐ次へ進む)。ショップ(`Shop`)はラン中ではない(`Player` がない)。
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Title,
    Battle,
    /// 戦闘に勝ったあとの獲得画面。`RewardStep` の順に、レリック(取る / 取らない)、カード(1枚選ぶ)を済ませて `Battle` へ進む。
    Reward,
    RunEnd,
    /// ショップ。ラン終了のあと、またはタイトルから入り、出るとタイトルへ戻る。ラン中ではない(`InRun` にならない)。
    Shop,
}

/// 獲得画面(`AppState::Reward`)の中の段。`Reward` に入るたびに、`Relic` から始まる。
/// `Relic`(レリックを取る / 取らない)→ `Card`(カードを1枚選ぶ)→ `Battle`。取れるものがなければ、その段はすぐ次へ進む。
#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(AppState = AppState::Reward)]
pub enum RewardStep {
    #[default]
    Relic,
    Card,
}

/// ラン中(`Battle`・`Reward`・`RunEnd` のとき。`Title`・`Shop` はラン中ではない)。
/// プレイヤーの Entity は、ランの間だけ残し(`DespawnOnExit(InRun)`)、戦闘をまたいで同じものを使う。
/// `Battle`・`Reward`・`RunEnd` の間の遷移では、ラン中のまま変わらないので、遷移の処理は走らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InRun;

impl ComputedStates for InRun {
    type SourceStates = AppState;

    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;

    fn compute(source: AppState) -> Option<Self> {
        match source {
            AppState::Battle | AppState::Reward | AppState::RunEnd => Some(Self),
            AppState::Title | AppState::Shop => None,
        }
    }
}

/// 戦闘中の Update の実行順。上から順に実行する(`AppState::Battle` の間だけ動く)。
/// 固定の流れ(`check_spin → lock → check_lock_out → clear → fill_next → next → check_block_out`)は、
/// `Lock`(固定からライン消去まで)→ `Battle`(攻撃、ダメージ、相殺、せり上がり)→ `Next`(補充と出現)→ `FallCheck`(ブロックアウト)の順で行う。
/// そのあとの `Judge` で、ミスの流れと勝敗を決める。描画の system は `Render` に置く。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    /// 出たミノが置けるかを確かめ、置けないミノを動かさないようにする。
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    /// 固定からライン消去、そのあとのホールド(`hold_system` は `lock_system` の後ろ)。ハードドロップと同時に押されたホールドは、固定でミノがなくなるので効かない。
    Lock,
    /// 敵の攻撃、キューへの追加、ダメージ、相殺、せり上がり。
    Battle,
    Next,
    FallCheck,
    /// ミスの流れ(ライフを減らし、止まる時間のあと盤面を作り直す)と、敵の HP と最後のミスから、勝敗を決めて State を進める。
    Judge,
    Render,
}

/// `OnEnter(Battle)` の実行順。`Run` → `Build` → `Spawn` の3段。各段の役割は `AGENT.md` の3.3に書く。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterSet {
    Run,
    Build,
    Spawn,
}
