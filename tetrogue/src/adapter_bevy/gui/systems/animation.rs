//! 汎用の Component を動かす system。何の演出かは知らない(演出の Entity を作るのは `effects.rs`)。
use crate::adapter_bevy::gui::components::{Fade, Lifetime, Scale, Smooth, Trauma, Velocity};
use crate::adapter_bevy::gui::style::{SHAKE_OFFSET, SHAKE_SPEED, TRAUMA_DECAY};
use bevy::prelude::*;

/// 目標に近づく速さ(1秒あたり)。時定数は約 17 ミリ秒で、1マス(80)の移動は約 70 ミリ秒で追いつく。
const RATE: f32 = 60.0;
/// 位置(world の長さ)の差がこれより小さければ、目標に合わせる。
const EPSILON: f32 = 1.0;
/// 大きさの差がこれより小さければ、目標に合わせる。
const SCALE_EPSILON: f32 = 0.01;

/// `Transform` の位置と大きさを、`Smooth` の目標に近づける。経過時間によらず、同じ軌道をたどる。
pub fn smooth_system(time: Res<Time>, mut query: Query<(&Smooth, &mut Transform)>) {
    let ratio = 1.0 - (-RATE * time.delta_secs()).exp();
    for (smooth, mut transform) in &mut query {
        let delta = smooth.target() - transform.translation;
        if delta != Vec3::ZERO {
            transform.translation = if delta.length() < EPSILON {
                smooth.target()
            } else {
                transform.translation + delta * ratio
            };
        }
        let delta = smooth.scale() - transform.scale.x;
        if delta != 0.0 {
            let scale = if delta.abs() < SCALE_EPSILON {
                smooth.scale()
            } else {
                transform.scale.x + delta * ratio
            };
            transform.scale = Vec3::new(scale, scale, 1.0);
        }
    }
}

/// `Velocity` で、`Transform` の位置を動かす。
pub fn velocity_system(time: Res<Time>, mut query: Query<(&mut Velocity, &mut Transform)>) {
    for (mut velocity, mut transform) in &mut query {
        transform.translation += velocity.step(time.delta_secs()).extend(0.0);
    }
}

/// `Scale` で、寿命の割合に合わせて大きさを変える。
pub fn scale_system(mut query: Query<(&Scale, &Lifetime, &mut Transform)>) {
    for (scale, lifetime, mut transform) in &mut query {
        transform.scale = scale.at(lifetime.fraction()).extend(1.0);
    }
}

/// `Fade` で、寿命の割合に合わせて、スプライトと文字(UI)の不透明度を下げる。
pub fn fade_system(
    mut sprites: Query<(&Fade, &Lifetime, &mut Sprite)>,
    mut texts: Query<(&Fade, &Lifetime, &mut TextColor)>,
) {
    for (fade, lifetime, mut sprite) in &mut sprites {
        sprite.color = sprite.color.with_alpha(fade.alpha_at(lifetime.fraction()));
    }
    for (fade, lifetime, mut color) in &mut texts {
        color.0 = color.0.with_alpha(fade.alpha_at(lifetime.fraction()));
    }
}

/// `Lifetime` を進め、終わった Entity(と、その子)を消す。
pub fn lifetime_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Lifetime)>,
) {
    for (entity, mut lifetime) in &mut query {
        lifetime.tick(time.delta());
        if lifetime.finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// `Trauma` を減らし、強さに応じてカメラを揺らす。揺れの大きさは強さの2乗に比例する。
/// カメラを揺らすので、盤面・ミノ・演出が一緒に揺れる(UI は揺れない)。
pub fn trauma_system(time: Res<Time>, mut query: Query<(&mut Trauma, &mut Transform)>) {
    for (mut trauma, mut transform) in &mut query {
        if trauma.value() > 0.0 {
            trauma.decay(TRAUMA_DECAY * time.delta_secs());
        }
        let strength = trauma.value().powi(2) * SHAKE_OFFSET;
        let t = time.elapsed_secs();
        let offset = Vec2::new(
            ((t * SHAKE_SPEED.x).sin() + (t * SHAKE_SPEED.x * 0.37 + 1.0).sin()) / 2.0,
            ((t * SHAKE_SPEED.y).sin() + (t * SHAKE_SPEED.y * 0.41 + 2.0).sin()) / 2.0,
        ) * strength;
        if transform.translation.truncate() != offset {
            transform.translation.x = offset.x;
            transform.translation.y = offset.y;
        }
    }
}
