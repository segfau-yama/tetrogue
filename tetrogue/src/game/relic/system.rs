use crate::game::relic::component::{Offer, RewardItem, RewardMenu, Take};
use crate::game::save::component::Profile;
use crate::game::shared::component::{Instances, Limit, Player, Relic};
use crate::game::shared::config::ControlConfig;
use crate::game::shared::schedule::AppState;
use crate::game::shared::system::Grant;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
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

/// 獲得画面(`OnEnter(Reward)`)で、取れるレリックの定義(持っている数が `Limit` 未満)から、ランダムに1つ選んで提示する(`Offer`)。選択の `RewardMenu` と一緒に、画面の Entity に付ける。
/// 永続のレリックも、持っている数に入る。候補は `Name` の順に並べてから選ぶ(登録の順に左右されない)。
/// 候補が空なら、提示を作らずに戦闘へ進む(`reward_setup_system` は、提示がなければ画面を作らない)。
pub fn offer_system(
    mut commands: Commands,
    definitions: Query<(Entity, &Name, &Limit, Option<&Instances>), With<Relic>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let mut candidates = definitions
        .iter()
        .filter(|(_, _, limit, instances)| {
            instances.map_or(0, |instances| instances.len()) < limit.get() as usize
        })
        .map(|(entity, name, _, _)| (name.as_str(), entity))
        .collect::<Vec<_>>();
    candidates.sort();
    if candidates.is_empty() {
        next.set(AppState::Battle);
        return;
    }
    let (_, offer) = candidates[rand::random_range(0..candidates.len())];
    commands.spawn((
        Offer::new(offer),
        RewardMenu::default(),
        DespawnOnExit(AppState::Reward),
    ));
}

/// 上下のキーで項目を選び、決定キーで、選んでいる項目を実行する。上のキーが先に効く。
/// 「取る」(`Take` の項目)は、提示された定義に `Grant` を積む。どちらも、戦闘(次の階)へ進む。
pub fn reward_system(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut screen: Single<(&mut RewardMenu, &Offer)>,
    items: Query<(&RewardItem, Has<Take>)>,
    player: Single<Entity, With<Player>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let (menu, offer) = &mut *screen;
    let len = items.iter().count();
    if pressed(&control.menu_up) {
        let moved = menu.up(len);
        menu.set_if_neq(moved);
    } else if pressed(&control.menu_down) {
        let moved = menu.down(len);
        menu.set_if_neq(moved);
    }
    if pressed(&control.menu_confirm) {
        let taken = items
            .iter()
            .any(|(item, take)| take && item.index() == menu.selected());
        if taken {
            commands
                .entity(offer.definition())
                .queue(Grant::new(*player));
        }
        next.set(AppState::Battle);
    }
}
