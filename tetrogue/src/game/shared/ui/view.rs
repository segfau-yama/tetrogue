//! 共通の UI の部品の描画と操作。メニュー(`Menu`。選択の操作と、項目の描画)、ゲージ(`Gauge`)、枠(`Frame`)。
use crate::game::shared::config::ControlConfig;
use crate::game::shared::layout::{
    FRAME_COLOR, FRAME_THICKNESS, NORMAL_COLOR, PANEL_COLOR, SELECTED_COLOR, Z_GRID, Z_PANEL,
};
use crate::game::shared::ui::component::{Frame, Gauge, Menu, MenuItem};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 選択が変わったとき(作った直後を含む)、メニューの項目の文字と色を更新する。選んでいる項目は、「> 」と選択色。
pub fn menu_view_system(
    menus: Query<(&Menu, &Children), Changed<Menu>>,
    mut items: Query<(&MenuItem, &mut Text, &mut TextColor)>,
) {
    for (menu, children) in &menus {
        for (position, child) in children.iter().enumerate() {
            let Ok((item, mut text, mut color)) = items.get_mut(child) else {
                continue;
            };
            let selected = position == menu.selected();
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

/// 上下のキーで、すべてのメニューの選択を動かす。上のキーが先に効く。項目の数は、メニューの子の数。
pub fn menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut menus: Query<(&mut Menu, &Children)>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let (up, down) = (pressed(&control.menu_up), pressed(&control.menu_down));
    if !up && !down {
        return;
    }
    for (mut menu, children) in &mut menus {
        if children.is_empty() {
            continue;
        }
        let moved = if up {
            menu.up(children.len())
        } else {
            menu.down(children.len())
        };
        menu.set_if_neq(moved);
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
    // 外枠の4辺(中心、大きさ)。地の外側に、`FRAME_THICKNESS` の太さで囲む。中心は、地の中心からの相対。
    let t = FRAME_THICKNESS;
    let Vec2 { x, y } = frame.size();
    let bars = [
        (Vec2::new(0.0, (y + t) / 2.0), Vec2::new(x + 2.0 * t, t)),
        (Vec2::new(0.0, -(y + t) / 2.0), Vec2::new(x + 2.0 * t, t)),
        (Vec2::new(-(x + t) / 2.0, 0.0), Vec2::new(t, y)),
        (Vec2::new((x + t) / 2.0, 0.0), Vec2::new(t, y)),
    ];
    commands
        .entity(add.entity)
        .insert(Sprite::from_color(PANEL_COLOR, frame.size()))
        .with_children(|panel| {
            for (offset, bar) in bars {
                panel.spawn((
                    Sprite::from_color(FRAME_COLOR, bar),
                    Transform::from_translation(offset.extend(Z_GRID - Z_PANEL)),
                ));
            }
        });
}
