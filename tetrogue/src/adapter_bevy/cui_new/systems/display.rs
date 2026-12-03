use crate::adapter_bevy::core::models::mino::Mino;
use crate::adapter_bevy::cui_new::components::Display;
use bevy::prelude::*;

/// 追加された `Mino` の Entity に、その種類の `Display` を付ける。
pub fn display_system(mut commands: Commands, minos: Query<(Entity, &Mino), Added<Mino>>) {
    for (entity, mino) in &minos {
        commands.entity(entity).insert(Display::from(mino.kind()));
    }
}
