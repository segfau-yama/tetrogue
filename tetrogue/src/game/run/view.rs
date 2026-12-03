//! 戦闘の上部の帯(FLOOR と、ボスまでの階数)と、ラン終了画面。どちらも、作ったあとは書き換えない(ランが進むときは作り直す)。
//! 文字は英語にする(標準のフォントに日本語の字がないため)。
use crate::game::board::component::DefeatCause;
use crate::game::run::component::Run;
use crate::game::shared::layout::{DESIGN, ui_node};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use bevy::text::FontSize;

/// 帯の高さ、色、文字の大きさ、左右の余白。画面の上端にそろえる。
pub const BANNER_HEIGHT: f32 = 60.0;
pub const BANNER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
pub const BANNER_FONT: f32 = 34.0;
pub const BANNER_PADDING: f32 = 40.0;
/// ボスの階の帯の文字の色。
pub const BOSS_COLOR: Color = Color::srgb(1.0, 0.45, 0.4);
/// ラン終了画面の文字の大きさ、行の間隔。
pub const TITLE_FONT: f32 = 72.0;
pub const LINE_FONT: f32 = 40.0;
pub const LINE_GAP: f32 = 18.0;

/// 敗因の表示名。
pub fn cause_label(cause: DefeatCause) -> &'static str {
    match cause {
        DefeatCause::BlockOut => "BLOCK OUT",
        DefeatCause::LockOut => "LOCK OUT",
        DefeatCause::TopOut => "TOP OUT",
    }
}

/// 画面上部の帯(UI)。左に FLOOR、右に「ボスまで n 階」(ボスの階は BOSS FLOOR)。
pub fn banner_setup_system(mut commands: Commands, run: Res<Run>) {
    let font = TextFont::from_font_size(FontSize::Px(BANNER_FONT));
    let center = Vec2::new(0.0, (DESIGN.y - BANNER_HEIGHT) / 2.0);
    let (boss_text, boss_color) = if run.is_boss() {
        ("BOSS FLOOR".to_string(), BOSS_COLOR)
    } else {
        (format!("BOSS IN {}", run.floors_to_boss()), Color::WHITE)
    };
    commands
        .spawn((
            Node {
                padding: UiRect::horizontal(Val::Px(BANNER_PADDING)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..ui_node(center, Vec2::new(DESIGN.x, BANNER_HEIGHT))
            },
            BackgroundColor(BANNER_COLOR),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|banner| {
            banner.spawn((
                Text::new(format!("FLOOR {}", run.floor())),
                font.clone(),
                TextShadow::default(),
            ));
            banner.spawn((
                Text::new(boss_text),
                font,
                TextColor(boss_color),
                TextShadow::default(),
            ));
        });
}

/// ラン終了画面(UI)。敗因、到達した階、倒した敵の数、合計スコア、タイトルへ戻る案内。
pub fn run_end_setup_system(mut commands: Commands, run: Res<Run>) {
    let cause = run.cause().map_or("-", cause_label);
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(LINE_GAP),
                ..default()
            },
            DespawnOnExit(AppState::RunEnd),
        ))
        .with_children(|screen| {
            screen.spawn((
                Text::new("RUN OVER"),
                TextFont::from_font_size(FontSize::Px(TITLE_FONT)),
                TextShadow::default(),
            ));
            for line in [
                format!("CAUSE  {cause}"),
                format!("FLOOR REACHED  {}", run.floor()),
                format!("ENEMIES DEFEATED  {}", run.defeated_enemies()),
                format!("TOTAL SCORE  {}", run.total_score()),
                "PRESS ENTER".to_string(),
            ] {
                screen.spawn((
                    Text::new(line),
                    TextFont::from_font_size(FontSize::Px(LINE_FONT)),
                    TextShadow::default(),
                ));
            }
        });
}
