//! NEXT の枠と、Next のミノの描画。表示数(`NextVisible`)が 0(古典ルール)なら、枠もミノも表示しない。
//! 枠は、内部の待ち行列の長さ(`NEXT_LEN`)ぶんの高さで、起動時に作る。
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::services::spawn::random::NEXT_LEN;
use crate::game::mino::component::Look;
use crate::game::mino::view::{Blocks, offsets};
use crate::game::next::component::{NextPanel, NextVisible};
use crate::game::shared::layout::{
    CELL, FRAME_COLOR, PANEL_COLOR, SIDE_PANEL, Z_BLOCK, Z_GRID, Z_PANEL, frame_bars, right_panel,
    text_font, ui_node,
};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// NEXT の小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 22.0;
/// 枠の見出しの帯の高さ(UI)、色、文字の大きさ、左の余白。
pub const HEADER: f32 = 44.0;
pub const HEADER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
pub const FONT: f32 = 30.0;
pub const HEADER_PADDING: f32 = 14.0;
/// NEXT の1つ分の高さ。
pub const SLOT: f32 = 88.0;

/// NEXT 枠の(中心、大きさ)。
fn panel(board: &Board) -> (Vec2, Vec2) {
    right_panel(board, HEADER + NEXT_LEN as f32 * SLOT)
}

/// NEXT の、順番 `count`(0 が次)のミノの中心。
fn slot(board: &Board, count: u32) -> Vec2 {
    let (center, size) = panel(board);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - (count as f32 + 0.5) * SLOT)
}

/// NEXT の枠の地と外枠(world)、見出しの帯(UI)。戦闘の開始時に作り、戦闘が終わると消える。作った直後は非表示で、`panel_system` が表示数に合わせる。
pub fn next_setup_system(mut commands: Commands, player: Single<(&Board, &NextVisible)>) {
    let (board, next_visible) = *player;
    let (center, size) = panel(board);
    // 戦闘ごとに作り直すので、作るときに表示数を読んで、枠を出すかを決める(`panel_system` は、表示数が変わったときだけ動く)。
    let shown = shown(next_visible);
    commands
        .spawn((
            NextPanel,
            DespawnOnExit(AppState::Battle),
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(center.extend(Z_PANEL)),
            shown,
        ))
        .with_children(|panel| {
            for (offset, bar) in frame_bars(size) {
                panel.spawn((
                    Sprite::from_color(FRAME_COLOR, bar),
                    Transform::from_translation(offset.extend(Z_GRID - Z_PANEL)),
                ));
            }
        });
    let header = Vec2::new(SIDE_PANEL, HEADER);
    commands
        .spawn((
            NextPanel,
            Node {
                padding: UiRect::left(Val::Px(HEADER_PADDING)),
                align_items: AlignItems::Center,
                ..ui_node(center + Vec2::new(0.0, size.y / 2.0 - HEADER / 2.0), header)
            },
            BackgroundColor(HEADER_COLOR),
            shown,
            DespawnOnExit(AppState::Battle),
        ))
        .with_child((Text::new("NEXT"), text_font(FONT), TextShadow::default()));
}

/// 表示数が 0 より大きいときだけ、枠を表示する。
fn shown(next_visible: &NextVisible) -> Visibility {
    if next_visible.count() > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// NEXT の枠は、表示する Next があるときだけ表示する。
pub fn panel_system(
    next_visible: Single<&NextVisible, Changed<NextVisible>>,
    mut panels: Query<&mut Visibility, With<NextPanel>>,
) {
    let shown = shown(&next_visible);
    for mut visibility in &mut panels {
        visibility.set_if_neq(shown);
    }
}

/// `next_system` が更新する、ミノの Entity の Component。
type NextLook = (
    &'static Mino,
    &'static mut Look,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// next 状態のミノの位置と大きさ、子のスプライトの位置を更新する。順番の位置に、小さく置く。
/// 表示数(`NextVisible`)以降の Next は、表示しない。古典ルールの表示数は 0 なので、1つも見えない。
pub fn next_system(
    player: Single<(&Board, &NextVisible)>,
    mut minos: Query<NextLook>,
    mut blocks: Blocks,
) {
    let (board, next_visible) = *player;
    for (mino, mut look, mut transform, mut visibility, children) in &mut minos {
        let MinoState::Next { count } = mino.state() else {
            continue;
        };
        if !look.update(*mino, next_visible.count()) {
            continue;
        }
        let scale = MINI_CELL / CELL;
        let offsets = offsets(mino);
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;
        transform.translation = (slot(board, count) - center * scale).extend(Z_BLOCK);
        transform.scale = Vec3::new(scale, scale, 1.0);
        visibility.set_if_neq(if (count as usize) < next_visible.count() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        for (child, offset) in children.iter().zip(offsets) {
            if let Ok((mut block_transform, mut block_visibility)) = blocks.get_mut(child) {
                block_transform.translation = offset.extend(0.0);
                block_visibility.set_if_neq(Visibility::Inherited);
            }
        }
    }
}
