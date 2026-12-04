//! 獲得画面のカードの段の画面(UI)。見出しと、カードの選択肢のメニュー。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::card::component::Pick;
use crate::game::shared::component::{Caption, Card, Instances, Limit};
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::{AppState, RewardStep};
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;
use rand::seq::IndexedRandom;

/// カードの定義から読む部品(`Entity`、名前、表示用の文字、上限、持っているものの一覧)。
type Definition = (
    Entity,
    &'static Name,
    &'static Caption,
    &'static Limit,
    Option<&'static Instances>,
);

/// 見出しの文字の大きさ。
const TITLE_FONT: f32 = 72.0;
/// 提示するカードの数の上限。
const OFFER_COUNT: usize = 3;

/// カードの段(`OnEnter(RewardStep::Card)`)で、選択肢を選んで画面(UI)を作る。段を出るときは Entity ごと消える。
/// 候補は、持っている数(`Instances`)が `Limit` 未満のカードの定義。`Name` の順に並べてから、重ならないように最大 `OFFER_COUNT` 枚を選ぶ(登録の順に左右されない)。
/// 項目は、`Pick`(選ぶ定義)を持つ。ラベルは、名前、レベルの変化(持っている数 → +1)、説明。
/// 候補が空なら、画面を作らずに戦闘へ進む。
pub fn card_setup_system(
    mut commands: Commands,
    definitions: Query<Definition, With<Card>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let mut candidates = definitions
        .iter()
        .filter(|(_, _, _, limit, instances)| {
            instances.map_or(0, |instances| instances.len()) < limit.get() as usize
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        next.set(AppState::Battle);
        return;
    }
    candidates.sort_by_key(|(_, name, ..)| name.as_str());
    let mut offers = candidates
        .choose_multiple(&mut rand::rng(), OFFER_COUNT)
        .copied()
        .collect::<Vec<_>>();
    offers.sort_by_key(|(_, name, ..)| name.as_str());
    commands
        .spawn((Screen, DespawnOnExit(RewardStep::Card)))
        .with_children(|screen| {
            screen.spawn((Text::new("カード獲得"), text_font(TITLE_FONT)));
            screen.spawn(Menu::default()).with_children(|menu| {
                for (definition, _, caption, _, instances) in offers {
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
