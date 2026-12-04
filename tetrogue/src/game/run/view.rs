//! 戦闘の上部の帯(FLOOR・LIFE・GOLD と、ボスまでの階数)と、ラン終了画面。帯の LIFE の文字だけ、ライフが変わるたびに書き換える。ほかは、作ったあとは書き換えない(ランが進むときは作り直す)。
use crate::game::board::component::DefeatCause;
use crate::game::run::component::{Banner, Life, LifeText, Run, ToShop, ToTitle};
use crate::game::save::component::Profile;
use crate::game::shared::component::Player;
use crate::game::shared::layout::{
    BANNER_HEIGHT, DESIGN, FRAME_COLOR, FRAME_THICKNESS, HEADER_COLOR, REWARD_HEADER, Z_PANEL,
    Z_TEXT, text_font, ui_node,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// 帯の色、文字の大きさ、左右の余白。画面の上端にそろえる。
pub const BANNER_COLOR: Color = HEADER_COLOR;
pub const BANNER_FONT: f32 = 34.0;
pub const BANNER_PADDING: f32 = 40.0;
/// ボスの階の帯の文字の色。
pub const BOSS_COLOR: Color = Color::srgb(1.0, 0.45, 0.4);
/// ラン終了画面の文字の大きさ。
pub const TITLE_FONT: f32 = 72.0;
pub const LINE_FONT: f32 = 40.0;
/// 獲得画面の見出しの文字の大きさ。
pub const HEADER_FONT: f32 = 30.0;

/// 帯の LIFE の文字。
pub fn life_label(life: Life) -> String {
    format!("LIFE {}", life.get())
}

/// ライフが変わったとき、帯の LIFE の文字を書き換える。
pub fn life_view_system(
    life: Single<&Life, (With<Player>, Changed<Life>)>,
    mut text: Single<&mut Text2d, With<LifeText>>,
) {
    let label = life_label(**life);
    if text.0 != label {
        text.0 = label;
    }
}

/// 敗因の表示名。
pub fn cause_label(cause: DefeatCause) -> &'static str {
    match cause {
        DefeatCause::BlockOut => "ブロックアウト",
        DefeatCause::LockOut => "ロックアウト",
        DefeatCause::TopOut => "トップアウト",
    }
}

/// 画面上部の帯の Entity(`Banner`。`Text2d` の子を持つ)。左に FLOOR、その右に LIFE(残りのライフ)、中央に GOLD(累計)、右に「ボスまで n 階」(ボスの階は BOSS FLOOR)。
/// 戦闘の開始時(`EnterSet::Spawn`)に作り、戦闘が終わると消える。
pub fn banner_setup_system(
    mut commands: Commands,
    player: Single<(&Run, &Life), With<Player>>,
    profile: Res<Profile>,
) {
    let (run, life) = *player;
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
                LifeText,
                Text2d::new(life_label(*life)),
                font.clone(),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-DESIGN.x / 4.0, 0.0, Z_TEXT),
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
}

/// ラン終了画面(UI)。敗因、到達した階、倒した敵の数、合計スコア、このランで得たゴールドと、「ショップへ」「タイトルへ」のメニュー。
pub fn run_end_setup_system(mut commands: Commands, run: Single<&Run, With<Player>>) {
    let cause = run.cause().map_or("-", cause_label);
    commands
        .spawn((Screen, DespawnOnExit(AppState::RunEnd)))
        .with_children(|screen| {
            screen.spawn((Text::new("ラン終了"), text_font(TITLE_FONT)));
            for line in [
                format!("敗因  {cause}"),
                format!("到達した階  {}", run.floor()),
                format!("倒した敵  {}", run.defeated_enemies()),
                format!("合計スコア  {}", run.total_score()),
                format!("残るもの  +{} GOLD", run.gold_earned()),
            ] {
                screen.spawn((Text::new(line), text_font(LINE_FONT)));
            }
            let menu = Menu::default();
            screen.spawn((menu, menu.node())).with_children(|menu| {
                menu.spawn((MenuItem::label("ショップへ"), ToShop));
                menu.spawn((MenuItem::label("タイトルへ"), ToTitle));
            });
        });
}

/// 獲得画面の見出し(UI)。`OnEnter(Reward)` で作る。左に「FLOOR n クリア」(`Run` の階は、もう次の階なので 1 引く)、右に「+n GOLD (計 G)」(今回得たゴールドと、`Profile` の累計)。
pub fn reward_header_setup_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    profile: Res<Profile>,
) {
    let (center, size) = REWARD_HEADER;
    commands.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(Val::Px(24.0)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..ui_node(center, size)
        },
        BorderColor::all(FRAME_COLOR),
        DespawnOnExit(AppState::Reward),
        children![
            (
                Text::new(format!("FLOOR {} クリア", run.floor().saturating_sub(1))),
                text_font(HEADER_FONT),
            ),
            (
                Text::new(format!("+{} GOLD (計 {})", run.last_gold(), profile.gold())),
                text_font(HEADER_FONT),
            ),
        ],
    ));
}
