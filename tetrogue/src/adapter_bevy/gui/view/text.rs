use super::color::shadow_color;
use super::effect::{
    SCORE_WIDTH, STAT_VALUE_FONT, STAT_VALUE_SPACING, TEXT_ADVANCE, TEXT_LINE_HEIGHT, TEXT_RASTER,
    TEXT_SHADOW_OFFSET,
};
use super::layer;
use super::marker::StatKind;
use crate::adapter_bevy::gui::models::GuiStats;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use bevy::text::{FontSize, LetterSpacing, LineHeight};
use std::time::Duration;

/// ワールドの大きさ `size` の文字の `TextFont`。実際に作る大きさは `size * TEXT_RASTER`。
/// フォントは Bevy 内蔵の既定のもの(Fira Mono、英数字のみ)。太さは変えられない。
pub fn text_font(size: f32) -> TextFont {
    TextFont::from_font_size(FontSize::Px(size * TEXT_RASTER))
}

/// ワールドの大きさ `spacing` の字間。
pub fn letter_spacing(spacing: f32) -> LetterSpacing {
    LetterSpacing::Px(spacing * TEXT_RASTER)
}

/// 文字の行の高さ。
pub fn line_height() -> LineHeight {
    LineHeight::RelativeToFont(TEXT_LINE_HEIGHT)
}

/// 文字の影。ずれは、作る大きさの単位(`Transform` の scale がかかる前)で指定する。
pub fn text_shadow() -> Text2dShadow {
    Text2dShadow {
        offset: TEXT_SHADOW_OFFSET * TEXT_RASTER,
        color: shadow_color(),
    }
}

/// 文字の位置。`point` に、文字の `Anchor` の点を置く。scale で、作った大きさをワールドの大きさに戻す。
pub fn text_transform(point: Vec2) -> Transform {
    Transform::from_translation(point.extend(layer::TEXT)).with_scale(Vec3::new(
        1.0 / TEXT_RASTER,
        1.0 / TEXT_RASTER,
        1.0,
    ))
}

impl StatKind {
    /// 表示する順(下から)。0 が盤面の下端にそろう。
    pub fn row(self) -> usize {
        match self {
            StatKind::Time => 0,
            StatKind::Lines => 1,
            StatKind::Pieces => 2,
        }
    }

    /// 項目名。
    pub fn label(self) -> &'static str {
        match self {
            StatKind::Pieces => "PIECES",
            StatKind::Lines => "LINES",
            StatKind::Time => "TIME",
        }
    }
}

/// 時間を、大きく書く「分:秒」と、小さく書く「.ミリ秒」に分ける。ミリ秒は切り捨て。
/// 分は 60 以上でもそのまま書く(例: 75 分 3 秒は `75:03`)。
pub fn format_time(elapsed: Duration) -> (String, String) {
    let seconds = elapsed.as_secs();
    (
        format!("{}:{:02}", seconds / 60, seconds % 60),
        format!(".{:03}", elapsed.subsec_millis()),
    )
}

/// 項目の大きい文字。
pub fn stat_main(kind: StatKind, stats: &GuiStats) -> String {
    match kind {
        StatKind::Pieces => stats.pieces.to_string(),
        StatKind::Lines => stats.lines.to_string(),
        StatKind::Time => format_time(stats.elapsed).0,
    }
}

/// 項目の小さい文字。ない項目は `None`。
pub fn stat_sub(kind: StatKind, stats: &GuiStats) -> Option<String> {
    match kind {
        StatKind::Pieces => Some(format!(" {:.2}/S", stats.pieces_per_second())),
        StatKind::Lines => None,
        StatKind::Time => Some(format_time(stats.elapsed).1),
    }
}

/// `chars` 文字を、字間 `spacing` で幅 `width` に収めるときの文字の大きさ。`font` より大きくならない。
pub fn fit_font(chars: usize, font: f32, spacing: f32, width: f32) -> f32 {
    font.min((width - chars as f32 * spacing) / (chars.max(1) as f32 * TEXT_ADVANCE))
}

/// スコアを 3 桁ごとにコンマで区切った文字。
pub fn format_score(score: u64) -> String {
    let digits = score.to_string();
    let first = digits.len() % 3;
    let groups = (0..digits.len() / 3)
        .map(|n| &digits[first + n * 3..first + n * 3 + 3])
        .collect::<Vec<_>>();
    [&digits[..first]]
        .into_iter()
        .filter(|head| !head.is_empty())
        .chain(groups)
        .collect::<Vec<_>>()
        .join(",")
}

/// スコアの数字の大きさ。統計の数字と同じ大きさから、`SCORE_WIDTH` に収まるように桁数に応じて小さくする。
pub fn score_font(score: u64) -> f32 {
    let chars = format_score(score).chars().count();
    // 字間は文字の大きさに比例させる(統計の数字と同じ比)。
    let ratio = STAT_VALUE_SPACING / STAT_VALUE_FONT;
    STAT_VALUE_FONT.min(SCORE_WIDTH / (chars as f32 * (TEXT_ADVANCE + ratio)))
}

/// スコアの数字の字間。文字の大きさに比例する。
pub fn score_spacing(font: f32) -> f32 {
    font * STAT_VALUE_SPACING / STAT_VALUE_FONT
}
