//! 戦闘の上部の帯(FLOOR と、ボスまでの階数)と、ラン終了画面。どちらも、作ったあとは書き換えない(ランが進むときは作り直す)。
use crate::game::board::component::DefeatCause;
use crate::game::run::component::{Banner, Relics, Run};
use crate::game::save::component::Profile;
use crate::game::shared::component::Player;
use crate::game::shared::config::RelicKind;
use crate::game::shared::layout::{DESIGN, Z_PANEL, Z_TEXT, text_font, ui_node};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// 帯の高さ、色、文字の大きさ、左右の余白。画面の上端にそろえる。
pub const BANNER_HEIGHT: f32 = 60.0;
pub const BANNER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
pub const BANNER_FONT: f32 = 34.0;
pub const BANNER_PADDING: f32 = 40.0;
/// 帯の下の、持っているレリックの行の高さ、文字の大きさ、色。盤面の上端(帯の下端から 40)の手前に収まる。
pub const RELICS_HEIGHT: f32 = 36.0;
pub const RELICS_FONT: f32 = 26.0;
pub const RELICS_COLOR: Color = Color::srgb(0.75, 0.82, 1.0);
/// ボスの階の帯の文字の色。
pub const BOSS_COLOR: Color = Color::srgb(1.0, 0.45, 0.4);
/// ラン終了画面の文字の大きさ、行の間隔。
pub const TITLE_FONT: f32 = 72.0;
pub const LINE_FONT: f32 = 40.0;
pub const LINE_GAP: f32 = 18.0;

/// 敗因の表示名。
pub fn cause_label(cause: DefeatCause) -> &'static str {
    match cause {
        DefeatCause::BlockOut => "ブロックアウト",
        DefeatCause::LockOut => "ロックアウト",
        DefeatCause::TopOut => "トップアウト",
    }
}

/// レリックの略号。`count` は持っている数で、重ねられるもの(ロックダウン、Next)だけ `×n` を付ける。
pub fn relic_label(kind: RelicKind, count: u32) -> String {
    match kind {
        RelicKind::Srs => "SRS".to_string(),
        RelicKind::LockDown => format!("LD×{count}"),
        RelicKind::Hold => "HOLD".to_string(),
        RelicKind::Next => format!("NEXT×{count}"),
        RelicKind::SevenBag => "7BAG".to_string(),
        RelicKind::Ghost => "GHOST".to_string(),
        RelicKind::Color => "COLOR".to_string(),
    }
}

/// 持っているレリックの略号を、`RelicKind::ALL` の順に空白でつないだ文字。持っていなければ空。
fn relics_text(relics: &Relics) -> String {
    RelicKind::ALL
        .into_iter()
        .filter(|&kind| relics.count(kind) > 0)
        .map(|kind| relic_label(kind, relics.count(kind)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 画面上部の帯の Entity(`Banner`。`Text2d` の子を持つ)。左に FLOOR、中央に GOLD(累計)、右に「ボスまで n 階」(ボスの階は BOSS FLOOR)。
/// 戦闘の開始時(`EnterSet::Spawn`)に作り、戦闘が終わると消える。
/// 帯の下に、持っているレリックの略号の行(`relic_label`)を出す(持っていなければ作らない)。
pub fn banner_setup_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    profile: Res<Profile>,
    relics: Res<Relics>,
) {
    let font = text_font(BANNER_FONT);
    let center = Vec2::new(0.0, (DESIGN.y - BANNER_HEIGHT) / 2.0);
    let (boss_text, boss_color) = if run.is_boss() {
        ("ボス戦".to_string(), BOSS_COLOR)
    } else {
        (format!("ボスまで{}階", run.floors_to_boss()), Color::WHITE)
    };
    let edge = DESIGN.x / 2.0 - BANNER_PADDING;
    commands
        .spawn((
            Banner,
            Sprite::from_color(BANNER_COLOR, Vec2::new(DESIGN.x, BANNER_HEIGHT)),
            Transform::from_translation(center.extend(Z_PANEL)),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|banner| {
            banner.spawn((
                Text2d::new(format!("FLOOR {}", run.floor())),
                font.clone(),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-edge, 0.0, Z_TEXT),
            ));
            banner.spawn((
                Text2d::new(format!("GOLD {}", profile.gold())),
                font.clone(),
                Transform::from_xyz(0.0, 0.0, Z_TEXT),
            ));
            banner.spawn((
                Text2d::new(boss_text),
                font,
                TextColor(boss_color),
                Anchor::CENTER_RIGHT,
                Transform::from_xyz(edge, 0.0, Z_TEXT),
            ));
        });
    // 持っているレリックの行は、暫定の UI のテキスト。レリックを Entity にする段階で、`RelicBar`(`Text2d`)に置き換える。
    let shown = relics_text(&relics);
    if shown.is_empty() {
        return;
    }
    let row = Vec2::new(0.0, (DESIGN.y - BANNER_HEIGHT - RELICS_HEIGHT) / 2.0);
    commands.spawn((
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..ui_node(row, Vec2::new(DESIGN.x, RELICS_HEIGHT))
        },
        DespawnOnExit(AppState::Battle),
        children![(
            Text::new(shown),
            text_font(RELICS_FONT),
            TextColor(RELICS_COLOR),
            TextShadow::default(),
        )],
    ));
}

/// ラン終了画面(UI)。敗因、到達した階、倒した敵の数、合計スコア、このランで得たゴールド、タイトルへ戻る案内。
pub fn run_end_setup_system(mut commands: Commands, run: Single<&Run, With<Player>>) {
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
                Text::new("ラン終了"),
                text_font(TITLE_FONT),
                TextShadow::default(),
            ));
            for line in [
                format!("敗因  {cause}"),
                format!("到達した階  {}", run.floor()),
                format!("倒した敵  {}", run.defeated_enemies()),
                format!("合計スコア  {}", run.total_score()),
                format!("残るもの  +{} GOLD", run.gold_earned()),
                "Enter でタイトルへ".to_string(),
            ] {
                screen.spawn((Text::new(line), text_font(LINE_FONT), TextShadow::default()));
            }
        });
}
