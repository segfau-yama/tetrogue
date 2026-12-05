//! HOLD の枠の Entity(`HoldPanel`)の作成と、ホールド中のミノの描画。`Hold` がない(古典ルール)か `BlockHold` が発動しているときは、枠は作らない。
//! 枠は盤面の左(被弾予定のゲージの左)に、盤面の上端にそろえて置く。
use crate::game::board::component::Display;
use crate::game::core::models::mino::{Direction, MinoKind};
use crate::game::hold::component::{BlockHold, Hold, HoldLocked, HoldPanel, Stored};
use crate::game::mino::view::{Blocks, offsets};
use crate::game::shared::component::{ActiveDebuff, BoardSize, Player};
use crate::game::shared::layout::{
    CELL, FONT, HEADER, HEADER_COLOR, HEADER_PADDING, MINI_CELL, SIDE_PANEL, Z_BLOCK, Z_GRID,
    Z_PANEL, Z_TEXT, left_panel, text_font,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Frame;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// ホールドのミノを置く場所の高さ。
pub const SLOT: f32 = 88.0;
/// ホールドが使用済み(`HoldLocked`。固定するまで使えない)のミノの不透明度。元の色のまま、暗くする。
pub const LOCKED_ALPHA: f32 = 0.35;

/// HOLD 枠の(中心、大きさ)。
fn panel(board: &BoardSize) -> (Vec2, Vec2) {
    left_panel(board, HEADER + SLOT)
}

/// ホールドのミノの中心。
fn slot(board: &BoardSize) -> Vec2 {
    let (center, size) = panel(board);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - SLOT / 2.0)
}

/// HOLD の枠の Entity(`HoldPanel`)。地と外枠、見出しの帯と文字(`Text2d`)を持つ。戦闘の開始時に作り、戦闘が終わると消える。
/// `Hold` がないか、`BlockHold` が発動しているときは作らない。
pub fn hold_setup_system(
    mut commands: Commands,
    board: Single<&BoardSize, (With<Player>, With<Hold>)>,
    block_hold: Query<(), (With<BlockHold>, With<ActiveDebuff>)>,
) {
    if !block_hold.is_empty() {
        return;
    }
    let (center, size) = panel(&board);
    commands
        .spawn((
            HoldPanel,
            DespawnOnExit(AppState::Battle),
            Frame::new(size),
            Transform::from_translation(center.extend(Z_PANEL)),
        ))
        .with_children(|panel| {
            let header = Vec2::new(0.0, size.y / 2.0 - HEADER / 2.0);
            panel.spawn((
                Sprite::from_color(HEADER_COLOR, Vec2::new(SIDE_PANEL, HEADER)),
                Transform::from_translation(header.extend(Z_GRID - Z_PANEL)),
                children![(
                    Text2d::new("HOLD"),
                    text_font(FONT),
                    Anchor::CENTER_LEFT,
                    Transform::from_xyz(HEADER_PADDING - SIDE_PANEL / 2.0, 0.0, Z_TEXT),
                )],
            ));
        });
}

/// `hold_mino_system` が更新する、ホールド中のミノの Entity の Component。
type HoldLook = (
    Entity,
    Ref<'static, MinoKind>,
    Ref<'static, Stored>,
    Ref<'static, Display>,
    Option<Ref<'static, HoldLocked>>,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// ホールド中(`Stored`)のミノを、枠の中に小さく置く。ホールドが使用済み(`HoldLocked`)の間は、暗く(`LOCKED_ALPHA`)描く。
/// `Stored` の追加・`HoldLocked` の着脱(`RemovedComponents`)など、見た目に関わる変化があったときだけ更新する。
pub fn hold_mino_system(
    board: Single<&BoardSize, With<Player>>,
    mut unlocked: RemovedComponents<HoldLocked>,
    mut minos: Query<HoldLook>,
    mut blocks: Blocks,
) {
    let unlocked: Vec<Entity> = unlocked.read().collect();
    for (entity, kind, stored, display, hold_locked, mut transform, mut visibility, children) in
        &mut minos
    {
        let lock_added = hold_locked.as_ref().is_some_and(DetectChanges::is_added);
        if !stored.is_added()
            && !kind.is_changed()
            && !display.is_added()
            && !lock_added
            && !unlocked.contains(&entity)
        {
            continue;
        }
        let locked = hold_locked.is_some();
        let scale = MINI_CELL / CELL;
        let offsets = offsets(*kind, Direction::North);
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;
        transform.translation = (slot(&board) - center * scale).extend(Z_BLOCK);
        transform.scale = Vec3::new(scale, scale, 1.0);
        visibility.set_if_neq(Visibility::Inherited);
        let color = if locked {
            display.color().with_alpha(LOCKED_ALPHA)
        } else {
            display.color()
        };
        for (child, offset) in children.iter().zip(offsets) {
            if let Ok((mut block_transform, mut block_visibility, mut sprite)) =
                blocks.get_mut(child)
            {
                block_transform.translation = offset.extend(0.0);
                block_visibility.set_if_neq(Visibility::Inherited);
                sprite.color = color;
            }
        }
    }
}
