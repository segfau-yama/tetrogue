//! NEXT の枠の Entity(`NextPanel`)の作成と、Next のミノの描画。表示数(`NextCount`)が 0(古典ルール)か、`HideNext` が発動しているときは、枠もミノも表示しない。
//! 枠は、内部の待ち行列の長さ(`NEXT_LEN`)ぶんの高さで、戦闘の開始時に作る。
use crate::game::board::component::Display;
use crate::game::core::models::mino::{Direction, MinoKind};
use crate::game::mino::view::{Blocks, offsets};
use crate::game::next::component::{HideNext, NEXT_LEN, NextCount, NextPanel, Queued};
use crate::game::shared::component::{ActiveDebuff, BoardSize, Player};
use crate::game::shared::layout::{
    CELL, FONT, HEADER, HEADER_COLOR, HEADER_PADDING, MINI_CELL, SIDE_PANEL, Z_BLOCK, Z_GRID,
    Z_PANEL, Z_TEXT, right_panel, text_font,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Frame;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// NEXT の1つ分の高さ。
pub const SLOT: f32 = 88.0;

/// NEXT 枠の(中心、大きさ)。
fn panel(board: &BoardSize) -> (Vec2, Vec2) {
    right_panel(board, HEADER + NEXT_LEN as f32 * SLOT)
}

/// NEXT の、順番 `count`(0 が次)のミノの中心。
fn slot(board: &BoardSize, count: u32) -> Vec2 {
    let (center, size) = panel(board);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - (count as f32 + 0.5) * SLOT)
}

/// NEXT の枠の Entity(`NextPanel`)。地と外枠、見出しの帯と文字(`Text2d`)を持つ。戦闘の開始時に作り、戦闘が終わると消える。
/// 作った直後に、表示数と `HideNext` を読んで枠を出すかを決める。
pub fn next_setup_system(
    mut commands: Commands,
    player: Single<(&BoardSize, &NextCount), With<Player>>,
    hide_next: Query<(), (With<HideNext>, With<ActiveDebuff>)>,
) {
    let (board, next_count) = *player;
    let count = if hide_next.is_empty() {
        next_count.count()
    } else {
        0
    };
    let (center, size) = panel(board);
    commands
        .spawn((
            NextPanel,
            DespawnOnExit(AppState::Battle),
            Frame::new(size),
            Transform::from_translation(center.extend(Z_PANEL)),
            shown(count),
        ))
        .with_children(|panel| {
            let header = Vec2::new(0.0, size.y / 2.0 - HEADER / 2.0);
            panel.spawn((
                Sprite::from_color(HEADER_COLOR, Vec2::new(SIDE_PANEL, HEADER)),
                Transform::from_translation(header.extend(Z_GRID - Z_PANEL)),
                children![(
                    Text2d::new("NEXT"),
                    text_font(FONT),
                    Anchor::CENTER_LEFT,
                    Transform::from_xyz(HEADER_PADDING - SIDE_PANEL / 2.0, 0.0, Z_TEXT),
                )],
            ));
        });
}

/// 実効の表示数が 0 より大きいときだけ、枠を表示する。
fn shown(count: usize) -> Visibility {
    if count > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// NEXT の枠は、表示する Next があり、`HideNext` が発動していないときだけ表示する。
pub fn panel_system(
    next_count: Single<&NextCount, With<Player>>,
    hide_next: Query<(), (With<HideNext>, With<ActiveDebuff>)>,
    mut panel: Single<&mut Visibility, With<NextPanel>>,
) {
    let count = if hide_next.is_empty() {
        next_count.count()
    } else {
        0
    };
    panel.set_if_neq(shown(count));
}

/// `next_system` が更新する、待ち行列のミノの Entity の Component。
type NextLook = (
    Ref<'static, MinoKind>,
    Ref<'static, Queued>,
    Ref<'static, Display>,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// 待ち行列(`Queued`)のミノの位置と大きさ、子のスプライトの位置を更新する。順番の位置に、小さく置く。
/// 実効の表示数(`HideNext` が発動していれば 0、そうでなければ `NextCount`)以降の Next は、表示しない。
pub fn next_system(
    player: Single<(&BoardSize, Ref<NextCount>), With<Player>>,
    hide_next: Query<(), (With<HideNext>, With<ActiveDebuff>)>,
    mut last_hidden: Local<Option<bool>>,
    mut minos: Query<NextLook>,
    mut blocks: Blocks,
) {
    let (board, next_count) = player.into_inner();
    let hidden = !hide_next.is_empty();
    let hidden_changed = *last_hidden != Some(hidden);
    *last_hidden = Some(hidden);
    let visible_count = if hidden { 0 } else { next_count.count() };
    let count_changed = next_count.is_changed() || hidden_changed;
    for (kind, queued, display, mut transform, mut visibility, children) in &mut minos {
        if !count_changed && !queued.is_changed() && !kind.is_changed() && !display.is_added() {
            continue;
        }
        let count = queued.count();
        let scale = MINI_CELL / CELL;
        let offsets = offsets(*kind, Direction::North);
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;
        transform.translation = (slot(board, count) - center * scale).extend(Z_BLOCK);
        transform.scale = Vec3::new(scale, scale, 1.0);
        visibility.set_if_neq(if (count as usize) < visible_count {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        for (child, offset) in children.iter().zip(offsets) {
            if let Ok((mut block_transform, mut block_visibility, _)) = blocks.get_mut(child) {
                block_transform.translation = offset.extend(0.0);
                block_visibility.set_if_neq(Visibility::Inherited);
            }
        }
    }
}
