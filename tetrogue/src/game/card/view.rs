//! 獲得画面のカードの段の画面(UI)。見出しと、カードの選択肢のメニュー。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::card::component::{Offers, Pick};
use crate::game::shared::component::{Caption, Card, Instances};
use crate::game::shared::layout::text_font;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 見出しの文字の大きさ。
const TITLE_FONT: f32 = 72.0;

/// カードの段(UI)。`OnEnter(RewardStep::Card)` で、提示(`Offers`)のある Entity を、画面にする。提示がなければ(候補がなく、すぐ戦闘へ進むとき)、何も作らない。段を出るときは Entity ごと消える。
/// 項目は、`Pick`(選ぶ定義)を持つ。ラベルは、名前、レベルの変化(持っている数 → +1)、説明。
pub fn card_setup_system(
    mut commands: Commands,
    screen: Single<(Entity, &Offers)>,
    definitions: Query<(&Caption, Option<&Instances>), With<Card>>,
) {
    let (entity, offers) = *screen;
    commands
        .entity(entity)
        .insert(Screen)
        .with_children(|screen| {
            screen.spawn((Text::new("カード獲得"), text_font(TITLE_FONT)));
            screen.spawn(Menu::default()).with_children(|menu| {
                for &definition in offers.definitions() {
                    let (caption, instances) =
                        definitions.get(definition).expect("提示の定義は消えない");
                    let owned = instances.map_or(0, |instances| instances.len());
                    menu.spawn((
                        MenuItem::new(format!(
                            "{} Lv {} → {}  {}",
                            caption.name(),
                            owned,
                            owned + 1,
                            caption.text()
                        )),
                        Pick::new(definition),
                    ));
                }
            });
        });
}
