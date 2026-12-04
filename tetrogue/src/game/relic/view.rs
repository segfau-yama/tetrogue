//! レリック獲得画面の描画(UI)と、戦闘の画面の、持っているレリックの行(`RelicBar`)。
//! 獲得画面は、見出し、レリックの名前・説明・数の変化、「取る」「取らない」のメニュー。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::relic::component::{Offer, RelicBar, Skip, Take};
use crate::game::shared::component::{Caption, Instances, Limit, Relic};
use crate::game::shared::layout::{BANNER_HEIGHT, DESIGN, SELECTED_COLOR, Z_TEXT, text_font};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 見出し、名前、説明、変化の文字の大きさ。
const TITLE_FONT: f32 = 72.0;
const NAME_FONT: f32 = 60.0;
const TEXT_FONT: f32 = 36.0;
/// 項目の上の余白。
const MENU_MARGIN: f32 = 40.0;

/// 帯の下の、持っているレリックの行の高さ、文字の大きさ、色。盤面の上端(帯の下端から 40)の手前に収まる。
const RELICS_HEIGHT: f32 = 36.0;
const RELICS_FONT: f32 = 26.0;
const RELICS_COLOR: Color = Color::srgb(0.75, 0.82, 1.0);

/// 獲得画面のレリックの段(UI)。`OnEnter(RewardStep::Relic)` で、提示(`Offer`)のある Entity を、画面にする。提示がなければ(候補がなく、すぐカードの段へ進むとき)、何も作らない。段を出るときは Entity ごと消える。
/// 提示の定義の `Caption` から、名前と説明を出す。変化の行は、重ねられるもの(`Limit` が2以上)は「×n → ×(n+1)」、重ねられないものは「なし → あり」。
pub fn reward_setup_system(
    mut commands: Commands,
    screen: Single<(Entity, &Offer)>,
    definitions: Query<(&Caption, &Limit, Option<&Instances>), With<Relic>>,
) {
    let (entity, offer) = *screen;
    let (caption, limit, instances) = definitions
        .get(offer.definition())
        .expect("提示の定義は消えない");
    let owned = instances.map_or(0, |instances| instances.len());
    let change = if limit.get() > 1 {
        format!("{} ×{} → ×{}", caption.name(), owned, owned + 1)
    } else {
        format!("{} なし → あり", caption.name())
    };
    commands
        .entity(entity)
        .insert(Screen)
        .with_children(|screen| {
            screen.spawn((Text::new("レリック獲得"), text_font(TITLE_FONT)));
            screen.spawn((
                Text::new(caption.name()),
                text_font(NAME_FONT),
                TextColor(SELECTED_COLOR),
            ));
            for line in [caption.text().to_string(), change] {
                screen.spawn((Text::new(line), text_font(TEXT_FONT)));
            }
            screen.spawn((
                Menu::default(),
                children![
                    (
                        MenuItem::new("取る"),
                        Take,
                        Node {
                            margin: UiRect::top(Val::Px(MENU_MARGIN)),
                            ..default()
                        },
                    ),
                    (MenuItem::new("取らない"), Skip),
                ],
            ));
        });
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
