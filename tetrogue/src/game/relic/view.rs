//! 獲得画面のレリックの行の描画(UI)と、戦闘の画面の、持っているレリックの行(`RelicBar`)。
//! 獲得画面のレリックの行は、略号の箱、名前・説明・数の変化。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::relic::component::{Gained, RelicBar};
use crate::game::shared::component::{Caption, Instances, Limit, Relic};
use crate::game::shared::layout::{
    BANNER_HEIGHT, DESIGN, FRAME_COLOR, FRAME_THICKNESS, NORMAL_COLOR, REWARD_RELIC,
    SELECTED_COLOR, Z_TEXT, text_font, ui_node,
};
use crate::game::shared::schedule::AppState;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 獲得画面のレリックの行の、箱の大きさ、略号・注記・名前の文字の大きさ、余白。
const ICON: f32 = 68.0;
const ICON_FONT: f32 = 20.0;
const NOTE_FONT: f32 = 18.0;
const NAME_FONT: f32 = 30.0;
const PADDING: f32 = 20.0;
const ROW_GAP: f32 = 28.0;

/// 帯の下の、持っているレリックの行の高さ、文字の大きさ、色。盤面の上端(帯の下端から 40)の手前に収まる。
const RELICS_HEIGHT: f32 = 36.0;
const RELICS_FONT: f32 = 26.0;
const RELICS_COLOR: Color = Color::srgb(0.74, 0.757, 0.776);

/// 獲得画面のレリックの行(UI)。`OnEnter(Reward)` で、自動で取ったレリック(`Gained`)のある Entity を、画面にする。取ったものがなければ(取れるレリックがないとき)、何も作らない。画面を出るときは Entity ごと消える。
/// 定義の `Caption` から、略号の箱と、名前と説明を出す。変化の行は、重ねられるもの(`Limit` が2以上)は「×n → ×(n+1)」、重ねられないものは「なし → あり」。
pub fn gain_view_system(
    mut commands: Commands,
    gained: Option<Single<(Entity, &Gained)>>,
    definitions: Query<(&Caption, &Limit), With<Relic>>,
) {
    let Some(gained) = gained else {
        return;
    };
    let (entity, gained) = *gained;
    let (caption, limit) = definitions
        .get(gained.definition())
        .expect("取ったレリックの定義は消えない");
    let owned = gained.before();
    let change = if limit.get() > 1 {
        format!("{} ×{} → ×{}", caption.name(), owned, owned + 1)
    } else {
        format!("{} なし → あり", caption.name())
    };
    let (center, size) = REWARD_RELIC;
    commands.entity(entity).insert((
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(ROW_GAP),
            padding: UiRect::all(Val::Px(PADDING)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..ui_node(center, size)
        },
        BorderColor::all(FRAME_COLOR),
        children![
            (
                Node {
                    width: Val::Px(ICON),
                    height: Val::Px(ICON),
                    border: UiRect::all(Val::Px(FRAME_THICKNESS)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(NORMAL_COLOR),
                children![(Text::new(caption.short()), text_font(ICON_FONT))],
            ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                children![
                    (
                        Text::new(format!("レリック獲得  {}", caption.text())),
                        text_font(NOTE_FONT),
                        TextColor(NORMAL_COLOR),
                    ),
                    (
                        Text::new(change),
                        text_font(NAME_FONT),
                        TextColor(SELECTED_COLOR),
                    ),
                ],
            ),
        ],
    ));
}

/// 戦闘の開始時(`EnterSet::Spawn`)に、持っているレリックの略号の行(`RelicBar`。`Text2d`)を、帯の下に作る。持っていなければ作らない。
/// 持っているレリックは、定義の `Instances` で数える。`Name` の順に、略号を空白でつなぐ。重ねられるもの(`Limit` が2以上)は、`×n` を付ける。
pub fn relic_bar_setup_system(
    mut commands: Commands,
    definitions: Query<(&Name, &Caption, &Limit, &Instances), With<Relic>>,
) {
    let mut owned = definitions
        .iter()
        .map(|(name, caption, limit, instances)| {
            let label = if limit.get() > 1 {
                format!("{}×{}", caption.short(), instances.len())
            } else {
                caption.short().to_string()
            };
            (name.as_str(), label)
        })
        .collect::<Vec<_>>();
    if owned.is_empty() {
        return;
    }
    owned.sort();
    let shown = owned
        .into_iter()
        .map(|(_, label)| label)
        .collect::<Vec<_>>()
        .join(" ");
    let row = Vec2::new(0.0, (DESIGN.y - 2.0 * BANNER_HEIGHT - RELICS_HEIGHT) / 2.0);
    commands.spawn((
        RelicBar,
        Text2d::new(shown),
        text_font(RELICS_FONT),
        TextColor(RELICS_COLOR),
        Transform::from_translation(row.extend(Z_TEXT)),
        DespawnOnExit(AppState::Battle),
    ));
}
