//! ショップ画面の描画(UI)。メニューの描画は `shared/ui`(`menu_view_system`)。
//! 項目の文字は、作るときも、買ったあとの書き換えも、`Buy::label` を使う。
use crate::game::save::component::Profile;
use crate::game::shared::component::{Caption, Limit, Price, Relic};
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use crate::game::shop::component::{Buy, GoldText, Leave};
use bevy::prelude::*;

/// 見出しの文字の大きさ。
const TITLE_FONT: f32 = 72.0;
/// ゴールドの文字の大きさ。
const GOLD_FONT: f32 = 40.0;

/// ショップ画面(UI)。`OnEnter(Shop)` で作り、ショップを出るときに消える。
/// レリックの定義ごとに「買う」の項目(`Buy`)を、保存名(`Name`)の順に並べ、最後に「もどる」を置く。上限まで持っているものと、ゴールドが足りないものも並べる。
pub fn shop_setup_system(
    mut commands: Commands,
    profile: Res<Profile>,
    definitions: Query<(Entity, &Name, &Caption, &Price, &Limit), With<Relic>>,
) {
    let mut listed = definitions.iter().collect::<Vec<_>>();
    listed.sort_by_key(|(_, name, ..)| name.as_str());
    commands
        .spawn((Screen, DespawnOnExit(AppState::Shop)))
        .with_children(|screen| {
            screen.spawn((Text::new("ショップ"), text_font(TITLE_FONT)));
            screen.spawn((
                Text::new(GoldText::label(profile.gold())),
                text_font(GOLD_FONT),
                GoldText,
            ));
            screen.spawn(Menu::default()).with_children(|menu| {
                for (definition, name, caption, price, limit) in listed {
                    let label = Buy::label(caption, price, limit, profile.relic(name));
                    menu.spawn((MenuItem::new(label), Buy::new(definition)));
                }
                menu.spawn((MenuItem::new("もどる"), Leave));
            });
        });
}

/// `Profile` が変わったとき、「買う」の項目の文字と、ゴールドの文字を書き換える(画面は作り直さないので、選んでいる位置は変わらない)。
/// 項目の見た目は、`MenuItem` が変わると `menu_view_system` が描き直す。
pub fn shop_view_system(
    profile: Res<Profile>,
    mut items: Query<(&Buy, &mut MenuItem)>,
    definitions: Query<(&Name, &Caption, &Price, &Limit), With<Relic>>,
    mut gold: Query<&mut Text, With<GoldText>>,
) {
    if !profile.is_changed() {
        return;
    }
    for (buy, mut item) in &mut items {
        let Ok((name, caption, price, limit)) = definitions.get(buy.definition()) else {
            continue;
        };
        let label = Buy::label(caption, price, limit, profile.relic(name));
        item.set_if_neq(MenuItem::new(label));
    }
    for mut text in &mut gold {
        text.set_if_neq(Text::new(GoldText::label(profile.gold())));
    }
}
