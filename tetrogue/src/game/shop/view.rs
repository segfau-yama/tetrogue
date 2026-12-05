//! ショップ画面の描画(UI)。メニューの枠と地は `shared/ui`(`menu_view_system`)。
//! 所持数・値段・ゴールドの文字は、作るときも、買ったあとの書き換えも、同じラベル関数を使う(書き換えは、この画面が行う)。
use crate::game::save::component::Profile;
use crate::game::shared::component::{Caption, Limit, Price, Relic};
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{
    BodyText, HeaderBar, HeadingText, IconBox, Menu, MenuItem, NoteText, Screen,
};
use crate::game::shop::component::{Buy, GoldText, Leave, OwnedText, PriceText};
use bevy::prelude::*;

/// ショップ全体の幅、縦の間隔、カードの列数。
const CONTENT_WIDTH: f32 = 1800.0;
const CONTENT_GAP: f32 = 24.0;
const COLUMNS: usize = 4;

/// 所持数の文字(上限まで / 上限)。
fn owned_label(limit: &Limit, owned: u32) -> String {
    let limit = limit.get();
    // 上限が下がる前のセーブは、上限より多く持っていることがある。表示は上限までにする。
    let owned = owned.min(limit);
    format!("所持 {owned}/{limit}")
}

/// 値段の文字。上限まで持っていれば「売り切れ」。
fn price_label(price: &Price, limit: &Limit, owned: u32) -> String {
    let limit = limit.get();
    let owned = owned.min(limit);
    if owned >= limit {
        "売り切れ".to_string()
    } else {
        format!("{} G", price.for_next(owned))
    }
}

/// ゴールドの文字。
fn gold_label(gold: u64) -> String {
    format!("GOLD {gold}")
}

/// ショップ画面(UI)。`OnEnter(Shop)` で作り、ショップを出るときに消える。
/// 上部に `HeaderBar`(見出しとゴールド)、中央に4列グリッドのカード(保存名(`Name`)順のレリックと最下行全幅の「もどる」)、下部に永続の注記を置く。
/// 上限まで持っているものと、ゴールドが足りないものも並べる。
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
            screen
                .spawn(Node {
                    width: Val::Px(CONTENT_WIDTH),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(CONTENT_GAP),
                    ..default()
                })
                .with_children(|content| {
                    content.spawn((
                        HeaderBar,
                        children![
                            HeadingText::new("ショップ(永続レリック)"),
                            (HeadingText::new(gold_label(profile.gold())), GoldText),
                        ],
                    ));
                    let menu = Menu::new(COLUMNS);
                    content
                        .spawn((
                            menu,
                            Node {
                                width: Val::Percent(100.0),
                                ..menu.node()
                            },
                        ))
                        .with_children(|menu| {
                            for (definition, name, caption, price, limit) in listed {
                                let owned = profile.relic(name);
                                menu.spawn((
                                    MenuItem,
                                    MenuItem::card_node(),
                                    Buy::new(definition),
                                    children![
                                        (
                                            Node {
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            children![
                                                IconBox::label(caption.short()),
                                                (
                                                    NoteText::new(owned_label(limit, owned)),
                                                    OwnedText::new(definition),
                                                ),
                                            ],
                                        ),
                                        HeadingText::new(caption.name()),
                                        BodyText::new(caption.text()),
                                        (
                                            BodyText::new(price_label(price, limit, owned)),
                                            PriceText::new(definition),
                                        ),
                                    ],
                                ));
                            }
                            menu.spawn((
                                MenuItem,
                                MenuItem::span_node(COLUMNS as u16),
                                Leave,
                                children![(Text::new("もどる"), text_font(MenuItem::FONT))],
                            ));
                        });
                    content.spawn(NoteText::new(
                        "購入したレリックは、すべてのランで最初から有効。",
                    ));
                });
        });
}

/// ショップの書き換え対象の文字(`T`)。ほかの2つ(`U`、`V`)とは別の Entity であることを `Without` で示し、クエリの衝突を避ける。
type RelicText<'w, 's, T, U, V> =
    Query<'w, 's, (&'static T, &'static mut Text), (Without<U>, Without<V>)>;
type GoldQuery<'w, 's> =
    Query<'w, 's, &'static mut Text, (With<GoldText>, Without<OwnedText>, Without<PriceText>)>;

/// `Profile` が変わったとき、所持数・値段・ゴールドの文字だけを書き換える(画面は作り直さないので、選んでいる位置は変わらない)。
pub fn shop_view_system(
    profile: Res<Profile>,
    definitions: Query<(&Name, &Price, &Limit), With<Relic>>,
    mut owned_texts: RelicText<OwnedText, PriceText, GoldText>,
    mut price_texts: RelicText<PriceText, OwnedText, GoldText>,
    mut gold: GoldQuery,
) {
    if !profile.is_changed() {
        return;
    }
    for (owned, mut text) in &mut owned_texts {
        let Ok((name, _, limit)) = definitions.get(owned.definition()) else {
            continue;
        };
        text.set_if_neq(Text::new(owned_label(limit, profile.relic(name))));
    }
    for (price_text, mut text) in &mut price_texts {
        let Ok((name, price, limit)) = definitions.get(price_text.definition()) else {
            continue;
        };
        text.set_if_neq(Text::new(price_label(price, limit, profile.relic(name))));
    }
    for mut text in &mut gold {
        text.set_if_neq(Text::new(gold_label(profile.gold())));
    }
}
