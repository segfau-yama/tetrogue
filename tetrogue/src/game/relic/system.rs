use crate::game::board::component::{MinoColors, Player};
use crate::game::hold::component::HoldEnabled;
use crate::game::mino::component::{GhostVisible, LockDown, RotationRule};
use crate::game::next::component::{NextVisible, SpawnRule};
use crate::game::relic::component::{Decision, Offer, RewardMenu};
use crate::game::run::component::Relics;
use crate::game::shared::config::{ControlConfig, RelicConfig, RelicKind};
use crate::game::shared::schedule::AppState;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Build`)に、持っているレリック(`Relics`)から、ルールの値をまるごと作り直して、プレイヤーに入れる。
/// 既定値(`Player` の追加を見る各関心事の observer)の上に書くので、持っていないレリックの値は、古典ルールの既定値になる。
/// `Changed` は使わない: 毎戦闘、基準値から作り直すので、前の戦闘の値は残らない(ランの最初の戦闘から、永続のレリックが効く)。
/// 書くのは、レリックが持ち主のルールの値(`RotationRule`・`SpawnRule`・`HoldEnabled`・`GhostVisible`・`MinoColors`・`LockDown`・`NextVisible`)だけ。
/// 点数表(`ScoreTable`)や盤面の閾値には触れない。
pub fn relic_apply_system(
    mut commands: Commands,
    relics: Res<Relics>,
    config: Res<RelicConfig>,
    player: Single<Entity, With<Player>>,
) {
    let owned = |kind| relics.count(kind) > 0;
    commands.entity(*player).insert((
        if owned(RelicKind::Srs) {
            RotationRule::Srs
        } else {
            RotationRule::Normal
        },
        if owned(RelicKind::SevenBag) {
            SpawnRule::SevenBag
        } else {
            SpawnRule::Random
        },
        HoldEnabled::new(owned(RelicKind::Hold)),
        GhostVisible::new(owned(RelicKind::Ghost)),
        MinoColors::new(owned(RelicKind::Color)),
        {
            let (count, time) = config.lock_down(relics.count(RelicKind::LockDown));
            LockDown::new(count, time)
        },
        NextVisible::new(relics.count(RelicKind::Next) as usize),
    ));
}

/// 獲得画面(`OnEnter(RelicReward)`)で、取れるレリックから、ランダムに1つ選んで提示する(`Offer`)。選択の `RewardMenu` と一緒に、画面の Entity に付ける。
/// 候補があるときだけ、`judge_system` がこの State へ進めるので、候補が空になることはない。空なら、画面を出さずに戦闘へ進む。
pub fn offer_system(
    mut commands: Commands,
    relics: Res<Relics>,
    config: Res<RelicConfig>,
    mut next: ResMut<NextState<AppState>>,
) {
    let candidates = relics.candidates(&config);
    if candidates.is_empty() {
        next.set(AppState::Battle);
        return;
    }
    let offer = candidates[rand::random_range(0..candidates.len())];
    commands.spawn((
        Offer::new(offer),
        RewardMenu::default(),
        DespawnOnExit(AppState::RelicReward),
    ));
}

/// 上下のキーで項目を選び、決定キーで実行する。上のキーが先に効く。
/// 「取る」は、提示されたレリックを `Relics` に足す。どちらも、戦闘(次の階)へ進む。
pub fn reward_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut screen: Single<(&mut RewardMenu, &Offer)>,
    mut relics: ResMut<Relics>,
    mut next: ResMut<NextState<AppState>>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let (menu, offer) = &mut *screen;
    if pressed(&control.menu_up) {
        let moved = menu.up();
        menu.set_if_neq(moved);
    } else if pressed(&control.menu_down) {
        let moved = menu.down();
        menu.set_if_neq(moved);
    }
    if pressed(&control.menu_confirm) {
        if menu.selected() == Decision::Take {
            *relics = relics.clone().add(offer.kind());
        }
        next.set(AppState::Battle);
    }
}
