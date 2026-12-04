use crate::game::card::component::{Offers, Pick};
use crate::game::shared::component::{Card, Group, Instances, Limit, Player};
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::{AppState, RewardStep};
use crate::game::shared::system::Grant;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};
use std::collections::BTreeMap;

/// 提示するカードの数の上限。
const OFFER_COUNT: usize = 3;

/// 定義の読み取り(`Entity`、`Name`、`Limit`、持っている数、組)。
type Definition = (
    Entity,
    &'static Name,
    &'static Limit,
    Option<&'static Instances>,
    Option<&'static Group>,
);

/// カードの段(`OnEnter(RewardStep::Card)`)で、提示するカードを選ぶ(`Offers`)。画面の Entity に付ける(段を出ると消える)。
/// 候補は、持っている数(`Instances`)が `Limit` 未満のカードの定義。組のない定義は1枚ずつ、同じ組(`Group`)の定義は組ごとに1つの候補にして、ランダムな順に並べ、最大 `OFFER_COUNT` 個を選ぶ。
/// 選んだ組からは、ランダムに1枚だけ提示する(1回の提示に同じ組は1枚まで)。最後に `Name` の順に並べ直す。
/// 候補が空なら、提示を作らずに戦闘へ進む(`card_setup_system` は、提示がなければ画面を作らない)。
pub fn offer_system(
    mut commands: Commands,
    definitions: Query<Definition, With<Card>>,
    mut next: ResMut<NextState<AppState>>,
) {
    // 候補の1つは、組のない定義1枚か、1つの組の全員(組ごとに1つ)。
    let mut ungrouped = Vec::new();
    let mut grouped = BTreeMap::<&str, Vec<(&str, Entity)>>::new();
    for (entity, name, limit, instances, group) in &definitions {
        if instances.map_or(0, |instances| instances.len()) >= limit.get() as usize {
            continue;
        }
        match group {
            Some(group) => grouped
                .entry(group.name())
                .or_default()
                .push((name.as_str(), entity)),
            None => ungrouped.push(vec![(name.as_str(), entity)]),
        }
    }
    let mut candidates = ungrouped;
    candidates.extend(grouped.into_values());
    if candidates.is_empty() {
        next.set(AppState::Battle);
        return;
    }
    let mut rng = rand::rng();
    candidates.shuffle(&mut rng);
    let mut offers = candidates
        .into_iter()
        .take(OFFER_COUNT)
        .filter_map(|members| members.choose(&mut rng).copied())
        .collect::<Vec<_>>();
    offers.sort();
    commands.spawn((
        Offers::new(offers.into_iter().map(|(_, entity)| entity).collect()),
        DespawnOnExit(RewardStep::Card),
    ));
}

/// 項目が決定されたら(`MessageReader<MenuChosen>`)、選んだカードの定義に `Grant` を積んで、戦闘(次の階)へ進む。選択と決定を見るのは `menu_input_system`。
/// 動くのは、`Pick` を持つ項目だけ(レリックの段の項目の、古い `MenuChosen` は無視する)。取らない選択はない。
pub fn card_system(
    mut commands: Commands,
    mut chosen: MessageReader<MenuChosen>,
    picks: Query<&Pick>,
    player: Single<Entity, With<Player>>,
    mut next: ResMut<NextState<AppState>>,
) {
    for MenuChosen(item) in chosen.read() {
        let Ok(pick) = picks.get(*item) else {
            continue;
        };
        commands
            .entity(pick.definition())
            .queue(Grant::new(*player));
        next.set(AppState::Battle);
        return;
    }
}
