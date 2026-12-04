//! 共通の UI の部品の操作。メニュー(`Menu`)の選択と決定。
use crate::game::shared::config::ControlConfig;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::ui::component::Menu;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 上下左右のキーで、すべてのメニューの選択を動かす(上、下、左、右の順に、最初に押されたキーが効く。項目の数は、メニューの子の数)。
/// 決定キーで、選んでいる項目を `MenuChosen` で知らせる。何をするかは、項目の印を見る画面が決める。
pub fn menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut menus: Query<(&mut Menu, &Children)>,
    mut chosen: MessageWriter<MenuChosen>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let (up, down) = (pressed(&control.menu_up), pressed(&control.menu_down));
    let (left, right) = (pressed(&control.menu_left), pressed(&control.menu_right));
    let confirm = pressed(&control.menu_confirm);
    for (mut menu, children) in &mut menus {
        let count = children.len();
        if count == 0 {
            continue;
        }
        let moved = if up {
            Some(menu.up(count))
        } else if down {
            Some(menu.down(count))
        } else if left {
            Some(menu.left(count))
        } else if right {
            Some(menu.right(count))
        } else {
            None
        };
        if let Some(moved) = moved {
            menu.set_if_neq(moved);
        }
        if confirm && let Some(item) = menu.chosen(children) {
            chosen.write(MenuChosen(item));
        }
    }
}
