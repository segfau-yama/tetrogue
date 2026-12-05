use crate::game::board::component::Defeated;
use crate::game::core::adapter::Active;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, LockDownState, MinoKind};
use crate::game::hold::component::{BlockHold, Hold, HoldLocked, Stored};
use crate::game::mino::component::{LockDownRule, Shift};
use crate::game::score::component::ClearBonus;
use crate::game::shared::component::{
    ActiveEffect, Caption, Card, Debuff, Group, Limit, Player, Price, Relic,
};
use crate::game::shared::config::{ControlConfig, HandlingConfig};
use crate::game::shared::message::Locked;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// ホールド中のミノ(`Stored`)の読み取り。操作中(`Active`)とは別の Entity であることを `Without<Active>` で示す。
type StoredQuery<'w, 's> =
    Query<'w, 's, (Entity, &'static MinoKind, Has<HoldLocked>), (With<Stored>, Without<Active>)>;

/// ホールドのキーが押されたとき、`Hold` があり `BlockHold` が有効でないときだけ、操作中のミノ(`Active`)をホールド(`Stored` + `HoldLocked`)にする(すでに `Stored` のミノがあれば入れ替える)。
/// 入れ替えて出たミノは、その種類の出現位置に北向きで置き、ロックダウンはプレイヤーの `LockDownRule` の値で始める。ホールドしたら、自動移動を止める(DCD)。
/// ホールドできなければ(`Hold` がない、`BlockHold` が有効、`HoldLocked` が付いている、操作中のミノがない)、何もしない。
/// `Set::Lock` の中で `lock_system` のあとに動くので、ハードドロップと同時に押されたら、ミノは固定で消えていて、ホールドは起きない(ハードドロップ優先)。
/// 入れ替えたミノは、操作と重力のあとに出るので、そのフレームでは動かない。出現位置に置けないとき(ブロックアウト)は、`Set::FallCheck` が敗北にする。
#[allow(clippy::too_many_arguments)]
pub fn hold_system(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    board: Single<&Board, Without<Defeated>>,
    lock_down: Single<&LockDownRule, (With<Player>, With<Hold>)>,
    block_hold: Query<(), (With<BlockHold>, ActiveEffect)>,
    mut shift: Single<&mut Shift>,
    active: Single<Entity, (With<Active>, Without<Stored>)>,
    stored: StoredQuery,
) {
    if !block_hold.is_empty() || !keys.any_just_pressed(control.hold.iter().copied()) {
        return;
    }
    let stored_entry = stored.iter().next();
    if let Some((_, _, true)) = stored_entry {
        return;
    }
    commands
        .entity(*active)
        .remove::<(Active, Index, Direction, LockDownState)>()
        .insert((Stored, HoldLocked));
    if let Some((stored_entity, stored_kind, false)) = stored_entry {
        let index = stored_kind.spawn_index(&board);
        commands.entity(stored_entity).remove::<Stored>().insert((
            Active,
            index,
            Direction::North,
            lock_down.state(index.i),
        ));
    }
    let cut = shift.cut(&handling);
    shift.set_if_neq(cut);
}

/// ミノが固定されたら(`Locked`)、ホールドのロック(`HoldLocked`)を解除する。
pub fn unlock_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    stored: Query<Entity, (With<Stored>, With<HoldLocked>)>,
) {
    if locked.read().count() == 0 {
        return;
    }
    for entity in &stored {
        commands.entity(entity).remove::<HoldLocked>();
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

/// デバフの定義(Hold 禁止)を作る(`Startup`)。アプリの間ずっと残る。
pub fn debuff_define_system(mut commands: Commands) {
    commands.spawn((
        Debuff,
        BlockHold,
        Caption::new("Hold 禁止", "NOHOLD", "ホールドが使えない"),
        Name::new("block_hold"),
    ));
}

/// 代償つき強化カードの定義(Hold 禁止の代償)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn card_define_system(mut commands: Commands) {
    commands.spawn((
        Card,
        BlockHold,
        ClearBonus::new(50),
        Group::new("tradeoff"),
        Limit::new(1),
        Caption::new(
            "Hold 禁止の代償",
            "NOHOLD",
            "ホールドが使えない代わりに、消去スコア +50%",
        ),
        Name::new("tradeoff_block_hold"),
    ));
}
