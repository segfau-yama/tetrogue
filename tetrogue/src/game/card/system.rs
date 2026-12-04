use crate::game::card::component::{Offers, Pick};
use crate::game::shared::component::{Card, Instances, Limit, Player};
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::{AppState, RewardStep};
use crate::game::shared::system::Grant;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;
use rand::seq::IndexedRandom;

/// 提示するカードの数の上限。
const OFFER_COUNT: usize = 3;

/// カードの段(`OnEnter(RewardStep::Card)`)で、提示するカードを選ぶ(`Offers`)。画面の Entity に付ける(段を出ると消える)。
/// 候補は、持っている数(`Instances`)が `Limit` 未満のカードの定義。`Name` の順に並べてから、重ならないように最大 `OFFER_COUNT` 枚を選び、`Name` の順に並べ直す。
/// 候補が空なら、提示を作らずに戦闘へ進む(`card_setup_system` は、提示がなければ画面を作らない)。
pub fn offer_system(
    mut commands: Commands,
    definitions: Query<(Entity, &Name, &Limit, Option<&Instances>), With<Card>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let mut candidates = definitions
        .iter()
        .filter(|(_, _, limit, instances)| {
            instances.map_or(0, |instances| instances.len()) < limit.get() as usize
        })
        .map(|(entity, name, _, _)| (name.as_str(), entity))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        next.set(AppState::Battle);
        return;
    }
    candidates.sort();
    let mut offers = candidates
        .choose_multiple(&mut rand::rng(), OFFER_COUNT)
        .copied()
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
