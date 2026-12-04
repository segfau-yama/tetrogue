use crate::game::battle::component::{AttackQueue, BattleJudged, Bout, CountedScore, OffsetRate};
use crate::game::board::component::{DefeatCause, Defeated, Field};
use crate::game::core::models::board::Board;
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::logic::board::BoardService;
use crate::game::enemy::component::{Bounty, Enemy, Health};
use crate::game::run::component::{Life, Run};
use crate::game::shared::component::{BoardSize, Player};
use crate::game::shared::config::BattleConfig;
use crate::game::shared::message::{Attacked, BattleWon, Locked, RunEnded};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use tetris_core::logic::board::BoardLogic;

/// プレイヤーに、相殺の基準(`OffsetRate`)の既定値を付ける。`Player` が追加されたときに動く。値は `battle.toml`。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BattleConfig>) {
    commands
        .entity(add.entity)
        .insert(OffsetRate::new(config.points_per_line));
}

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に、前の戦闘の `Attacked` と `Locked` を空にする。
pub fn messages_clear_system(
    mut attacked: ResMut<Messages<Attacked>>,
    mut locked: ResMut<Messages<Locked>>,
) {
    attacked.clear();
    locked.clear();
}

/// キューの時間を進め、敵の攻撃(`Attacked`)を末尾に積む。時間を進めてから積むので、積んだ攻撃は、満タンの残り時間で始まる。
pub fn queue_system(
    time: Res<Time>,
    mut attacked: MessageReader<Attacked>,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    mut queue: Single<&mut AttackQueue>,
) {
    let ticked = attacked
        .read()
        .fold(queue.clone().tick(time.delta()), |queue, attacked| {
            queue.push(attacked.lines, attacked.delay)
        });
    queue.set_if_neq(ticked);
}

/// 戦闘の記録(`Bout`)を進める。経過時間は、盤面が止まっていない間(`Defeated` が付いていない間)だけ進める。最大の REN は、固定の通知(`Locked`)から取る。
pub fn record_system(
    time: Res<Time>,
    mut locked: MessageReader<Locked>,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    mut bout: Single<&mut Bout>,
) {
    let ren = locked.read().map(|locked| locked.result.ren).max();
    let recorded = ren
        .map_or(**bout, |ren| bout.with_ren(ren))
        .ticked(time.delta());
    bout.set_if_neq(recorded);
}

/// スコアの増分(ドロップの点も含む)で、キューを打ち消し、余りを敵の HP へのダメージにする。
/// ミスの止まっている間も動く(ロックアウトの固定の得点で敵を倒したときも、勝ちにするため。得点を書く system は、止まる)。
/// 増分は、`ScoreBoard::score()` と `CountedScore` の差。固定1回の得点(`LockResult::points`)は使わない。
pub fn damage_system(
    score_board: Single<&ScoreBoard>,
    rate: Single<&OffsetRate, With<Player>>,
    bout: Single<(&mut CountedScore, &mut AttackQueue)>,
    mut health: Single<&mut Health, With<Enemy>>,
) {
    let (mut counted, mut queue) = bout.into_inner();
    let points = score_board.score().saturating_sub(counted.score());
    if points == 0 {
        return;
    }
    let (offset, damage) = queue.clone().offset(points, **rate);
    queue.set_if_neq(offset);
    counted.set_if_neq(CountedScore::new(score_board.score()));
    let damaged = health.damage(damage);
    health.set_if_neq(damaged);
}

/// ライン消去のない固定があったとき、時間が来た攻撃のラインを、盤面(`Field`)の下からせり上がらせる(`BoardService::add_line`)。
/// ライン消去のある固定では、せり上がらない。せり上がりでブロックが盤面の上端に届いたら(トップアウト)、敗北にする。
/// ミノは固定で消えているので、せり上がりは、次のミノが出る(`Set::Next`)前に行う。
pub fn rise_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    field: Single<(Entity, &mut Board), Without<Defeated>>,
    mut queue: Single<&mut AttackQueue>,
) {
    let (entity, mut board) = field.into_inner();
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
        let after = BoardService::add_line(before.clone());
        let out =
            out || BoardService::check_top_out(&before) || BoardService::check_top_out(&after);
        (after, out)
    });
    board.set_if_neq(raised);
    if top_out {
        commands
            .entity(entity)
            .insert(Defeated::new(DefeatCause::TopOut));
    }
}

/// ミス(`Defeated`)の流れ。付いたとき(`Added`)に、ライフを 1 減らす(止まっている間の帯に、残りのライフを出すため)。
/// 止まる時間(`MISS_PAUSE`)を進め、終わったとき、ライフが残っていれば、盤面を新しく作り直し、攻撃のキューを空にして、`Defeated` を外す。
/// 作り直すのは、`Board` と `AttackQueue` だけ。スコア・敵の HP・攻撃バーは、そのまま引き継ぐ(Hold と Next も残る。ミノは、補充と出現が自分で出す)。
/// 敵を倒しているときは何もしない(勝ちを優先する)。ライフがないときも何もしない(`judge_system` がラン終了にする)。
pub fn miss_system(
    mut commands: Commands,
    time: Res<Time>,
    field: Single<(Entity, &mut Board, Option<&mut Defeated>), With<Field>>,
    player: Single<(&BoardSize, &mut Life), With<Player>>,
    mut queue: Single<&mut AttackQueue>,
    enemy: Single<&Health, With<Enemy>>,
) {
    // 敵を倒した更新のミスは、勝ちを優先するので、ライフを減らさない。
    if enemy.is_dead() {
        return;
    }
    let (entity, mut board, defeated) = field.into_inner();
    let Some(mut defeated) = defeated else {
        return;
    };
    let (size, mut life) = player.into_inner();
    if defeated.is_added() {
        life.set_if_neq(life.missed());
    }
    defeated.tick(time.delta());
    if !defeated.finished() || life.get() == 0 {
        return;
    }
    board.set_if_neq(Board::new(
        size.width(),
        size.visible_rows(),
        size.hidden_rows(),
    ));
    queue.set_if_neq(AttackQueue::default());
    commands.entity(entity).remove::<Defeated>();
}

/// 勝敗を決める(`Bout` に `BattleJudged` を付けて、一度だけ)。敵の HP が 0 なら、獲得画面(`Reward`)へ進む。
/// そうでなく、ミスの止まる時間が終わっていて、ライフがなければ(最後のミス)、ラン終了へ進む。ライフが残っているミスは、`miss_system` が続ける。
/// 両方が同時に起きたときは、敵を倒したほうを優先する。どちらも、そのときのスコアと、戦闘の記録(経過時間、最大の REN)を `Run` に足し、保存のための通知(`BattleWon`・`RunEnded`)を出す。
pub fn judge_system(
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
    bout: Single<(Entity, &Bout), Without<BattleJudged>>,
    score_board: Single<&ScoreBoard>,
    defeated: Option<Single<&Defeated>>,
    player: Single<(&mut Run, &Life), With<Player>>,
    enemy: Single<(&Health, &Bounty), With<Enemy>>,
) {
    let (entity, bout) = *bout;
    let (mut run, life) = player.into_inner();
    let (health, bounty) = *enemy;
    if health.is_dead() {
        commands.entity(entity).insert(BattleJudged);
        *run = run
            .record(bout.elapsed(), bout.max_ren())
            .won(score_board.score(), bounty.gold());
        commands.trigger(BattleWon {
            gold: bounty.gold(),
            reached_floor: run.floor(),
        });
        next.set(AppState::Reward);
    } else if let Some(defeated) =
        defeated.filter(|defeated| defeated.finished() && life.get() == 0)
    {
        commands.entity(entity).insert(BattleJudged);
        *run = run
            .record(bout.elapsed(), bout.max_ren())
            .lost(score_board.score(), defeated.cause());
        commands.trigger(RunEnded { floor: run.floor() });
        next.set(AppState::RunEnd);
    }
}
