use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::gui::view::{
    PANEL_ALPHA, REN_LEVEL_MAX, STAT_LABEL_ALPHA, TEXT_SHADOW_ALPHA,
};
use bevy::prelude::Color;

/// ミノの色。ガイドラインに近い、彩度の高い色。
pub fn mino_color(kind: MinoKind) -> Color {
    match kind {
        MinoKind::I => Color::srgb_u8(0x42, 0xaf, 0xe1),
        MinoKind::O => Color::srgb_u8(0xf7, 0xd3, 0x08),
        MinoKind::T => Color::srgb_u8(0xb9, 0x4b, 0xc6),
        MinoKind::S => Color::srgb_u8(0x66, 0xc6, 0x5c),
        MinoKind::Z => Color::srgb_u8(0xef, 0x62, 0x4d),
        MinoKind::J => Color::srgb_u8(0x11, 0x65, 0xb5),
        MinoKind::L => Color::srgb_u8(0xef, 0x95, 0x35),
    }
}

/// 使用済みのホールドに使う、暗くした色。
pub fn dimmed(color: Color) -> Color {
    let c = color.to_srgba();
    Color::srgba(c.red * 0.35, c.green * 0.35, c.blue * 0.35, c.alpha)
}

/// 画面の塗り。背景の写真の外側に使う。
pub fn base_color() -> Color {
    Color::BLACK
}

/// 盤面と HOLD / NEXT の塗り。ほぼ黒で、ミノを見やすくする。
pub fn panel_color() -> Color {
    Color::srgba(0.02, 0.02, 0.03, PANEL_ALPHA)
}

/// 枠の線の色。
pub fn frame_color() -> Color {
    Color::srgb_u8(0xe6, 0xe6, 0xe6)
}

/// HOLD / NEXT の見出しの帯の色。
pub fn header_band_color() -> Color {
    Color::WHITE
}

/// 見出しの帯の中の文字の色。
pub fn header_text_color() -> Color {
    Color::BLACK
}

/// 統計の数字の色。
pub fn text_color() -> Color {
    Color::WHITE
}

/// 統計の項目名の色。数字より少しだけ控えめにする。
pub fn label_color() -> Color {
    Color::srgba(1.0, 1.0, 1.0, STAT_LABEL_ALPHA)
}

/// 文字の影の色。
pub fn shadow_color() -> Color {
    Color::srgba(0.0, 0.0, 0.0, TEXT_SHADOW_ALPHA)
}

/// 固定したマスの光の色。アルファは動きの計算で掛ける。
pub fn lock_flash_color() -> Color {
    Color::WHITE
}

/// ハードドロップの光の筋の色。
pub fn streak_color() -> Color {
    Color::srgb(0.85, 0.95, 1.0)
}

/// 消える行の光の色。
pub fn clear_bar_color() -> Color {
    Color::WHITE
}

/// 消えるときの粒の色。
pub fn particle_color() -> Color {
    Color::srgb(1.0, 0.97, 0.88)
}

/// 消去の文字の色。QUAD だけ、I ミノの色に寄せた明るい色。
pub fn clear_text_color(lines: usize) -> Color {
    if lines >= 4 {
        Color::srgb(0.75, 0.93, 1.0)
    } else {
        Color::WHITE
    }
}

/// T-SPIN の文字と光の色。T ミノの色。
pub fn spin_color() -> Color {
    mino_color(MinoKind::T)
}

/// BACK-TO-BACK の文字の色。
pub fn back_to_back_color() -> Color {
    Color::srgb(1.0, 0.85, 0.35)
}

/// REN の文字の色。数が増えるほど、白から暖色へ少しずつ強まる。`REN_LEVEL_MAX` で上限。
pub fn ren_color(ren: u32) -> Color {
    let t = ren.min(REN_LEVEL_MAX) as f32 / REN_LEVEL_MAX as f32;
    Color::srgb(1.0, 1.0 - 0.45 * t, 1.0 - 0.8 * t)
}

/// PERFECT CLEAR の文字と粒の色。
pub fn perfect_clear_color() -> Color {
    Color::srgb(1.0, 0.93, 0.6)
}
