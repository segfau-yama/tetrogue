use super::view::rect;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::models::{GuiScore, GuiStats};
use crate::adapter_bevy::gui::view::{
    HEADER_FONT, HEADER_HEIGHT, HEADER_SPACING, HOLD_HEIGHT, HeaderBand, HeaderLabel, PANEL,
    STAT_LABEL_FONT, STAT_LABEL_SPACING, STAT_SUB_FONT, STAT_SUB_SPACING, STAT_VALUE_FONT,
    STAT_VALUE_SPACING, ScoreLabel, ScoreValue, StatKind, StatLabel, StatSub, StatValue,
    format_score, header_band_color, header_center, header_label_point, header_text_color,
    hold_center, label_color, layer, letter_spacing, line_height, next_panel_center,
    next_panel_height, score_font, score_label_point, score_spacing, score_value_point,
    stat_label_point, stat_main, stat_sub, stat_value_point, text_color, text_font, text_shadow,
    text_transform,
};
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// 起動時に、HOLD / NEXT の見出し(白い帯と黒い文字)と、統計とスコアの文字を作る。
/// 文字は `Text2d` で、盤面と同じワールド座標に置く。統計の中身は `stats_view_system` が書き換える。
pub fn setup_text_view_system(mut commands: Commands, config: Res<BoardConfig>) {
    let panels = [
        ("HOLD", hold_center(&config), HOLD_HEIGHT),
        (
            "NEXT",
            next_panel_center(&config),
            next_panel_height(&config),
        ),
    ];
    for (name, center, height) in panels {
        let header = header_center(center, height);
        commands.spawn((
            HeaderBand,
            rect(
                header_band_color(),
                Vec2::new(PANEL, HEADER_HEIGHT),
                header,
                layer::BAND,
            ),
        ));
        commands.spawn((
            HeaderLabel,
            Text2d::new(name),
            text_font(HEADER_FONT),
            line_height(),
            letter_spacing(HEADER_SPACING),
            TextColor(header_text_color()),
            Anchor::CENTER_LEFT,
            text_transform(header_label_point(header)),
        ));
    }

    // スコア。盤面の右で、NEXT の下の空いたところに、盤面側に左寄せで置く。
    let score = GuiScore::default().0.score;
    let font = score_font(score);
    commands.spawn((
        ScoreLabel,
        Text2d::new("SCORE"),
        text_font(STAT_LABEL_FONT),
        line_height(),
        letter_spacing(STAT_LABEL_SPACING),
        TextColor(label_color()),
        text_shadow(),
        Anchor::BOTTOM_LEFT,
        text_transform(score_label_point(&config)),
    ));
    commands.spawn((
        ScoreValue,
        Text2d::new(format_score(score)),
        text_font(font),
        line_height(),
        letter_spacing(score_spacing(font)),
        TextColor(text_color()),
        text_shadow(),
        Anchor::BOTTOM_LEFT,
        text_transform(score_value_point(&config, font)),
    ));

    let stats = GuiStats::default();
    for kind in [StatKind::Time, StatKind::Lines, StatKind::Pieces] {
        commands.spawn((
            StatLabel,
            Text2d::new(kind.label()),
            text_font(STAT_LABEL_FONT),
            line_height(),
            letter_spacing(STAT_LABEL_SPACING),
            TextColor(label_color()),
            text_shadow(),
            Anchor::BOTTOM_RIGHT,
            text_transform(stat_label_point(&config, kind.row())),
        ));
        let value = commands
            .spawn((
                StatValue(kind),
                Text2d::new(stat_main(kind, &stats)),
                text_font(STAT_VALUE_FONT),
                line_height(),
                letter_spacing(STAT_VALUE_SPACING),
                TextColor(text_color()),
                text_shadow(),
                Anchor::BOTTOM_RIGHT,
                text_transform(stat_value_point(&config, kind.row())),
            ))
            .id();
        if let Some(sub) = stat_sub(kind, &stats) {
            commands.spawn((
                StatSub(kind),
                TextSpan::new(sub),
                text_font(STAT_SUB_FONT),
                line_height(),
                letter_spacing(STAT_SUB_SPACING),
                TextColor(text_color()),
                ChildOf(value),
            ));
        }
    }
}

/// 統計が変わったときだけ、文字を書き換える。文字が同じなら触らない。
/// ミノの Sprite など、ほかの描画には関わらない。
pub fn stats_view_system(
    stats: Single<&GuiStats, Changed<GuiStats>>,
    mut values: Query<(&StatValue, &mut Text2d)>,
    mut subs: Query<(&StatSub, &mut TextSpan)>,
) {
    for (value, mut text) in &mut values {
        let new = stat_main(value.0, &stats);
        if text.as_str() != new {
            text.0 = new;
        }
    }
    for (sub, mut span) in &mut subs {
        if let Some(new) = stat_sub(sub.0, &stats)
            && span.as_str() != new
        {
            span.0 = new;
        }
    }
}

/// スコアが変わったときだけ、数字を書き換える。3 桁区切りで、桁数に応じて大きさ・字間・位置を決める。
/// 文字が同じなら触らない。
pub fn score_view_system(
    config: Res<BoardConfig>,
    score: Single<&GuiScore, Changed<GuiScore>>,
    mut value: Single<
        (
            &mut Text2d,
            &mut TextFont,
            &mut bevy::text::LetterSpacing,
            &mut Transform,
        ),
        With<ScoreValue>,
    >,
) {
    let (text, font, spacing, transform) = &mut *value;
    let new = format_score(score.0.score);
    if text.as_str() != new {
        let size = score_font(score.0.score);
        text.0 = new;
        **font = text_font(size);
        **spacing = letter_spacing(score_spacing(size));
        transform.translation = score_value_point(&config, size).extend(layer::TEXT);
    }
}
