//! 得点板の Entity(`Scorer`)の作成と、HUD の描画。左の領域の左下に、LEVEL と LINES、SCORE を置く。
use crate::game::core::models::score_board::{ScoreBoard, ScoreTable};
use crate::game::score::component::{Scorer, Stat, StatText};
use crate::game::shared::component::Player;
use crate::game::shared::layout::{DESIGN, text_font};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// 文字の大きさ。得点の数字、見出し、統計。
pub const SCORE_FONT: f32 = 56.0;
pub const FONT: f32 = 30.0;
pub const STAT_FONT: f32 = 30.0;
/// 統計の行の、見出しの幅と、見出しと値の間隔(値は、見出しの右に置く)。
pub const STAT_LABEL_WIDTH: f32 = 96.0;
pub const STAT_GAP: f32 = 14.0;
pub const STAT_LABEL_COLOR: Color = Color::srgb(0.7, 0.75, 0.9);
/// HUD の左下の角。画面の左端・下端からの余白。
pub const HUD_MARGIN: Vec2 = Vec2::new(20.0, 40.0);
/// 行の高さ。下から、SCORE の数字、SCORE の見出し、LINES、LEVEL の順に積む。
pub const SCORE_HEIGHT: f32 = 68.0;
pub const LABEL_HEIGHT: f32 = 36.0;
/// 文字の、親(`Scorer`)からの高さ(手前に出すため)。
const Z_TEXT: f32 = 1.0;

/// 得点板の Entity(`Scorer`)を作る。`ScoreTable` から作った新しい `ScoreBoard` と、HUD(LEVEL と LINES の行、SCORE の見出しと数字。`Text2d`)を、子に持つ。
/// 戦闘の開始時(`EnterSet::Spawn`)に作り、戦闘が終わると消える。
pub fn scorer_setup_system(mut commands: Commands, table: Single<&ScoreTable, With<Player>>) {
    let left = -DESIGN.x / 2.0 + HUD_MARGIN.x;
    let bottom = -DESIGN.y / 2.0 + HUD_MARGIN.y;
    let text = |text: &str, font: f32, x: f32, y: f32| {
        (
            Text2d::new(text),
            text_font(font),
            Anchor::BOTTOM_LEFT,
            Transform::from_xyz(x, y, Z_TEXT),
        )
    };
    commands
        .spawn((
            Scorer,
            ScoreBoard::default().with_table(**table),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|hud| {
            hud.spawn((StatText(Stat::Score), text("0", SCORE_FONT, left, bottom)));
            hud.spawn(text("SCORE", FONT, left, bottom + SCORE_HEIGHT));
            for (row, (label, stat, initial)) in
                [("LINES", Stat::Lines, "0"), ("LEVEL", Stat::Level, "1")]
                    .into_iter()
                    .enumerate()
            {
                let y = bottom + SCORE_HEIGHT + LABEL_HEIGHT * (row + 1) as f32;
                hud.spawn((text(label, STAT_FONT, left, y), TextColor(STAT_LABEL_COLOR)));
                hud.spawn((
                    StatText(stat),
                    text(initial, STAT_FONT, left + STAT_LABEL_WIDTH + STAT_GAP, y),
                ));
            }
        });
}

/// 得点板が変わったとき、得点・レベル・消去ライン数の文字を更新する。文字が変わるときだけ書き込む。
pub fn score_system(
    score_board: Single<&ScoreBoard, (With<Scorer>, Changed<ScoreBoard>)>,
    mut texts: Query<(&StatText, &mut Text2d)>,
) {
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
