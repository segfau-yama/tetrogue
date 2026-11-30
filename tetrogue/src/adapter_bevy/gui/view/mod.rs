//! 描画のための、Bevy の World を使わない定義。座標変換、色、描画した Entity の印、動きの計算。
mod color;
mod effect;
mod layout;
mod marker;
mod motion;
pub mod text;

pub use color::{
    base_color, clear_bar_color, clear_text_color, dimmed, frame_color, header_band_color,
    header_text_color, label_color, lock_flash_color, mino_color, panel_color, particle_color,
    streak_color, text_color,
};
pub use effect::*;
pub use layout::{
    CELL, HEADER_HEIGHT, HOLD_HEIGHT, MINI_CELL, PANEL, cell_center, clear_label_extent,
    clear_label_point, header_center, header_label_point, hold_center, hold_mino_center,
    mini_offsets, next_center, next_panel_center, next_panel_height, row_bar, slide_delta,
    stat_label_point, stat_value_point, streak_rects, view_size,
};
pub use marker::{
    ActiveBlock, ActiveRoot, ActiveSlide, BlockImages, BoardRoot, BoardShake, ClearText, Effect,
    GhostBlock, HeaderBand, HeaderLabel, HoldBlock, LockedBlock, NextBlock, ShadeCover, StatKind,
    StatLabel, StatSub, StatValue,
};
pub use motion::{
    EffectKind, EffectLook, clear_label, clear_label_font, clear_text_style, effect_look,
    effect_seconds, ease_out, is_slide, lock_flash_cells, particle_launch, particles_per_row,
    progress, retarget_slide, shake_offset, slide_offset,
};
pub use text::{
    letter_spacing, line_height, stat_main, stat_sub, text_font, text_shadow, text_transform,
};

/// 重なりの順番(Transform の z)。大きいほど手前。
pub mod layer {
    pub const BACKGROUND: f32 = 0.0;
    pub const FRAME: f32 = 1.0;
    pub const GRID: f32 = 2.0;
    /// ハードドロップの光の筋。グリッドの上、ブロックの下。
    pub const STREAK: f32 = 2.5;
    pub const LOCKED: f32 = 3.0;
    /// 固定したマスの光。固定済みのブロックの上、ゴーストの下。
    pub const LOCK_FLASH: f32 = 3.5;
    pub const GHOST: f32 = 4.0;
    /// 消える行の光。操作中のミノの下。
    pub const CLEAR_BAR: f32 = 4.5;
    /// 消えるときの粒。操作中のミノの下。
    pub const PARTICLE: f32 = 4.6;
    pub const ACTIVE: f32 = 5.0;
    pub const SHADE: f32 = 6.0;
    /// 見出しの白い帯。枠の上、文字の下。
    pub const BAND: f32 = 1.5;
    /// すべての文字。
    pub const TEXT: f32 = 7.0;
}
