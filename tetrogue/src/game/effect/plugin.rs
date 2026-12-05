use super::system::{
    drift_system, fade_system, health_trail_system, hit_flash_system, lifetime_system,
    motion_system, pop_scale_system, projectile_system,
};
use super::view::{
    attack_effect_system, attack_impact_system, clear_effect_system, damage_effect_system,
    damage_impact_system, hard_drop_effect_system, health_trail_setup_system, rise_effect_system,
};
use crate::game::shared::schedule::Set;
use bevy::prelude::*;

/// 戦闘演出の Plugin。`Set::Render` 内で「初期生成 → 移動・アニメーション更新 → 着弾演出生成」の 3 段で動かす。
/// 戦闘の進行(`SpawnCheck`〜`Judge`)には一切割り込まず、勝敗確定後の余韻中でも描画し続ける。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (
                    health_trail_setup_system,
                    hard_drop_effect_system,
                    clear_effect_system,
                    damage_effect_system,
                    attack_effect_system,
                    rise_effect_system,
                ),
                (
                    projectile_system,
                    drift_system,
                    motion_system,
                    hit_flash_system,
                    health_trail_system,
                    (lifetime_system, (pop_scale_system, fade_system)).chain(),
                ),
                (damage_impact_system, attack_impact_system),
            )
                .chain()
                .in_set(Set::Render),
        );
    }
}
