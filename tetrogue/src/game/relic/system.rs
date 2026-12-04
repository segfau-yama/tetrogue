use crate::game::board::component::Colored;
use crate::game::hold::component::Hold;
use crate::game::mino::component::{Ghost, LockDownRule, Srs};
use crate::game::next::component::{NextCount, SevenBag};
use crate::game::relic::component::{Offer, Take};
use crate::game::run::component::Relics;
use crate::game::shared::component::Player;
use crate::game::shared::config::{ControlConfig, RelicConfig, RelicKind};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Build`)に、持っているレリック(`Relics`)から、ルールの値をまるごと作り直して、プレイヤーに入れる。
/// 能力の印(`Srs`・`SevenBag`・`Hold`・`Ghost`・`Colored`)は、持っていれば付け、持っていなければ外す(ないのが古典ルール)。値(`LockDownRule`・`NextCount`)は、毎回入れ直す。
/// 付けと外しの両方を毎戦闘行うので、何度流しても、前の戦闘の値は残らない(ランの最初の戦闘から、永続のレリックが効く)。
/// 書くのは、レリックが持ち主のルールの値だけ。点数表(`ScoreTable`)や盤面の閾値には触れない。
pub fn relic_apply_system(
    mut commands: Commands,
    relics: Res<Relics>,
    config: Res<RelicConfig>,
    player: Single<Entity, With<Player>>,
) {
    let owned = |kind| relics.count(kind) > 0;
    let (count, time) = config.lock_down(relics.count(RelicKind::LockDown));
    let mut player = commands.entity(*player);
    set_flag(&mut player, owned(RelicKind::Srs), Srs);
    set_flag(&mut player, owned(RelicKind::SevenBag), SevenBag);
    set_flag(&mut player, owned(RelicKind::Hold), Hold);
    set_flag(&mut player, owned(RelicKind::Ghost), Ghost);
    set_flag(&mut player, owned(RelicKind::Color), Colored);
    player.insert((
        LockDownRule::new(count, time),
        NextCount::new(relics.count(RelicKind::Next) as usize),
    ));
}

/// 能力の印を、`on` なら付け、そうでなければ外す。
fn set_flag<T: Component>(player: &mut EntityCommands, on: bool, flag: T) {
    if on {
        player.insert(flag);
    } else {
        player.remove::<T>();
    }
}

/// 獲得画面(`OnEnter(Reward)`)で、取れるレリックから、ランダムに1つ選んで提示する(`Offer`)。選択の `Menu` と一緒に、画面の Entity に付ける。
/// 候補が空なら、提示を作らずに戦闘へ進む(`reward_setup_system` は、提示がなければ画面を作らない)。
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
        Menu::new(2),
        DespawnOnExit(AppState::Reward),
    ));
}

/// 上下のキーで項目を選び、決定キーで実行する。上のキーが先に効く。
/// 「取る」(`Take` の項目)は、提示されたレリックを `Relics` に足す。どちらも、戦闘(次の階)へ進む。
pub fn reward_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut screen: Single<(&mut Menu, &Offer)>,
    takes: Query<&MenuItem, With<Take>>,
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
        if takes.iter().any(|item| menu.selects(item)) {
            *relics = relics.clone().add(offer.kind());
        }
        next.set(AppState::Battle);
    }
}
