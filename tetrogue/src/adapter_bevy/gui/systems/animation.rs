use crate::adapter_bevy::gui::components::Smooth;
use bevy::prelude::*;

/// 目標に近づく速さ(1秒あたり)。時定数は約 17 ミリ秒で、1マス(80)の移動は約 70 ミリ秒で追いつく。
const RATE: f32 = 60.0;
/// 目標までの距離がこれより近ければ、目標に合わせる。
const EPSILON: f32 = 1.0;

/// `Transform` の位置を、`Smooth` の目標に近づける。経過時間によらず、同じ軌道をたどる。
pub fn smooth_system(time: Res<Time>, mut query: Query<(&Smooth, &mut Transform)>) {
    let ratio = 1.0 - (-RATE * time.delta_secs()).exp();
    for (smooth, mut transform) in &mut query {
        let delta = smooth.target() - transform.translation;
        if delta == Vec3::ZERO {
            continue;
        }
        transform.translation = if delta.length() < EPSILON {
            smooth.target()
        } else {
            transform.translation + delta * ratio
        };
    }
}
