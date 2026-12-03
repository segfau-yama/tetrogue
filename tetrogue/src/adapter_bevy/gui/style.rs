//! 見た目の定数と、`Index` から world 座標を求める式。world は、盤面の中心が原点、x は右が正、y は上が正。
//! 画面全体(設計解像度)は `design_size`。カメラはこの大きさが収まるように拡縮し、UI も同じ倍率にそろえる。
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::mino::Index;
use bevy::prelude::*;

/// 盤面の1マスの大きさ。
pub const CELL: f32 = 80.0;
/// HOLD / NEXT の小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 40.0;
/// HOLD / NEXT の枠の幅。
pub const PANEL: f32 = 400.0;
/// 盤面と枠の間、画面の端との間の余白。
pub const GAP: f32 = 40.0;
/// 枠の見出しの帯の高さ(UI)。
pub const HEADER: f32 = 56.0;
/// HOLD の枠のミノを置く部分の高さ。
const HOLD_BODY: f32 = 200.0;
/// NEXT の1つ分の高さ。
const SLOT: f32 = 120.0;
/// 見出しと得点の文字の大きさ。
pub const FONT: f32 = 40.0;
/// ゲームオーバーの文字の大きさ。
pub const GAME_OVER_FONT: f32 = 80.0;

/// 重なりの順番(`Transform` の z)。大きいほど手前。
pub const Z_PANEL: f32 = 1.0;
pub const Z_BLOCK: f32 = 3.0;
pub const Z_ACTIVE: f32 = 5.0;

pub const BACKGROUND: Color = Color::BLACK;
/// 盤面と枠の地の色。
pub const PANEL_COLOR: Color = Color::srgb(0.02, 0.02, 0.03);
/// 見出しの帯の色。
pub const HEADER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
/// ゲームオーバーの覆いの色。
pub const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// 使用済みのホールドに掛ける明るさの倍率。
pub const DIM: f32 = 0.35;

/// 盤面(見える行だけ)の大きさ。
pub fn board_size(config: &BoardConfig) -> Vec2 {
    Vec2::new(config.width as f32, config.visible_rows as f32) * CELL
}

/// 設計解像度。盤面、左右の枠、余白を含む全体の大きさ。
pub fn design_size(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(size.x + 2.0 * (PANEL + 2.0 * GAP), size.y + 2.0 * GAP)
}

/// 盤面のマス `index`(隠し行を含む行番号)の中心。隠し行のマスは、盤面の上にはみ出した位置になる。
pub fn cell_center(config: &BoardConfig, index: Index) -> Vec2 {
    let size = board_size(config);
    let row = index.i - config.hidden_rows as i32;
    Vec2::new(
        (index.j as f32 + 0.5) * CELL - size.x / 2.0,
        size.y / 2.0 - (row as f32 + 0.5) * CELL,
    )
}

/// HOLD 枠の(中心、大きさ)。盤面の左で、上端をそろえる。
pub fn hold_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + HOLD_BODY);
    (
        Vec2::new(
            -(size.x / 2.0 + GAP + PANEL / 2.0),
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// NEXT 枠の(中心、大きさ)。盤面の右で、上端をそろえる。
pub fn next_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + config.next_visible_count as f32 * SLOT);
    (
        Vec2::new(
            size.x / 2.0 + GAP + PANEL / 2.0,
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// HOLD のミノの中心。
pub fn hold_slot(config: &BoardConfig) -> Vec2 {
    let (center, _) = hold_panel(config);
    center - Vec2::new(0.0, HEADER / 2.0)
}

/// NEXT の、順番 `count`(0 が次)のミノの中心。
pub fn next_slot(config: &BoardConfig, count: u32) -> Vec2 {
    let (center, size) = next_panel(config);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - (count as f32 + 0.5) * SLOT)
}
