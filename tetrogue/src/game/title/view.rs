//! タイトル画面の描画(UI)。タイトルとメニュー、四隅の記録(ゴールド・最高到達階・所持している永続レリック)。メニューの描画は `shared/ui`(`menu_view_system`)。
use crate::game::save::component::Profile;
use crate::game::shared::component::{Caption, Limit, Relic};
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{HeadingText, IconBox, Menu, MenuItem, NoteText, Screen};
use crate::game::title::component::{PendingRelics, Quit, Settings, Shop, Start};
use bevy::prelude::*;

/// タイトルの文字の大きさ。
const TITLE_FONT: f32 = 120.0;

/// 四隅の表示の、画面の端からの余白と、永続レリック行の要素の間隔。
const CORNER_MARGIN: f32 = 40.0;
const RELIC_GAP: f32 = 12.0;

/// ゴールドの累計の表示。
fn gold_text(profile: &Profile) -> String {
    format!("GOLD {}", profile.gold())
}

/// 最高到達階の表示。
fn best_floor_text(profile: &Profile) -> String {
    format!("最高到達 FLOOR {}", profile.best_floor())
}

/// 永続レリックの略号の文字。重ねられるレリック(`limit > 1`)は `略号×数`(上限まで)、それ以外は略号だけ。
fn relic_badge(caption: &Caption, limit: &Limit, count: u32) -> String {
    if limit.get() > 1 {
        format!("{}×{}", caption.short(), count.min(limit.get()))
    } else {
        caption.short().to_string()
    }
}

/// 右上(`top`)か右下の位置。
fn corner(top: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: Val::Px(CORNER_MARGIN),
        top: if top {
            Val::Px(CORNER_MARGIN)
        } else {
            Val::Auto
        },
        bottom: if top {
            Val::Auto
        } else {
            Val::Px(CORNER_MARGIN)
        },
        ..default()
    }
}

/// 左下の永続レリック行の位置と横並びの `Node`。
fn relics_row() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(CORNER_MARGIN),
        bottom: Val::Px(CORNER_MARGIN),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: Val::Px(RELIC_GAP),
        ..default()
    }
}

/// タイトル画面(UI)。`OnEnter(Title)` で作り、タイトルを出るときに消える。メニュー(`Menu`)は、ここで作る。
/// 左下の永続レリック行は、`Startup` のあとに定義がそろってから `title_relics_system` が中身を入れる(`PendingRelics`)。
pub fn title_setup_system(mut commands: Commands, profile: Res<Profile>) {
    commands
        .spawn((Screen, DespawnOnExit(AppState::Title)))
        .with_children(|screen| {
            screen.spawn((Text::new("TETROGUE"), text_font(TITLE_FONT)));
            let menu = Menu::default();
            screen.spawn((
                menu,
                menu.node(),
                children![
                    (MenuItem::label("ラン開始"), Start),
                    (MenuItem::label("ショップ"), Shop),
                    (MenuItem::label("設定"), Settings),
                    (MenuItem::label("終了"), Quit)
                ],
            ));
            // 右上にゴールド、右下に最高到達階、左下に永続レリック行。
            screen.spawn((HeadingText::new(gold_text(&profile)), corner(true)));
            screen.spawn((NoteText::new(best_floor_text(&profile)), corner(false)));
            screen.spawn((relics_row(), PendingRelics));
        });
}

/// 左下の永続レリック行(`PendingRelics`)を、レリックの定義がそろってから1回だけ埋める。
/// `OnEnter(Title)` は `Startup` より先に動くため(`AGENT.md` 5章)、定義が作られたあとの `Update` で反映する。
/// 持っている数が 0 や、知らない名前の永続レリックは無視する。1つもなければ子を作らない。
pub fn title_relics_system(
    mut commands: Commands,
    row: Single<Entity, With<PendingRelics>>,
    profile: Res<Profile>,
    definitions: Query<(&Name, &Caption, &Limit), With<Relic>>,
) {
    if definitions.is_empty() {
        return;
    }
    let row = *row;
    commands.entity(row).remove::<PendingRelics>();
    let mut owned = definitions
        .iter()
        .filter_map(|(name, caption, limit)| {
            let count = profile.relic(name);
            (count > 0).then_some((name.as_str(), relic_badge(caption, limit, count)))
        })
        .collect::<Vec<_>>();
    if owned.is_empty() {
        return;
    }
    owned.sort_by_key(|(name, _)| *name);
    commands.entity(row).with_children(|row| {
        row.spawn(NoteText::new("所持している永続レリック"));
        for (_, label) in owned {
            row.spawn(IconBox::label(label));
        }
    });
}
