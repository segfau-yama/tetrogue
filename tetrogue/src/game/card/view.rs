//! 獲得画面のカードの画面(UI)。見出し、カードの選択肢とスキップのメニュー、注記。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::card::component::{Offers, Pick, Skip};
use crate::game::shared::component::{Caption, Card, Instances};
use crate::game::shared::layout::{NORMAL_COLOR, REWARD_CARD, text_font, ui_node};
use crate::game::shared::ui::component::{Menu, MenuItem};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 見出しと注記の文字の大きさ。
const TITLE_FONT: f32 = 40.0;
const NOTE_FONT: f32 = 20.0;
/// 見出し・メニュー・注記の間隔。
const GAP: f32 = 30.0;

/// 獲得画面のカード(UI)。`OnEnter(Reward)` で、提示(`Offers`)のある Entity を、画面にする(候補がなくても作る。そのときは「スキップ」だけが並ぶ)。画面を出るときは Entity ごと消える。
/// 項目は、`Pick`(選ぶ定義)を持つ。ラベルは、名前、レベルの変化(持っている数 → +1。持っていなければ NEW)、説明。最後に `Skip` の項目。画面の `Menu` は、これだけ。
pub fn card_setup_system(
    mut commands: Commands,
    screen: Single<(Entity, &Offers)>,
    definitions: Query<(&Caption, Option<&Instances>), With<Card>>,
) {
    let (entity, offers) = *screen;
    let (center, size) = REWARD_CARD;
    commands
        .entity(entity)
        .insert(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(GAP),
            ..ui_node(center, size)
        })
        .with_children(|screen| {
            if !offers.definitions().is_empty() {
                screen.spawn((Text::new("カードを1枚選ぶ"), text_font(TITLE_FONT)));
            }
            let menu = Menu::default();
            screen.spawn((menu, menu.node())).with_children(|menu| {
                for &definition in offers.definitions() {
                    let (caption, instances) =
                        definitions.get(definition).expect("提示の定義は消えない");
                    let owned = instances.map_or(0, |instances| instances.len());
                    let level = if owned == 0 {
                        "NEW → Lv1".to_string()
                    } else {
                        format!("Lv{} → Lv{}", owned, owned + 1)
                    };
                    menu.spawn((
                        MenuItem::label(format!(
                            "{}  {}  {}",
                            caption.name(),
                            level,
                            caption.text()
                        )),
                        Pick::new(definition),
                    ));
                }
                menu.spawn((MenuItem::label("スキップ → 次の階"), Skip));
            });
            screen.spawn((
                Text::new("同じカードを選ぶとレベルが上がる(最大 Lv5)。"),
                text_font(NOTE_FONT),
                TextColor(NORMAL_COLOR),
            ));
        });
}
