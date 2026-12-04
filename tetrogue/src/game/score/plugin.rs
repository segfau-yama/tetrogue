use super::view::{score_system, scorer_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// 得点板の Entity(`Scorer`)の作成(`OnEnter(Battle)` の `EnterSet::Spawn`)と、得点板の変化の反映(`Set::Render`)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            scorer_setup_system.in_set(EnterSet::Spawn),
        )
        .add_systems(Update, score_system.in_set(Set::Render));
    }
}
