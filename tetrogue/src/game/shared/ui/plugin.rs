use super::system::menu_input_system;
use super::view::{frame_view_system, gauge_view_system, menu_view_system};
use crate::game::shared::schedule::Set;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

/// UI の部品の登録と描画。枠(`Frame`)の地と4辺(`frame_view_system`。`Add` の observer)、メニューの選択と決定の操作(`menu_input_system`)と項目の描画(`menu_view_system`)、ゲージの描画(`gauge_view_system`。ゲージは戦闘の描画のあと)と、すべての文字(`Text`、`Text2d`)に、影(`TextShadow`、`Text2dShadow`)を必須の部品として付ける。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(frame_view_system)
            .register_required_components::<Text, TextShadow>()
            .register_required_components::<Text2d, Text2dShadow>()
            .add_systems(
                Update,
                (
                    menu_input_system.before(menu_view_system),
                    menu_view_system,
                    gauge_view_system.after(Set::Render),
                ),
            );
    }
}
