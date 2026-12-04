use crate::game::relic::component::Gained;
use crate::game::save::component::Profile;
use crate::game::shared::component::{Instances, Limit, Player, Relic};
use crate::game::shared::schedule::AppState;
use crate::game::shared::system::Grant;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// `Player` ができたとき(`On<Add<Player>>`)、永続のレリック(`Profile`)を、`Player` に戻す。保存名ごとに、定義の `Name` が合うものへ、数だけ `Grant` を積む(上限は `Grant` が守る)。
/// 保存名に合う定義がなければ、警告を出して飛ばす(セーブは書き換えない)。
/// 定義は `Startup` で作られるので、`Startup` より前に `Player` を作ると戻らない。本来の流れ(`Player` は `OnEnter(Battle)` で作る)では起きない。
pub fn restore_relics_system(
    add: On<Add<Player>>,
    mut commands: Commands,
    profile: Res<Profile>,
    definitions: Query<(Entity, &Name, &Limit), With<Relic>>,
) {
    for (key, &count) in profile.relics() {
        let Some((definition, _, limit)) =
            definitions.iter().find(|(_, name, _)| name.as_str() == key)
        else {
            warn!("セーブに、知らないレリックの名前がある。飛ばす: {key}");
            continue;
        };
        for _ in 0..count.min(limit.get()) {
            commands.entity(definition).queue(Grant::new(add.entity));
        }
    }
}

/// 獲得画面に入ったとき(`OnEnter(Reward)`)、取れるレリックの定義(持っている数が `Limit` 未満)から、ランダムに1つ選んで、自動で `Player` に持たせる(`Grant`)。
/// 永続のレリックも、持っている数に入る。候補は `Name` の順に並べてから選ぶ(登録の順に左右されない)。
/// 取ったものは `Gained`(定義と、取る前の数)として、画面の Entity に付ける。候補が空なら、何もしない。
pub fn gain_system(
    mut commands: Commands,
    definitions: Query<(Entity, &Name, &Limit, Option<&Instances>), With<Relic>>,
    player: Single<Entity, With<Player>>,
) {
    let mut candidates = definitions
        .iter()
        .map(|(entity, name, limit, instances)| {
            (
                name.as_str(),
                entity,
                limit.get() as usize,
                instances.map_or(0, |instances| instances.len()),
            )
        })
        .filter(|&(_, _, limit, owned)| owned < limit)
        .collect::<Vec<_>>();
    candidates.sort();
    if candidates.is_empty() {
        return;
    }
    let (_, definition, _, before) = candidates[rand::random_range(0..candidates.len())];
    commands.entity(definition).queue(Grant::new(*player));
    commands.spawn((
        Gained::new(definition, before),
        DespawnOnExit(AppState::Reward),
    ));
}
