//! HUD の描画。左の領域の左下に、LEVEL と LINES、SCORE を置く。
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::score::component::{Stat, StatText};
use crate::game::shared::layout::{DESIGN, ui_node};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use bevy::text::FontSize;

/// 文字の大きさ。得点の数字、見出し、統計。
pub const SCORE_FONT: f32 = 56.0;
pub const FONT: f32 = 30.0;
pub const STAT_FONT: f32 = 30.0;
/// 統計の行の中の、見出しと値の間隔。
pub const STAT_GAP: f32 = 14.0;
pub const STAT_LABEL_COLOR: Color = Color::srgb(0.7, 0.75, 0.9);
/// HUD の領域の大きさと、画面の左端・下端からの余白。
pub const HUD_SIZE: Vec2 = Vec2::new(230.0, 230.0);
pub const HUD_MARGIN: Vec2 = Vec2::new(20.0, 40.0);

/// HUD(UI)。戦闘の開始時に作り、戦闘が終わると消える。LEVEL と LINES の行、SCORE の見出しと数字。
pub fn score_setup_system(mut commands: Commands) {
    let font = |size: f32| TextFont::from_font_size(FontSize::Px(size));
    let center = Vec2::new(
        -DESIGN.x / 2.0 + HUD_MARGIN.x + HUD_SIZE.x / 2.0,
        -DESIGN.y / 2.0 + HUD_MARGIN.y + HUD_SIZE.y / 2.0,
    );
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::End,
                ..ui_node(center, HUD_SIZE)
            },
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|column| {
            for (label, stat, initial) in [("LEVEL", Stat::Level, "1"), ("LINES", Stat::Lines, "0")]
            {
                column
                    .spawn(Node {
                        column_gap: Val::Px(STAT_GAP),
                        align_items: AlignItems::Baseline,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(label),
                            font(STAT_FONT),
                            TextColor(STAT_LABEL_COLOR),
                            TextShadow::default(),
                        ));
                        row.spawn((
                            StatText(stat),
                            Text::new(initial),
                            font(STAT_FONT),
                            TextShadow::default(),
                        ));
                    });
            }
            column.spawn((Text::new("SCORE"), font(FONT), TextShadow::default()));
            column.spawn((
                StatText(Stat::Score),
                Text::new("0"),
                font(SCORE_FONT),
                TextShadow::default(),
            ));
        });
}

/// 得点板が変わったとき、得点・レベル・消去ライン数の文字を更新する。文字が変わるときだけ書き込む。
pub fn score_system(
    score_board: Query<&ScoreBoard, Changed<ScoreBoard>>,
    mut texts: Query<(&StatText, &mut Text)>,
) {
    let Ok(score_board) = score_board.single() else {
        return;
    };
    for (stat, mut text) in &mut texts {
        let value = match stat.0 {
            Stat::Score => score_board.score().to_string(),
            Stat::Level => score_board.level().to_string(),
            Stat::Lines => score_board.lines().to_string(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
