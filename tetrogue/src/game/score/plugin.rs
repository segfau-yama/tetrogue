use super::view::{score_setup_system, score_system};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// HUD の Entity の作成(`OnEnter(Battle)` の `EnterSet::View`)と、得点板の変化の反映(`Set::Render`)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            score_setup_system.in_set(EnterSet::View),
        )
        .add_systems(Update, score_system.in_set(Set::Render));
    }
}
