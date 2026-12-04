//! 共通の UI の部品の描画。メニュー(`Menu`。項目の描画)、ゲージ(`Gauge`)、枠(`Frame`)。
use crate::game::shared::layout::{
    FRAME_COLOR, FRAME_THICKNESS, HEADER_COLOR, PANEL_COLOR, SELECTED_COLOR, Z_GRID, Z_PANEL,
};
use crate::game::shared::ui::component::{Frame, Gauge, Menu, MenuItem};
use bevy::prelude::*;

/// 選択が変わったとき、または項目(`MenuItem`)が付いたとき(作った直後を含む)、メニューの項目の枠と地の色を更新する。選んでいる項目は、明るい枠と `HEADER_COLOR` の地。ほかは、`FRAME_COLOR` の枠で、地はなし。文字は書き換えない。
pub fn menu_view_system(
    menus: Query<(Ref<Menu>, &Children)>,
    mut items: Query<(Ref<MenuItem>, &mut BorderColor, &mut BackgroundColor)>,
) {
    for (menu, children) in &menus {
        for (position, child) in children.iter().enumerate() {
            let Ok((item, mut border, mut background)) = items.get_mut(child) else {
                continue;
            };
            if !menu.is_changed() && !item.is_added() {
                continue;
            }
            let (frame, fill) = if position == menu.selected() {
                (SELECTED_COLOR, HEADER_COLOR)
            } else {
                (FRAME_COLOR, Color::NONE)
            };
            border.set_if_neq(BorderColor::all(frame));
            background.set_if_neq(BackgroundColor(fill));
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
