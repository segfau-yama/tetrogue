use crate::game::board::component::Defeated;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::services::hold::HoldSwap;
use crate::game::hold::component::HoldEnabled;
use crate::game::mino::component::{LockDown, Shift};
use crate::game::shared::component::Player;
use crate::game::shared::config::{ControlConfig, HandlingConfig};
use crate::game::shared::message::Locked;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetris_core::services::hold::HoldService;

/// ホールドのキーが押されたとき、`HoldEnabled` が真なら、`HoldSwap::hold` で操作中のミノをホールドする(ホールド中のミノがあれば入れ替える)。
/// 入れ替えて出たミノのロックダウンは、プレイヤーの `LockDown` の値で始める。ホールドしたら、自動移動を止める(DCD)。
/// ホールドできなければ(ルールがない、ロック中、操作中のミノがない)、何もしない。
/// `Set::Lock` の中で `lock_system` のあとに動くので、ハードドロップと同時に押されたら、ミノは固定で消えていて、ホールドは起きない(ハードドロップ優先)。
/// 入れ替えたミノは、操作と重力のあとに出るので、そのフレームでは動かない。出現位置に置けないとき(ブロックアウト)は、`Set::FallCheck` が敗北にする。
pub fn hold_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    board: Single<&Board, Without<Defeated>>,
    rules: Single<(&HoldEnabled, &LockDown), With<Player>>,
    mut shift: Single<&mut Shift>,
    mut minos: Query<&mut Mino>,
) {
    if !keys.any_just_pressed(control.hold.iter().copied()) {
        return;
    }
    let (enabled, lock_down) = *rules;
    if !enabled.enabled() {
        return;
    }
    let before = minos.iter().copied().collect::<Vec<_>>();
    let after = HoldSwap::hold(before.clone(), &board);
    if after == before {
        return;
    }
    for ((mut mino, old), new) in minos.iter_mut().zip(before).zip(after) {
        let held = match (old.state(), new.state()) {
            (MinoState::Hold { .. }, MinoState::Move { .. }) => lock_down.apply(new),
            _ => new,
        };
        mino.set_if_neq(held);
    }
    let cut = shift.cut(&handling);
    shift.set_if_neq(cut);
}

/// ミノが固定されたら(`Locked`)、ホールドのロックを解除する。
pub fn unlock_system(mut locked: MessageReader<Locked>, mut minos: Query<&mut Mino>) {
    if locked.read().count() == 0 {
        return;
    }
    let before = minos.iter().copied().collect::<Vec<_>>();
    let after = HoldSwap::unlock_hold(before.clone());
    for ((mut mino, old), new) in minos.iter_mut().zip(before).zip(after) {
        if old != new {
            mino.set_if_neq(new);
        }
    }
}

/// プレイヤーに、ホールドのルールの値(`HoldEnabled`)の既定値を付ける。`Player` が追加されたときに動く。古典ルールはできない。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands) {
    commands.entity(add.entity).insert(HoldEnabled::default());
}
