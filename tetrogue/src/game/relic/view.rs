//! レリック獲得画面の描画(UI)と、戦闘の画面の、持っているレリックの行(`RelicBar`)。
//! 獲得画面は、見出し、レリックの名前・説明・数の変化、「取る」「取らない」のメニュー。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::relic::component::{Offer, RelicBar, RewardItem, RewardMenu, Skip, Take};
use crate::game::shared::component::{Caption, Instances, Limit, Relic};
use crate::game::shared::layout::{
    BANNER_HEIGHT, DESIGN, NORMAL_COLOR, SELECTED_COLOR, Z_TEXT, text_font,
};
use crate::game::shared::schedule::AppState;
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 見出し、名前、説明、変化の文字の大きさと、行の間隔。
const TITLE_FONT: f32 = 72.0;
const NAME_FONT: f32 = 60.0;
const TEXT_FONT: f32 = 36.0;
const GAP: f32 = 18.0;
/// 項目の上の余白と、項目の文字の大きさ。
const MENU_MARGIN: f32 = 40.0;
const ITEM_FONT: f32 = 48.0;

/// 帯の下の、持っているレリックの行の高さ、文字の大きさ、色。盤面の上端(帯の下端から 40)の手前に収まる。
const RELICS_HEIGHT: f32 = 36.0;
const RELICS_FONT: f32 = 26.0;
const RELICS_COLOR: Color = Color::srgb(0.75, 0.82, 1.0);

impl RewardItem {
    /// 項目の部品。`marker` は、何をする項目かの印(`Take`・`Skip`)。`margin` は上の余白。
    pub fn bundle(self, margin: f32, marker: impl Bundle) -> impl Bundle {
        (
            self,
            marker,
            Text::new(self.label()),
            text_font(ITEM_FONT),
            TextColor(NORMAL_COLOR),
            TextShadow::default(),
            Node {
                margin: UiRect::top(Val::Px(margin)),
                ..default()
            },
        )
    }
}

/// 獲得画面(UI)。`OnEnter(Reward)` で、提示(`Offer`)のある Entity を、画面にする。提示がなければ(候補がなく、すぐ戦闘へ進むとき)、何も作らない。出るときは Entity ごと消える。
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
        .insert(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(GAP),
            ..default()
        })
        .with_children(|screen| {
            screen.spawn((
                Text::new("レリック獲得"),
                text_font(TITLE_FONT),
                TextShadow::default(),
            ));
            screen.spawn((
                Text::new(caption.name()),
                text_font(NAME_FONT),
                TextColor(SELECTED_COLOR),
                TextShadow::default(),
            ));
            for line in [caption.text().to_string(), change] {
                screen.spawn((Text::new(line), text_font(TEXT_FONT), TextShadow::default()));
            }
            screen.spawn(RewardItem::new(0, "取る").bundle(MENU_MARGIN, Take));
            screen.spawn(RewardItem::new(1, "取らない").bundle(0.0, Skip));
        });
}

/// 選択が変わったとき(作った直後を含む)、項目の色と「>」を更新する。
pub fn reward_view_system(
    menu: Single<&RewardMenu, Changed<RewardMenu>>,
    mut items: Query<(&RewardItem, &mut Text, &mut TextColor)>,
) {
    for (item, mut text, mut color) in &mut items {
        let selected = item.index() == menu.selected();
        let shown = if selected {
            format!("> {}", item.label())
        } else {
            item.label().to_string()
        };
        if text.0 != shown {
            text.0 = shown;
        }
        color.set_if_neq(TextColor(if selected {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        }));
    }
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
