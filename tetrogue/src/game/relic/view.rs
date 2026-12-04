//! レリック獲得画面の描画(UI)。見出し、レリックの名前・説明・数の変化、「取る」「取らない」のメニュー。選んでいる項目は、色と「>」で示す。
//! 文字は、フォントのサブセットに入っている字だけを使う。
use crate::game::relic::component::{Decision, Offer, RewardItem, RewardMenu};
use crate::game::run::component::Relics;
use crate::game::shared::config::{RelicConfig, RelicKind};
use crate::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR, text_font};
use bevy::prelude::*;

/// 見出し、名前、説明、変化、項目の文字の大きさと、行の間隔。
const TITLE_FONT: f32 = 72.0;
const NAME_FONT: f32 = 60.0;
const TEXT_FONT: f32 = 36.0;
const ITEM_FONT: f32 = 48.0;
const GAP: f32 = 18.0;
/// 項目の上の余白。
const MENU_MARGIN: f32 = 40.0;

/// レリックの名前。
pub fn relic_name(kind: RelicKind) -> &'static str {
    match kind {
        RelicKind::Srs => "SRS",
        RelicKind::LockDown => "ロックダウン",
        RelicKind::Hold => "Hold",
        RelicKind::Next => "Next 表示",
        RelicKind::SevenBag => "7種1巡",
        RelicKind::Ghost => "ゴースト",
        RelicKind::Color => "ミノの色",
    }
}

/// レリックの説明。数値は設定(`RelicConfig`)から求める。
pub fn relic_description(kind: RelicKind, config: &RelicConfig) -> String {
    match kind {
        RelicKind::Srs => "回転で壁蹴りができる".to_string(),
        RelicKind::LockDown => format!(
            "接地しても{}秒は固定されない。重ねるごとに、やり直しが{}回増える",
            f64::from(config.lock_time_ms) / 1000.0,
            config.lock_resets_per_stack
        ),
        RelicKind::Hold => "ミノを1つ取っておける".to_string(),
        RelicKind::Next => "次に出るミノが見える。重ねるごとに1つ増える".to_string(),
        RelicKind::SevenBag => "ミノが7種ずつ1巡して出る".to_string(),
        RelicKind::Ghost => "落ちる位置が影で見える".to_string(),
        RelicKind::Color => "ミノが種類ごとの色になる".to_string(),
    }
}

/// 取ったときの変化。`owned` は、いま持っている数。
/// 重ねられるものは数の変化(Next は個数、ロックダウンはやり直しの回数)、ほかは「なし → あり」。
pub fn relic_change(kind: RelicKind, owned: u32, config: &RelicConfig) -> String {
    let resets = |stacks: u32| {
        let (count, _) = config.lock_down(stacks);
        match count {
            0 => "なし".to_string(),
            count => (count - 1).to_string(),
        }
    };
    match kind {
        RelicKind::LockDown => format!(
            "{} やり直し {} → {} 回",
            relic_name(kind),
            resets(owned),
            resets(owned + 1)
        ),
        RelicKind::Next => format!("{} {} → {}", relic_name(kind), owned, owned + 1),
        _ => format!("{} なし → あり", relic_name(kind)),
    }
}

/// 項目の表示名。
fn label(decision: Decision) -> &'static str {
    match decision {
        Decision::Take => "取る",
        Decision::Skip => "取らない",
    }
}

/// 獲得画面(UI)。`OnEnter(Reward)` で、提示(`Offer`)のある Entity を、画面にする。提示がなければ(候補がなく、すぐ戦闘へ進むとき)、何も作らない。出るときは Entity ごと消える。
pub fn reward_setup_system(
    mut commands: Commands,
    screen: Single<(Entity, &Offer)>,
    relics: Res<Relics>,
    config: Res<RelicConfig>,
) {
    let (entity, offer) = *screen;
    let kind = offer.kind();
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
                Text::new(relic_name(kind)),
                text_font(NAME_FONT),
                TextColor(SELECTED_COLOR),
                TextShadow::default(),
            ));
            for line in [
                relic_description(kind, &config),
                relic_change(kind, relics.count(kind), &config),
            ] {
                screen.spawn((Text::new(line), text_font(TEXT_FONT), TextShadow::default()));
            }
            for (index, decision) in Decision::ALL.into_iter().enumerate() {
                screen.spawn((
                    RewardItem(decision),
                    Text::new(label(decision)),
                    text_font(ITEM_FONT),
                    TextColor(NORMAL_COLOR),
                    TextShadow::default(),
                    Node {
                        margin: UiRect::top(Val::Px(if index == 0 { MENU_MARGIN } else { 0.0 })),
                        ..default()
                    },
                ));
            }
        });
}

/// 選択が変わったとき(作った直後を含む)、項目の色と「>」を更新する。
pub fn reward_view_system(
    menu: Single<&RewardMenu, Changed<RewardMenu>>,
    mut items: Query<(&RewardItem, &mut Text, &mut TextColor)>,
) {
    for (item, mut text, mut color) in &mut items {
        let selected = item.0 == menu.selected();
        let shown = if selected {
            format!("> {}", label(item.0))
        } else {
            label(item.0).to_string()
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
