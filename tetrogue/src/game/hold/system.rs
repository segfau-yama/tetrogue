use crate::game::board::component::Defeated;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::services::hold::HoldSwap;
use crate::game::hold::component::Hold;
use crate::game::mino::component::{LockDownRule, Shift};
use crate::game::shared::component::{Caption, Limit, Player, Price, Relic};
use crate::game::shared::config::{ControlConfig, HandlingConfig};
use crate::game::shared::message::Locked;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetris_core::services::hold::HoldService;

/// ホールドのキーが押されたとき、`Hold` があるときだけ、`HoldSwap::hold` で操作中のミノをホールドする(ホールド中のミノがあれば入れ替える)。
/// 入れ替えて出たミノのロックダウンは、プレイヤーの `LockDownRule` の値で始める。ホールドしたら、自動移動を止める(DCD)。
/// ホールドできなければ(`Hold` がない、ロック中、操作中のミノがない)、何もしない。
/// `Set::Lock` の中で `lock_system` のあとに動くので、ハードドロップと同時に押されたら、ミノは固定で消えていて、ホールドは起きない(ハードドロップ優先)。
/// 入れ替えたミノは、操作と重力のあとに出るので、そのフレームでは動かない。出現位置に置けないとき(ブロックアウト)は、`Set::FallCheck` が敗北にする。
pub fn hold_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    board: Single<&Board, Without<Defeated>>,
    lock_down: Single<&LockDownRule, (With<Player>, With<Hold>)>,
    mut shift: Single<&mut Shift>,
    mut minos: Query<&mut Mino>,
) {
    if !keys.any_just_pressed(control.hold.iter().copied()) {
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

/// レリックの定義(Hold)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn relic_define_system(mut commands: Commands) {
    commands.spawn((
        Relic,
        Hold,
        Limit::new(1),
        Price::new(200),
        Caption::new("Hold", "HOLD", "ミノを1つ取っておける"),
        Name::new("hold"),
    ));
}
