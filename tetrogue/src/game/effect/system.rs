//! 演出部品の毎フレームの更新(移動、ポップ拡大、フェード、揺れ/押し込み合成、ヒットフラッシュ、残像バー、寿命)。
use crate::game::effect::component::{
    AttackImpact, DamageImpact, Drift, FadeOut, HealthTrail, HitFlash, Kick, Lifetime, Origin,
    PopScale, Projectile, Shake,
};
use crate::game::enemy::component::{Enemy, Health};
use crate::game::shared::ui::component::Gauge;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

type ProjectileItem<'a> = (
    Entity,
    &'a mut Projectile,
    &'a mut Transform,
    Has<DamageImpact>,
    Has<AttackImpact>,
);

type MotionFilter = Or<(With<Shake>, With<Kick>)>;

type MotionTarget<'a> = (
    Entity,
    &'a Origin,
    Option<&'a mut Shake>,
    Option<&'a mut Kick>,
    &'a mut Transform,
);

/// 弾(`Projectile`)のタイマーと位置・向きを進める。着弾処理を持たない装飾弾は完了時に消す。
pub fn projectile_system(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<ProjectileItem>,
) {
    let delta = time.delta();
    for (entity, mut projectile, mut transform, has_damage, has_attack) in &mut projectiles {
        projectile.tick(delta);
        transform.translation = projectile.position();
        transform.rotation = Quat::from_rotation_z(projectile.angle());
        if projectile.finished() && !has_damage && !has_attack {
            commands.entity(entity).despawn();
        }
    }
}

/// 速度・重力・回転(`Drift`)で位置と角度を進める。
pub fn drift_system(time: Res<Time>, mut items: Query<(&mut Transform, &mut Drift)>) {
    let dt = time.delta_secs();
    for (mut transform, mut drift) in &mut items {
        let (delta_pos, delta_rot) = drift.step(dt);
        transform.translation += delta_pos.extend(0.0);
        if delta_rot != 0.0 {
            transform.rotate_z(delta_rot);
        }
    }
}

/// 寿命(`Lifetime`)に合わせて `PopScale` の拡大率を反映する。
pub fn pop_scale_system(mut items: Query<(&Lifetime, &PopScale, &mut Transform)>) {
    for (lifetime, pop, mut transform) in &mut items {
        let scale = pop.scale_at(lifetime.fraction());
        transform.scale = Vec3::splat(scale);
    }
}

/// 寿命(`Lifetime`)に合わせて `FadeOut` の不透明度を反映する。文字は影(`Text2dShadow`)も一緒に薄くし、影だけ残らないようにする。
pub fn fade_system(
    mut sprites: Query<(&Lifetime, &FadeOut, &mut Sprite)>,
    mut texts: Query<(
        &Lifetime,
        &FadeOut,
        &mut TextColor,
        Option<&mut Text2dShadow>,
    )>,
) {
    for (lifetime, fade, mut sprite) in &mut sprites {
        sprite.color = sprite.color.with_alpha(fade.alpha_at(lifetime.fraction()));
    }
    for (lifetime, fade, mut color, shadow) in &mut texts {
        let alpha = fade.alpha_at(lifetime.fraction());
        color.0 = color.0.with_alpha(alpha);
        if let Some(mut shadow) = shadow {
            shadow.color = shadow.color.with_alpha(alpha * 0.85);
        }
    }
}

/// `Origin` を基準に `Shake` と `Kick` のオフセットを合算して `Transform` に反映する。
/// 終わった部品は外し、両方なくなったら元の座標へ完全に戻して `Origin` も外す。
pub fn motion_system(
    mut commands: Commands,
    time: Res<Time>,
    mut targets: Query<MotionTarget, MotionFilter>,
) {
    let delta = time.delta();
    for (entity, origin, shake, kick, mut transform) in &mut targets {
        let mut total_offset = Vec2::ZERO;
        let mut active_shake = false;
        if let Some(mut shake) = shake {
            shake.tick(delta);
            if shake.finished() {
                commands.entity(entity).remove::<Shake>();
            } else {
                total_offset += shake.offset();
                active_shake = true;
            }
        }
        let mut active_kick = false;
        if let Some(mut kick) = kick {
            kick.tick(delta);
            if kick.finished() {
                commands.entity(entity).remove::<Kick>();
            } else {
                total_offset += kick.offset();
                active_kick = true;
            }
        }
        if active_shake || active_kick {
            transform.translation = origin.translation() + total_offset.extend(0.0);
        } else {
            transform.translation = origin.translation();
            commands.entity(entity).remove::<Origin>();
        }
    }
}

/// `HitFlash` の色遷移を進め、終わったら元の色へ戻して外す。
pub fn hit_flash_system(
    mut commands: Commands,
    time: Res<Time>,
    mut targets: Query<(Entity, &mut HitFlash, &mut Sprite)>,
) {
    let delta = time.delta();
    for (entity, mut flash, mut sprite) in &mut targets {
        flash.tick(delta);
        if flash.finished() {
            sprite.color = flash.base();
            commands.entity(entity).remove::<HitFlash>();
        } else {
            sprite.color = flash.color();
        }
    }
}

/// 敵 HP バーの白残像(`HealthTrail`)を現在の `Health::fraction()` へ遅れて追従させる。
pub fn health_trail_system(
    time: Res<Time>,
    health: Single<&Health, With<Enemy>>,
    trail: Single<(&mut HealthTrail, &mut Gauge)>,
) {
    let (mut trail, mut gauge) = trail.into_inner();
    let fraction = trail.sync(health.fraction(), time.delta());
    let next = gauge.with_fraction(fraction);
    gauge.set_if_neq(next);
}

/// 寿命(`Lifetime`)を進め、満了した演出 Entity を消す。
pub fn lifetime_system(
    mut commands: Commands,
    time: Res<Time>,
    mut items: Query<(Entity, &mut Lifetime)>,
) {
    let delta = time.delta();
    for (entity, mut lifetime) in &mut items {
        lifetime.tick(delta);
        if lifetime.finished() {
            commands.entity(entity).despawn();
        }
    }
}
