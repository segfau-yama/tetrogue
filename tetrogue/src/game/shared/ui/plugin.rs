use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

/// UI の部品の登録。すべての文字(`Text`、`Text2d`)に、影(`TextShadow`、`Text2dShadow`)を必須の部品として付ける。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.register_required_components::<Text, TextShadow>()
            .register_required_components::<Text2d, Text2dShadow>();
    }
}
