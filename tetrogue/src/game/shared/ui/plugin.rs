use super::view::menu_view_system;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

/// UI の部品の登録と描画。メニューの項目の描画(`menu_view_system`)と、すべての文字(`Text`、`Text2d`)に、影(`TextShadow`、`Text2dShadow`)を必須の部品として付ける。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.register_required_components::<Text, TextShadow>()
            .register_required_components::<Text2d, Text2dShadow>()
            .add_systems(Update, menu_view_system);
    }
}
