//! 戦闘の上部の帯(FLOOR・LIFE・GOLD と、ボスまでの階数)と、ラン終了画面。帯の LIFE の文字だけ、ライフが変わるたびに書き換える。ほかは、作ったあとは書き換えない(ランが進むときは作り直す)。
use crate::game::board::component::DefeatCause;
use crate::game::run::component::{Banner, Life, LifeText, Run, ToShop, ToTitle};
use crate::game::save::component::Profile;
use crate::game::shared::component::{Caption, Card, Instances, Limit, Player, Relic};
use crate::game::shared::layout::{
    BANNER_HEIGHT, DESIGN, FRAME_COLOR, FRAME_THICKNESS, HEADER_COLOR, REWARD_HEADER, Z_PANEL,
    Z_TEXT, text_font,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{
    BodyText, HeaderBar, HeadingText, Menu, MenuItem, NoteText, Panel, Screen,
};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::time::Duration;

/// 帯の色、文字の大きさ、左右の余白。画面の上端にそろえる。
pub const BANNER_COLOR: Color = HEADER_COLOR;
pub const BANNER_FONT: f32 = 34.0;
pub const BANNER_PADDING: f32 = 40.0;
/// ボスの階の帯の文字の色。
pub const BOSS_COLOR: Color = Color::srgb(1.0, 0.45, 0.4);
/// ラン終了画面の文字の大きさ・2カラムの幅と間隔・失うものチップの余白と間隔。
pub const TITLE_FONT: f32 = 72.0;
const SUMMARY_WIDTH: f32 = 1100.0;
const SUMMARY_GAP: f32 = 24.0;
const CHIP_GAP: f32 = 8.0;
const CHIP_PADDING_X: f32 = 12.0;
const CHIP_PADDING_Y: f32 = 6.0;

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

/// プレイ時間の表示(`mm:ss`)。
pub fn play_time_label(duration: Duration) -> String {
    let secs = duration.as_secs();
    format!("{:02}:{:02}", secs / 60, secs % 60)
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

/// ラン終了画面(UI)。敗因と、2カラム(`Panel`)の記録(到達した階・倒した敵・合計スコア・最大 REN・プレイ時間)・失うもの(カードとラン限りレリック)・残るもの(獲得ゴールド)、2列横並びの「ショップへ」「タイトルへ」のメニュー。
pub fn run_end_setup_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    profile: Res<Profile>,
    cards: Query<(&Name, &Caption, &Instances), With<Card>>,
    relics: Query<(&Name, &Caption, &Limit, &Instances), With<Relic>>,
) {
    let cause = run.cause().map_or("-", cause_label);
    let mut lost_cards = cards
        .iter()
        .map(|(name, caption, instances)| {
            (
                name.as_str(),
                format!("{} Lv{}", caption.name(), instances.len()),
            )
        })
        .collect::<Vec<_>>();
    lost_cards.sort_by_key(|(name, _)| *name);
    let mut lost_relics = relics
        .iter()
        .filter_map(|(name, caption, limit, instances)| {
            let temporary = instances.len().saturating_sub(profile.relic(name) as usize);
            if temporary == 0 {
                return None;
            }
            let label = if limit.get() > 1 && temporary > 1 {
                format!("{} ×{temporary}(ラン限り)", caption.name())
            } else {
                format!("{}(ラン限り)", caption.name())
            };
            Some((name.as_str(), label))
        })
        .collect::<Vec<_>>();
    lost_relics.sort_by_key(|(name, _)| *name);
    let lost = lost_cards
        .into_iter()
        .chain(lost_relics)
        .map(|(_, label)| label)
        .collect::<Vec<_>>();

    commands
        .spawn((Screen, DespawnOnExit(AppState::RunEnd)))
        .with_children(|screen| {
            screen.spawn((Text::new("ラン終了"), text_font(TITLE_FONT)));
            screen.spawn(NoteText::new(format!("敗因  {cause}")));
            screen
                .spawn(Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                    column_gap: Val::Px(SUMMARY_GAP),
                    width: Val::Px(SUMMARY_WIDTH),
                    ..default()
                })
                .with_children(|columns| {
                    // 左パネル: 記録。
                    columns.spawn((
                        Panel,
                        children![
                            NoteText::new("記録"),
                            BodyText::new(format!("到達した階  {}", run.floor())),
                            BodyText::new(format!("倒した敵  {}", run.defeated_enemies())),
                            BodyText::new(format!("合計スコア  {}", run.total_score())),
                            BodyText::new(format!("最大 REN  {}", run.max_ren())),
                            BodyText::new(format!(
                                "プレイ時間  {}",
                                play_time_label(run.play_time())
                            )),
                        ],
                    ));
                    // 右パネル: 失うもの・残るもの。
                    columns.spawn(Panel).with_children(|panel| {
                        panel.spawn(NoteText::new("失うもの"));
                        if lost.is_empty() {
                            panel.spawn(NoteText::new("なし"));
                        } else {
                            panel
                                .spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: Val::Px(CHIP_GAP),
                                    row_gap: Val::Px(CHIP_GAP),
                                    ..default()
                                })
                                .with_children(|chips| {
                                    for label in &lost {
                                        chips.spawn((
                                            Node {
                                                padding: UiRect::axes(
                                                    Val::Px(CHIP_PADDING_X),
                                                    Val::Px(CHIP_PADDING_Y),
                                                ),
                                                border: UiRect::all(Val::Px(FRAME_THICKNESS)),
                                                ..default()
                                            },
                                            BorderColor::all(FRAME_COLOR),
                                            children![NoteText::new(label.as_str())],
                                        ));
                                    }
                                });
                        }
                        panel.spawn(NoteText::new("残るもの"));
                        panel.spawn(HeadingText::new(format!("+{} GOLD", run.gold_earned())));
                    });
                });
            let menu = Menu::new(2);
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
        HeaderBar,
        HeaderBar::at(center, size),
        DespawnOnExit(AppState::Reward),
        children![
            HeadingText::new(format!("FLOOR {} クリア", run.floor().saturating_sub(1))),
            HeadingText::new(format!("+{} GOLD (計 {})", run.last_gold(), profile.gold())),
        ],
    ));
}
