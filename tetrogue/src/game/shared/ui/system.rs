//! 共通の UI の部品の操作。メニュー(`Menu`)の選択と決定。
use crate::game::shared::config::ControlConfig;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::ui::component::Menu;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 上下のキーで、すべてのメニューの選択を動かす(上のキーが先に効く。項目の数は、メニューの子の数)。
/// 決定キーで、選んでいる項目を `MenuChosen` で知らせる。何をするかは、項目の印を見る画面が決める。
pub fn menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut menus: Query<(&mut Menu, &Children)>,
    mut chosen: MessageWriter<MenuChosen>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let (up, down) = (pressed(&control.menu_up), pressed(&control.menu_down));
    let confirm = pressed(&control.menu_confirm);
    for (mut menu, children) in &mut menus {
        if children.is_empty() {
            continue;
        }
        if up || down {
            let moved = if up {
                menu.up(children.len())
            } else {
                menu.down(children.len())
            };
            menu.set_if_neq(moved);
        }
        if confirm && let Some(item) = menu.chosen(children) {
            chosen.write(MenuChosen(item));
        }
    }
}
