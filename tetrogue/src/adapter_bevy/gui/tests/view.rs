//! 描画に使う、座標変換や色の純粋な関数。
use super::fixtures::config;
use crate::adapter_bevy::core::models::mino::{Index, MinoKind};
use crate::adapter_bevy::gui::view::{
    CELL, MINI_CELL, PANEL, cell_center, dimmed, hold_center, layer, mini_offsets, mino_color,
    next_center, next_panel_center, next_panel_height, view_size,
};
use bevy::prelude::*;

#[test]
fn row_zero_is_top_and_y_grows_upward() {
    // 隠し行は2行なので、行 2 が表示される最上段。
    let top = cell_center(&config(), Index { i: 2, j: 0 }).unwrap();
    let below = cell_center(&config(), Index { i: 3, j: 0 }).unwrap();
    assert_eq!(top, Vec2::new(-4.5 * CELL, 9.5 * CELL));
    assert_eq!(below.y, top.y - CELL);
}

#[test]
fn bottom_right_cell_is_at_the_opposite_corner() {
    let bottom_right = cell_center(&config(), Index { i: 21, j: 9 }).unwrap();
    assert_eq!(bottom_right, Vec2::new(4.5 * CELL, -9.5 * CELL));
}

#[test]
fn hidden_rows_are_not_drawn() {
    assert_eq!(cell_center(&config(), Index { i: 0, j: 3 }), None);
    assert_eq!(cell_center(&config(), Index { i: 1, j: 3 }), None);
    assert!(cell_center(&config(), Index { i: 2, j: 3 }).is_some());
}

#[test]
fn hold_is_left_and_next_is_right_of_the_board() {
    let board_half_width = 5.0 * CELL;
    assert!(hold_center(&config()).x < -board_half_width - PANEL / 2.0);
    assert!(next_center(&config(), 0).x > board_half_width + PANEL / 2.0);
    // 左右対称。
    assert_eq!(hold_center(&config()).x, -next_center(&config(), 0).x);
}

#[test]
fn next_slots_go_down_one_after_another() {
    let ys: Vec<f32> = (0..3).map(|slot| next_center(&config(), slot).y).collect();
    assert!(ys[0] > ys[1] && ys[1] > ys[2]);
    assert_eq!(ys[0] - ys[1], ys[1] - ys[2]);
}

#[test]
fn next_panel_covers_every_visible_slot() {
    let config = config();
    let top = next_panel_center(&config).y + next_panel_height(&config) / 2.0;
    let bottom = next_panel_center(&config).y - next_panel_height(&config) / 2.0;
    (0..config.next_visible_count).for_each(|slot| {
        let y = next_center(&config, slot).y;
        assert!(bottom < y && y < top);
    });
    // 枠の上端は盤面の上端と同じ。
    assert_eq!(top, 10.0 * CELL);
}

#[test]
fn view_contains_board_and_both_panels() {
    let size = view_size(&config());
    let right_edge = next_center(&config(), 0).x + PANEL / 2.0;
    assert!(size.x / 2.0 > right_edge);
    assert!(size.y / 2.0 > 10.0 * CELL);
}

#[test]
fn mini_offsets_have_four_cells_centered_on_the_shape() {
    for kind in MinoKind::ALL {
        let offsets = mini_offsets(kind);
        assert_eq!(offsets.len(), 4, "{kind:?}");
        let xs = offsets.iter().map(|offset| offset.x);
        let ys = offsets.iter().map(|offset| offset.y);
        // 形の外接する四角形が、原点を中心にする。
        assert_eq!(
            xs.clone().fold(f32::MAX, f32::min),
            -xs.fold(f32::MIN, f32::max)
        );
        assert_eq!(
            ys.clone().fold(f32::MAX, f32::min),
            -ys.fold(f32::MIN, f32::max)
        );
    }
}

#[test]
fn mini_offsets_of_i_are_horizontal_and_of_o_are_square() {
    assert_eq!(
        mini_offsets(MinoKind::I),
        [-1.5, -0.5, 0.5, 1.5].map(|x| Vec2::new(x, 0.0))
    );
    assert_eq!(
        mini_offsets(MinoKind::O),
        [(-0.5, 0.5), (0.5, 0.5), (-0.5, -0.5), (0.5, -0.5)].map(|(x, y)| Vec2::new(x, y))
    );
}

#[test]
fn mini_cell_fits_the_panel() {
    // 最も幅が広い I でも枠に収まる。
    assert!(4.0 * MINI_CELL < PANEL);
}

#[test]
fn mino_colors_are_saturated_and_distinct() {
    let hex = |kind| {
        let c = mino_color(kind).to_srgba();
        [c.red, c.green, c.blue].map(|v| (v * 255.0).round() as u8)
    };
    assert_eq!(hex(MinoKind::I), [0x42, 0xaf, 0xe1]);
    assert_eq!(hex(MinoKind::O), [0xf7, 0xd3, 0x08]);
    assert_eq!(hex(MinoKind::T), [0xb9, 0x4b, 0xc6]);
    assert_eq!(hex(MinoKind::S), [0x66, 0xc6, 0x5c]);
    assert_eq!(hex(MinoKind::Z), [0xef, 0x62, 0x4d]);
    assert_eq!(hex(MinoKind::J), [0x11, 0x65, 0xb5]);
    assert_eq!(hex(MinoKind::L), [0xef, 0x95, 0x35]);
    // 7色とも、色が重ならない。
    let all: std::collections::HashSet<_> = MinoKind::ALL.into_iter().map(hex).collect();
    assert_eq!(all.len(), 7);
}

#[test]
fn dimmed_is_darker_and_keeps_alpha() {
    let original = mino_color(MinoKind::T).with_alpha(0.5).to_srgba();
    let dim = dimmed(mino_color(MinoKind::T).with_alpha(0.5)).to_srgba();
    assert!(dim.red < original.red && dim.green < original.green && dim.blue < original.blue);
    assert_eq!(dim.alpha, 0.5);
}

#[test]
fn layers_are_ordered_back_to_front() {
    let order = [
        layer::BACKGROUND,
        layer::FRAME,
        layer::GRID,
        layer::LOCKED,
        layer::GHOST,
        layer::ACTIVE,
        layer::SHADE,
    ];
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
}
