//! 描画のための、Bevy の World を使わない定義。座標変換、色、描画した Entity の印、動きの計算。
mod color;
mod effect;
mod layout;
mod marker;
mod motion;
pub mod text;

pub use color::{
    back_to_back_color, base_color, clear_bar_color, clear_text_color, dimmed, frame_color,
    header_band_color, header_text_color, label_color, lock_flash_color, mino_color, panel_color,
    particle_color, perfect_clear_color, ren_color, spin_color, streak_color, text_color,
};
pub use effect::*;
pub use layout::{
    CELL, HEADER_HEIGHT, HOLD_HEIGHT, MINI_CELL, PANEL, ResultRow, cell_center, clear_label_point,
    header_center, header_label_point, hold_center, hold_mino_center, mini_offsets, next_center,
    next_panel_center, next_panel_height, perfect_clear_point, result_point, row_bar,
    score_label_point, score_value_point, slide_delta, spin_center, stat_label_point,
    stat_value_point, streak_rects, view_size,
};
pub use marker::{
    ActiveBlock, ActiveRoot, ActiveSlide, BackToBackText, BlockImages, BoardRoot, BoardShake,
    ClearText, Effect, GhostBlock, HeaderBand, HeaderLabel, HoldBlock, LockedBlock, NextBlock,
    PerfectClearText, RenText, ResultText, ScoreLabel, ScoreValue, ShadeCover, SpinText, StatKind,
    StatLabel, StatSub, StatValue,
};
pub use motion::{
    BACK_TO_BACK_LABEL, EffectKind, clear_label, clear_label_font, clear_text_style, effect_look,
    effect_seconds, is_slide, lock_flash_cells, particle_launch, particles_per_row,
    perfect_clear_particle_launch, perfect_clear_style, ren_fade_alpha, ren_font, ren_label,
    ren_pulse_scale, retarget_slide, shake_offset, slide_offset, spin_frame_bars, spin_label,
    spin_particle_count, spin_particle_launch, spin_strength,
};
pub use text::{
    format_score, letter_spacing, line_height, score_font, score_spacing, stat_main, stat_sub,
    text_font, text_shadow, text_transform,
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
    /// T-Spin の光(枠と中心の光)。固定済みのブロックの上、操作中のミノの下。
    pub const SPIN_LIGHT: f32 = 4.55;
    pub const ACTIVE: f32 = 5.0;
    pub const SHADE: f32 = 6.0;
    /// 見出しの白い帯。枠の上、文字の下。
    pub const BAND: f32 = 1.5;
    /// すべての文字。
    pub const TEXT: f32 = 7.0;
}
