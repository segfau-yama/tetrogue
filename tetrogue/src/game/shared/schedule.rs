//! 画面の State(`AppState`)と、system の実行順(Update の `Set`、`OnEnter(Battle)` の `EnterSet`)。
//! State と実行順は、どの関心事の system も参照するため、`shared/` に置く。
use bevy::prelude::{States, SystemSet};
use bevy::state::state::ComputedStates;

/// 画面の State。タイトル → 戦闘 → (勝てば獲得画面 → 次の階の戦闘(取れるものがなければ、獲得画面はすぐ戦闘へ進む) / 負ければラン終了) → タイトル。
/// 戦闘の Entity は `OnEnter(Battle)` で作り、`DespawnOnExit(Battle)` で消す。次の階へは、`Reward` から `Battle` への遷移で進むので、戦闘は勝つたびに必ず出る。
/// カード選択(段階5c。`Reward` と統合する予定)とショップは、段階5で足す。
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Title,
    Battle,
    /// 戦闘に勝ったあとのレリック獲得画面。取る / 取らないを選んで `Battle` へ進む。
    Reward,
    RunEnd,
}

/// ラン中(`Battle`・`Reward`・`RunEnd` のとき)。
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
            AppState::Title => None,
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
    /// 固定からライン消去、そのあとのホールド(`hold_system` は `lock_system` の後ろ)。ハードドロップと同時に押されたホールドは、固定でミノがなくなるので効かない。
    Lock,
    /// 敵の攻撃、キューへの追加、ダメージ、相殺、せり上がり。
    Battle,
    Next,
    FallCheck,
    /// 敵の HP と敗北から、勝敗を決めて State を進める。
    Judge,
    Render,
}

/// `OnEnter(Battle)` の実行順。親の State(`Battle`)の `OnEnter` は、計算された State(`InRun`)の `OnEnter` より先に動くので、
/// ランの最初の戦闘のプレイヤーは、`InRun` の `OnEnter` ではなく、ここ(`Run`)で作る。
/// `Run`: プレイヤーがいなければ作る(ランの開始)。永続のレリックから、ラン中の持ち物(`Relics`)を作る。
/// `Build`: ルールの値を、戦闘ごとに基準値から作り直して最終の値にする。いまはレリック(`relic_apply_system`)だけ。段階5cでカード、5eでデバフを、レリックのあとに足す(カード・デバフが修正する Component は、毎戦闘、修正の前に基準値から作り直されていること)。
/// `Spawn`: 戦闘ごとの Entity を、各関心事のフォルダが、自分の分だけ作る(印、データ、見た目)。盤面の `Field`、操作の `Controller`、ゴースト、得点板の `Scorer`、`NextPanel`、`HoldPanel`、戦闘の `Bout`、敵の `Enemy`、上端の `Banner` など。
/// 作る Entity はすべて `DespawnOnExit(Battle)` で戦闘の終わりに消える。必要な値は `Player`(ルールの値)と `Run` から読むので、`Spawn` の中の system に順番は要らない。前の戦闘の Message の掃除もここ。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterSet {
    Run,
    Build,
    Spawn,
}
