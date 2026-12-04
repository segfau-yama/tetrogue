//! 共通の UI の部品の描画。メニューの項目(`Menu`)、ゲージ(`Gauge`)、枠(`Frame`)。
use crate::game::shared::layout::{
    FRAME_COLOR, NORMAL_COLOR, PANEL_COLOR, SELECTED_COLOR, Z_GRID, Z_PANEL,
};
use crate::game::shared::ui::component::{Frame, Gauge, Menu, MenuItem};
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

/// `Frame` が付いたとき、地のスプライトと、4辺の枠(子)を付ける。枠は、地(`Z_PANEL`)より手前、`Z_GRID` に置く。
pub fn frame_view_system(add: On<Add<Frame>>, frames: Query<&Frame>, mut commands: Commands) {
    let Ok(frame) = frames.get(add.entity) else {
        return;
    };
    commands
        .entity(add.entity)
        .insert(Sprite::from_color(PANEL_COLOR, frame.size()))
        .with_children(|panel| {
            for (offset, bar) in frame.bars() {
                panel.spawn((
                    Sprite::from_color(FRAME_COLOR, bar),
                    Transform::from_translation(offset.extend(Z_GRID - Z_PANEL)),
                ));
            }
        });
}
