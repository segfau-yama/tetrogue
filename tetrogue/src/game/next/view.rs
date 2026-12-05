//! NEXT の枠の Entity(`NextPanel`)の作成と、Next のミノの描画。表示数(`NextCount`)が 0(古典ルール)なら、枠もミノも表示しない。
//! 枠は、内部の待ち行列の長さ(`NEXT_LEN`)ぶんの高さで、戦闘の開始時に作る。
use crate::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use crate::game::mino::component::Look;
use crate::game::mino::view::{Blocks, offsets};
use crate::game::next::component::{NEXT_LEN, NextCount, NextPanel, Queued};
use crate::game::shared::component::{BoardSize, Player};
use crate::game::shared::layout::{
    CELL, FONT, HEADER, HEADER_COLOR, HEADER_PADDING, MINI_CELL, SIDE_PANEL, Z_BLOCK, Z_GRID,
    Z_PANEL, Z_TEXT, right_panel, text_font,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Frame;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::time::Duration;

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
/// 作った直後に、表示数を読んで枠を出すかを決める(`panel_system` は、表示数が変わったときだけ動く)。
pub fn next_setup_system(
    mut commands: Commands,
    player: Single<(&BoardSize, &NextCount), With<Player>>,
) {
    let (board, next_count) = *player;
    let (center, size) = panel(board);
    commands
        .spawn((
            NextPanel,
            DespawnOnExit(AppState::Battle),
            Frame::new(size),
            Transform::from_translation(center.extend(Z_PANEL)),
            shown(next_count),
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

/// 表示数が 0 より大きいときだけ、枠を表示する。
fn shown(next_count: &NextCount) -> Visibility {
    if next_count.count() > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// NEXT の枠は、表示する Next があるときだけ表示する。
pub fn panel_system(
    next_count: Single<&NextCount, (With<Player>, Changed<NextCount>)>,
    mut panel: Single<&mut Visibility, With<NextPanel>>,
) {
    panel.set_if_neq(shown(&next_count));
}

/// `next_system` が更新する、待ち行列のミノの Entity の Component。
type NextLook = (
    &'static MinoKind,
    &'static Queued,
    &'static mut Look,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// 待ち行列(`Queued`)のミノの位置と大きさ、子のスプライトの位置を更新する。順番の位置に、小さく置く。
/// 表示数(`NextCount`)以降の Next は、表示しない。古典ルールの表示数は 0 なので、1つも見えない。
pub fn next_system(
    player: Single<(&BoardSize, &NextCount), With<Player>>,
    mut minos: Query<NextLook>,
    mut blocks: Blocks,
) {
    let (board, next_count) = *player;
    for (kind, queued, mut look, mut transform, mut visibility, children) in &mut minos {
        let count = queued.count();
        // `mino_system`(`extra = 0`)・`hold_mino_system` と衝突しない暫定キー。
        let key = Mino::new(
            *kind,
            Index {
                i: count as i32,
                j: 0,
            },
            Direction::North,
            LockDownState::new(0, Duration::ZERO, Duration::ZERO, None, 0, 0),
        );
        if !look.update(key, 1 + next_count.count()) {
            continue;
        }
        let scale = MINI_CELL / CELL;
        let offsets = offsets(*kind, Direction::North);
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;
        transform.translation = (slot(board, count) - center * scale).extend(Z_BLOCK);
        transform.scale = Vec3::new(scale, scale, 1.0);
        visibility.set_if_neq(if (count as usize) < next_count.count() {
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
