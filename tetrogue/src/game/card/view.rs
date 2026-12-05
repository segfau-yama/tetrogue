//! 獲得画面のカードの画面(UI)。見出し、3列のカード候補とスキップのメニュー、注記。選んでいる項目は、`shared/ui` の枠と地で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::card::component::{Offers, Pick, Skip};
use crate::game::shared::component::{Caption, Card, Instances, Limit};
use crate::game::shared::layout::{FRAME_COLOR, FRAME_THICKNESS, REWARD_CARD, text_font, ui_node};
use crate::game::shared::ui::component::{BodyText, HeadingText, Menu, MenuItem, NoteText};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 見出し・メニュー・注記の間隔。
const GAP: f32 = 30.0;
/// カードの絵柄枠(プレースホルダー)の高さ。
const ART_HEIGHT: f32 = 180.0;
/// カード候補を並べる列の数。
const COLUMNS: usize = 3;

/// 獲得画面のカード(UI)。`OnEnter(Reward)` で、提示(`Offers`)のある Entity を、画面にする(候補がなくても作る。そのときは「スキップ」だけが並ぶ)。画面を出るときは Entity ごと消える。
/// 項目は、`Pick`(選ぶ定義)を持つ3列グリッドのカード(絵柄枠、名前、レベルの変化、説明)と、最下行の全幅に置く `Skip` の項目。画面の `Menu` は、これだけ。
pub fn card_setup_system(
    mut commands: Commands,
    screen: Single<(Entity, &Offers)>,
    definitions: Query<(&Caption, &Limit, Option<&Instances>), With<Card>>,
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
                screen.spawn(HeadingText::new("カードを1枚選ぶ"));
            }
            let menu = Menu::new(COLUMNS);
            screen
                .spawn((
                    menu,
                    Node {
                        width: Val::Percent(100.0),
                        ..menu.node()
                    },
                ))
                .with_children(|menu| {
                    for &definition in offers.definitions() {
                        let (caption, limit, instances) =
                            definitions.get(definition).expect("提示の定義は消えない");
                        let owned = instances.map_or(0, |instances| instances.len());
                        let level = if limit.get() == 1 {
                            "NEW (1枚限り)".to_string()
                        } else if owned == 0 {
                            "NEW → Lv1".to_string()
                        } else {
                            format!("Lv{} → Lv{}", owned, owned + 1)
                        };
                        menu.spawn((
                            MenuItem,
                            MenuItem::card_node(),
                            Pick::new(definition),
                            children![
                                (
                                    Node {
                                        height: Val::Px(ART_HEIGHT),
                                        border: UiRect::all(Val::Px(FRAME_THICKNESS)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BorderColor::all(FRAME_COLOR),
                                    children![NoteText::new("絵柄")],
                                ),
                                HeadingText::new(caption.name()),
                                NoteText::new(level),
                                BodyText::new(caption.text()),
                            ],
                        ));
                    }
                    menu.spawn((
                        MenuItem,
                        MenuItem::span_node(COLUMNS as u16),
                        Skip,
                        children![(Text::new("スキップ → 次の階"), text_font(MenuItem::FONT))],
                    ));
                });
            screen.spawn(NoteText::new(
                "同じカードを選ぶとレベルが上がる(上限まで)。",
            ));
        });
}
