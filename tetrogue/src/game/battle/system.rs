use crate::game::battle::component::{AttackQueue, BattleJudged, CountedScore, OffsetRate};
use crate::game::board::component::{DefeatCause, Defeated, Player};
use crate::game::core::models::board::Board;
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::enemy::component::{Enemy, Health, Reward};
use crate::game::run::component::{Relics, Run};
use crate::game::shared::config::{BattleConfig, RelicConfig};
use crate::game::shared::message::{Attacked, BattleWon, Locked, RunEnded};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use tetris_core::models::board::BoardModel;

/// プレイヤーに、相殺の基準(`OffsetRate`)の既定値を付ける。`Player` が追加されたときに動く。値は `battle.toml`。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BattleConfig>) {
    commands
        .entity(add.entity)
        .insert(OffsetRate::new(config.points_per_line));
}

/// 戦闘の開始時(`OnEnter(Battle)`)に、被弾予定のキューとダメージにしたスコアを空に入れ直し、前の戦闘の `Attacked` と `Locked` を空にする。
pub fn reset_system(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    mut attacked: ResMut<Messages<Attacked>>,
    mut locked: ResMut<Messages<Locked>>,
) {
    commands
        .entity(*player)
        .remove::<BattleJudged>()
        .insert((AttackQueue::default(), CountedScore::default()));
    attacked.clear();
    locked.clear();
}

/// キューの時間を進め、敵の攻撃(`Attacked`)を末尾に積む。時間を進めてから積むので、積んだ攻撃は、満タンの残り時間で始まる。
pub fn queue_system(
    time: Res<Time>,
    mut attacked: MessageReader<Attacked>,
    mut queue: Single<&mut AttackQueue, Without<Defeated>>,
) {
    let ticked = attacked
        .read()
        .fold(queue.clone().tick(time.delta()), |queue, attacked| {
            queue.push(attacked.lines, attacked.delay)
        });
    queue.set_if_neq(ticked);
}

/// スコアの増分(ドロップの点も含む)で、キューを打ち消し、余りを敵の HP へのダメージにする。
/// 増分は、`ScoreBoard::score()` と `CountedScore` の差。固定1回の得点(`LockResult::points`)は使わない。
pub fn damage_system(
    player: Single<
        (
            &ScoreBoard,
            &OffsetRate,
            &mut CountedScore,
            &mut AttackQueue,
        ),
        Without<Defeated>,
    >,
    mut health: Single<&mut Health, With<Enemy>>,
) {
    let (score_board, rate, mut counted, mut queue) = player.into_inner();
    let points = score_board.score().saturating_sub(counted.score());
    if points == 0 {
        return;
    }
    let (offset, damage) = queue.clone().offset(points, *rate);
    queue.set_if_neq(offset);
    counted.set_if_neq(CountedScore::new(score_board.score()));
    let damaged = health.damage(damage);
    health.set_if_neq(damaged);
}

/// ライン消去のない固定があったとき、時間が来た攻撃のラインを、盤面の下からせり上がらせる(`BoardModel::add_line`)。
/// ライン消去のある固定では、せり上がらない。せり上がりでブロックが盤面の上端に届いたら(トップアウト)、敗北にする。
/// ミノは固定で消えているので、せり上がりは、次のミノが出る(`Set::Next`)前に行う。
pub fn rise_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    player: Single<(Entity, &mut Board, &mut AttackQueue), Without<Defeated>>,
) {
    let (entity, mut board, mut queue) = player.into_inner();
    // すべてのメッセージを読み切る(`any` で途中で止めない)。
    let without_clear = locked
        .read()
        .filter(|locked| locked.result.lines == 0)
        .count()
        > 0;
    if !without_clear {
        return;
    }
    let (rest, lines) = queue.clone().take_due();
    if lines == 0 {
        return;
    }
    queue.set_if_neq(rest);
    let (raised, top_out) = (0..lines).fold((board.clone(), false), |(before, out), _| {
        let after = Board::add_line(before.clone());
        let out = out || Board::check_top_out(&before) || Board::check_top_out(&after);
        (after, out)
    });
    board.set_if_neq(raised);
    if top_out {
        commands
            .entity(entity)
            .insert(Defeated::new(DefeatCause::TopOut));
    }
}

/// 勝敗を決める。敵の HP が 0 なら、次の階へ進む。取れるレリックがあれば獲得画面(`RelicReward`)を挟み、なければ直接戦闘をやり直す(`Battle`)。そうでなく、プレイヤーが敗北していれば、ラン終了へ進む。
/// 両方が同時に起きたときは、敵を倒したほうを優先する。どちらも、そのときのスコアを `Run` の合計に足し、保存のための通知(`BattleWon`・`RunEnded`)を出す。
pub fn judge_system(
    mut commands: Commands,
    mut run: ResMut<Run>,
    relics: Res<Relics>,
    relic_config: Res<RelicConfig>,
    mut next: ResMut<NextState<AppState>>,
    player: Single<(Entity, &ScoreBoard, Option<&Defeated>), Without<BattleJudged>>,
    enemy: Single<(&Health, &Reward), With<Enemy>>,
) {
    let (entity, score_board, defeated) = *player;
    let (health, reward) = *enemy;
    if health.is_dead() {
        commands.entity(entity).insert(BattleJudged);
        *run = run.won(score_board.score(), reward.gold());
        commands.trigger(BattleWon {
            gold: reward.gold(),
            reached_floor: run.floor(),
        });
        next.set(if relics.candidates(&relic_config).is_empty() {
            AppState::Battle
        } else {
            AppState::RelicReward
        });
    } else if let Some(defeated) = defeated {
        commands.entity(entity).insert(BattleJudged);
        *run = run.lost(score_board.score(), defeated.cause());
        commands.trigger(RunEnded { floor: run.floor() });
        next.set(AppState::RunEnd);
    }
}
