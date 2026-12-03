//! 被弾予定のゲージの描画。盤面の左横に、盤面と同じ高さの縦のバーを置く。1ラインの高さは、盤面の1マスと同じ。
//! 下から、時間が来たライン(赤)、まだ時間が来ていないライン(橙)の順に積む。盤面より多くても、バーの高さで止める。
use crate::game::battle::component::{AttackQueue, DueFill, PendingFill};
use crate::game::core::models::board::Board;
use crate::game::shared::layout::{
    BOARD_CENTER, CELL, FRAME_THICKNESS, PANEL_COLOR, Z_GRID, Z_PANEL, board_size,
};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// ゲージの幅と、盤面の外枠からの間隔。
pub const GAUGE_WIDTH: f32 = 20.0;
pub const GAUGE_GAP: f32 = 10.0;
/// 時間が来たライン、まだ来ていないラインの色。
pub const DUE_COLOR: Color = Color::srgb(0.9, 0.2, 0.2);
pub const PENDING_COLOR: Color = Color::srgb(0.95, 0.65, 0.2);

/// ゲージのバー(`T`)の、スプライトと位置。もう一方のバー(`U`)とは別の Entity。
type Fill<'w, 's, T, U> =
    Query<'w, 's, (&'static mut Sprite, &'static mut Transform), (With<T>, Without<U>)>;

/// ゲージの(中心、大きさ)。盤面の左に、上端と下端をそろえる。
fn gauge(board: &Board) -> (Vec2, Vec2) {
    let size = board_size(board);
    (
        BOARD_CENTER
            - Vec2::new(
                size.x / 2.0 + FRAME_THICKNESS + GAUGE_GAP + GAUGE_WIDTH / 2.0,
                0.0,
            ),
        Vec2::new(GAUGE_WIDTH, size.y),
    )
}

/// 下端から `lines` ライン分(バーの高さまで)の、(中心の y、大きさ)。`from` は、下端からの高さ。
fn segment(board: &Board, from: f32, lines: u32) -> (f32, Vec2) {
    let (center, size) = gauge(board);
    let bottom = center.y - size.y / 2.0;
    let height = (lines as f32 * CELL).min((size.y - from).max(0.0));
    (bottom + from + height / 2.0, Vec2::new(GAUGE_WIDTH, height))
}

/// ゲージの地と、時間が来たライン・まだ来ていないラインのバー(はじめは高さ 0)。戦闘の開始時に作り、戦闘が終わると消える。
pub fn gauge_setup_system(mut commands: Commands, board: Single<&Board>) {
    let (center, size) = gauge(*board);
    commands
        .spawn((
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(center.extend(Z_PANEL)),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|gauge| {
            gauge.spawn((
                DueFill,
                Sprite::from_color(DUE_COLOR, Vec2::new(GAUGE_WIDTH, 0.0)),
                Transform::from_xyz(0.0, -size.y / 2.0, Z_GRID - Z_PANEL),
            ));
            gauge.spawn((
                PendingFill,
                Sprite::from_color(PENDING_COLOR, Vec2::new(GAUGE_WIDTH, 0.0)),
                Transform::from_xyz(0.0, -size.y / 2.0, Z_GRID - Z_PANEL),
            ));
        });
}

/// キューが変わったとき、ゲージの高さを更新する。位置は、ゲージの地の中心からの相対。
pub fn gauge_system(
    player: Single<(&Board, &AttackQueue), Changed<AttackQueue>>,
    mut due: Fill<DueFill, PendingFill>,
    mut pending: Fill<PendingFill, DueFill>,
) {
    let (board, queue) = *player;
    let (center, _) = gauge(board);
    let due_lines = queue.due_lines();
    let pending_lines = queue.total_lines() - due_lines;
    let due_segment = segment(board, 0.0, due_lines);
    let pending_segment = segment(board, due_segment.1.y, pending_lines);
    for ((mut sprite, mut transform), (y, size)) in due
        .iter_mut()
        .map(|item| (item, due_segment))
        .chain(pending.iter_mut().map(|item| (item, pending_segment)))
    {
        sprite.custom_size = Some(size);
        transform.translation.y = y - center.y;
    }
}
