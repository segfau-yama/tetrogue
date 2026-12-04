//! 共通の UI の部品の描画。メニューの項目(`Menu`)とゲージ(`Gauge`)。
use crate::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR};
use crate::game::shared::ui::component::{Gauge, Menu, MenuItem};
use bevy::prelude::*;

/// 選択が変わったとき(作った直後を含む)、メニューの項目の文字と色を更新する。選んでいる項目は、「> 」と選択色。
pub fn menu_view_system(
    menus: Query<(&Menu, &Children), Changed<Menu>>,
    mut items: Query<(&MenuItem, &mut Text, &mut TextColor)>,
) {
    for (menu, children) in &menus {
        for &child in children {
            let Ok((item, mut text, mut color)) = items.get_mut(child) else {
                continue;
            };
            let selected = menu.selects(item);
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
}

/// ゲージが変わったとき(作った直後を含む)、満ちている部分の大きさと位置を更新する。
pub fn gauge_view_system(mut gauges: Query<(&Gauge, &mut Sprite, &mut Transform), Changed<Gauge>>) {
    for (gauge, mut sprite, mut transform) in &mut gauges {
        sprite.custom_size = Some(gauge.filled());
        transform.translation.x = gauge.center_x();
    }
}
