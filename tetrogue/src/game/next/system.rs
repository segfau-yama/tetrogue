use crate::game::board::component::{Defeated, Field};
use crate::game::core::adapter::Active;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, MinoKind};
use crate::game::mino::component::LockDownRule;
use crate::game::next::component::{
    HideNext, NEXT_LEN, NEXT_LIMIT, Next, NextCount, Queued, SevenBag,
};
use crate::game::shared::component::{Caption, Debuff, Limit, Player, Price, Relic};
use crate::game::shared::schedule::AppState;
use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use tetris_core::services::supply::SupplyService;

/// 待ち行列(`Queued`)のミノが `NEXT_LEN` 個未満なら、`S::supply` で補充する(足りない分の Entity を作る。戦闘が終わると消える)。
/// 補充の仕方は、`S`(供給の規則)で選ぶ。`SevenBag` の有無で、`S` と `Rule`(`Player` の絞り込み)を変えて2回登録し、合うほうだけが動く。
/// 画面に出す数(`NextCount`)とは関係なく、内部の待ち行列を保つ。
/// 敗北したら止まる。
pub fn refill_system<S: SupplyService<Minos = Vec<MinoKind>>, Rule: QueryFilter>(
    mut commands: Commands,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    _rule: Single<(), (With<Player>, Rule)>,
    queued: Query<(), With<Queued>>,
) {
    let waiting = queued.iter().count();
    if waiting >= NEXT_LEN {
        return;
    }
    for (offset, kind) in S::supply().into_iter().enumerate() {
        commands.spawn((
            kind,
            Queued::new((waiting + offset) as u32),
            DespawnOnExit(AppState::Battle),
        ));
    }
}

/// 操作中のミノ(`Active`)がなく、待ち行列の先頭(`Queued` の `count == 0`)があれば、その Entity を操作中(`Active`)にして出現させる。
/// 出現位置は盤面から決まり、ロックダウンはプレイヤーの `LockDownRule` の値で始める。残りの待ち行列は1つずつ繰り上げる。
/// 先頭が存在しないときは、残りの待ち行列も繰り上げない。
pub fn spawn_system(
    mut commands: Commands,
    board: Single<&Board, Without<Defeated>>,
    lock_down: Single<&LockDownRule, With<Player>>,
    active: Query<(), With<Active>>,
    mut queued: Query<(Entity, &MinoKind, &mut Queued)>,
) {
    if !active.is_empty() {
        return;
    }
    let Some((head_entity, head_kind)) = queued
        .iter()
        .find(|(_, _, q)| q.count() == 0)
        .map(|(entity, kind, _)| (entity, *kind))
    else {
        return;
    };
    let index = head_kind.spawn_index(&board);
    commands.entity(head_entity).remove::<Queued>().insert((
        Active,
        index,
        Direction::North,
        lock_down.state(index.i),
    ));
    for (entity, _, mut q) in &mut queued {
        if entity != head_entity {
            let next = q.decrement();
            q.set_if_neq(next);
        }
    }
}

/// プレイヤーに、Next の表示数(`NextCount`)の基準値(0。表示しない)を付ける。`Player` が追加されたときに動く。
/// 順番の規則(`SevenBag`)の印は付けない(ないのが古典ルールの完全ランダム)。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands) {
    commands.entity(add.entity).insert(NextCount::default());
}

/// レリックの定義(Next の表示、7種1巡)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn relic_define_system(mut commands: Commands) {
    commands.spawn((
        Relic,
        Next,
        Limit::new(NEXT_LIMIT),
        Price::new(100),
        Caption::new(
            "Next 表示",
            "NEXT",
            "次に出るミノが見える。重ねるごとに1つ増える",
        ),
        Name::new("next"),
    ));
    commands.spawn((
        Relic,
        SevenBag,
        Limit::new(1),
        Price::new(200),
        Caption::new("7種1巡", "7BAG", "ミノが7種ずつ1巡して出る"),
        Name::new("seven_bag"),
    ));
}

/// デバフの定義(Next 隠し)を作る(`Startup`)。アプリの間ずっと残る。
pub fn debuff_define_system(mut commands: Commands) {
    commands.spawn((
        Debuff,
        HideNext,
        Caption::new("Next 隠し", "NONEXT", "Next が見えなくなる"),
        Name::new("hide_next"),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の子の Next の表示(`Next`)の数から、`NextCount` を作り直す。0個なら 0(表示しない)。定義(親を持たない)は数えない。
pub fn next_count_system(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    sources: Query<&ChildOf, With<Next>>,
) {
    let stacks = sources
        .iter()
        .filter(|child_of| child_of.parent() == *player)
        .count();
    commands.entity(*player).insert(NextCount::new(stacks));
}
