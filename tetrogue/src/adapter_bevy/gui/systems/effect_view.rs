use super::result_view::{
    perfect_clear_particles, spawn_perfect_clear_text, spawn_result_texts, spin_effects,
};
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::models::{GuiHold, GuiLocked, GuiMino};
use crate::adapter_bevy::gui::view::{
    ActiveRoot, ActiveSlide, BoardRoot, BoardShake, CELL, CLEAR_TEXT_SPACING, ClearText, Effect,
    EffectKind, PARTICLE_SIZE, PARTICLES_ALIVE_MAX, PerfectClearText, ResultText, TEXT_RASTER,
    TEXT_SHADOW_ALPHA, cell_center, clear_bar_color, clear_label, clear_label_font,
    clear_label_point, clear_text_color, clear_text_style, effect_look, effect_seconds, is_slide,
    layer, letter_spacing, line_height, lock_flash_cells, lock_flash_color, particle_color,
    particle_launch, particles_per_row, retarget_slide, row_bar, shake_offset, slide_delta,
    slide_offset, spin_center, spin_label, streak_color, streak_rects, text_font, text_shadow,
    text_transform,
};
use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

/// 演出の Sprite を作る。見え方は `effect_animate_system` が毎更新で決める。
pub(super) fn effect(
    kind: EffectKind,
    color: Color,
    center: Vec2,
    size: Vec2,
    z: f32,
    parent: Entity,
) -> impl Bundle {
    (
        Effect {
            kind,
            age: 0.0,
            color,
            origin: center,
        },
        Sprite::from_color(color.with_alpha(0.0), size),
        Transform::from_translation(center.extend(z)),
        ChildOf(parent),
    )
}

/// 操作中のミノの滑りを進める。左右移動と落下だけを滑らせ、出現、ホールド、回転、固定では、すぐ正しい位置に置く。
/// 固定したかは `GuiLocked` の通知、ホールドしたかは `GuiHold` の変化で判別する。
/// 滑りの割合は 0〜1 に収めるので、フレームが長く空いても行き過ぎない。
pub fn slide_view_system(
    time: Res<Time>,
    mut locks: MessageReader<GuiLocked>,
    game: Single<(Ref<GuiMino>, Ref<GuiHold>)>,
    mut root: Single<(&mut ActiveSlide, &mut Transform), With<ActiveRoot>>,
) {
    let locked = locks.read().count() > 0;
    let (mino, hold) = &*game;
    let (slide, transform) = &mut *root;
    slide.age += time.delta_secs();
    if mino.is_changed() {
        let current = slide_offset(slide.start, slide.age);
        slide.start = match slide.last {
            Some(last) if !locked && !hold.is_changed() && is_slide(&last, &mino.0) => {
                retarget_slide(current, slide_delta(last.index, mino.index))
            }
            _ => Vec2::ZERO,
        };
        slide.age = 0.0;
        slide.last = Some(mino.0);
    }
    transform.translation = slide_offset(slide.start, slide.age).extend(0.0);
}

/// 固定の通知を受けて、演出を作る。ハードドロップの光の筋と揺れ、固定したマスの光、消える行の光と粒と文字、
/// T-Spin の光と粒と文字、BACK-TO-BACK の文字、Perfect Clear の粒と文字。
/// 判定と加点は通知の `result` を使い、ゲームの状態は読まない。
/// 続けて起きたときは、前の文字(SINGLE など、T-SPIN、BACK-TO-BACK、PERFECT CLEAR)を新しい文字に置き換える。
pub fn lock_effect_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    mut locks: MessageReader<GuiLocked>,
    root: Single<(Entity, &mut BoardShake), With<BoardRoot>>,
    particles: Query<&Effect>,
    old_texts: Query<Entity, Or<(With<ClearText>, With<ResultText>)>>,
    old_perfect_clears: Query<Entity, With<PerfectClearText>>,
) {
    let (root, mut shake) = root.into_inner();
    let mut alive = particles
        .iter()
        .filter(|effect| matches!(effect.kind, EffectKind::Particle { .. }))
        .count();
    let mut label = None;
    let mut perfect_clear = false;
    for lock in locks.read() {
        if lock.hard_drop {
            shake.age = 0.0;
            for (center, size) in streak_rects(&config, &lock.from.0, &lock.landed.0) {
                commands.spawn(effect(
                    EffectKind::Streak,
                    streak_color(),
                    center,
                    size,
                    layer::STREAK,
                    root,
                ));
            }
        }
        for index in lock_flash_cells(&lock.cells, &lock.rows) {
            if let Some(center) = cell_center(&config, index) {
                commands.spawn(effect(
                    EffectKind::LockFlash,
                    lock_flash_color(),
                    center,
                    Vec2::splat(CELL),
                    layer::LOCK_FLASH,
                    root,
                ));
            }
        }
        let per_row = particles_per_row(lock.rows.len());
        for &row in &lock.rows {
            let Some((center, size)) = row_bar(&config, row) else {
                continue;
            };
            commands.spawn(effect(
                EffectKind::ClearBar,
                clear_bar_color(),
                center,
                size,
                layer::CLEAR_BAR,
                root,
            ));
            for n in 0..per_row.min(PARTICLES_ALIVE_MAX.saturating_sub(alive)) {
                let (x, velocity) = particle_launch(row, n, size.x);
                commands.spawn(effect(
                    EffectKind::Particle { velocity },
                    particle_color(),
                    center + Vec2::new(x, 0.0),
                    Vec2::splat(PARTICLE_SIZE),
                    layer::PARTICLE,
                    root,
                ));
                alive += 1;
            }
        }
        if lock.result.spin != TSpin::None
            && let Some(center) = spin_center(&config, &lock.landed.0)
        {
            spin_effects(&mut commands, root, center, lock.result.spin, &mut alive);
        }
        if lock.result.perfect_clear {
            perfect_clear_particles(&mut commands, &config, root, &mut alive);
            perfect_clear = true;
        }
        if clear_label(lock.result.lines).is_some() || spin_label(lock.result.spin).is_some() {
            label = Some(lock.result);
        }
    }
    if perfect_clear {
        old_perfect_clears
            .iter()
            .for_each(|entity| commands.entity(entity).despawn());
        spawn_perfect_clear_text(&mut commands);
    }
    // 続けて起きたときは、前の文字を新しい文字に置き換える。
    if let Some(result) = label {
        let lines = result.lines;
        old_texts
            .iter()
            .for_each(|entity| commands.entity(entity).despawn());
        spawn_result_texts(&mut commands, &config, &result);
        if clear_label(lines).is_some() {
            commands.spawn((
                ClearText { age: 0.0, lines },
                Text2d::new(clear_label(lines).unwrap_or_default()),
                text_font(clear_label_font(lines)),
                line_height(),
                letter_spacing(CLEAR_TEXT_SPACING),
                TextColor(clear_text_color(lines).with_alpha(0.0)),
                text_shadow(),
                Anchor::CENTER_RIGHT,
                text_transform(clear_label_point(&config)),
            ));
        }
    }
}

/// ハードドロップで、盤面を下へ揺らして戻す。終わったら元の位置にそろえる。
pub fn board_shake_system(
    time: Res<Time>,
    mut root: Single<(&mut BoardShake, &mut Transform), With<BoardRoot>>,
) {
    let (shake, transform) = &mut *root;
    shake.age += time.delta_secs();
    transform.translation = shake_offset(shake.age).extend(0.0);
}

/// 演出の Sprite を進め、終わったものを消す。
pub fn effect_animate_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Effect, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut effect, mut sprite, mut transform) in &mut query {
        effect.age += time.delta_secs();
        if effect.age >= effect_seconds(effect.kind) {
            commands.entity(entity).despawn();
            continue;
        }
        let look = effect_look(effect.kind, effect.age);
        sprite.color = effect.color.with_alpha(look.alpha);
        transform.translation = (effect.origin + look.offset).extend(transform.translation.z);
        transform.scale = look.scale.extend(1.0);
    }
}

/// 消去の文字を、出るときは素早く、消えるときはなめらかに動かし、終わったら消す。
pub fn clear_text_animate_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut ClearText,
        &mut TextColor,
        &mut Text2dShadow,
        &mut Transform,
    )>,
) {
    for (entity, mut text, mut color, mut shadow, mut transform) in &mut query {
        text.age += time.delta_secs();
        let Some((scale, alpha)) = clear_text_style(text.age) else {
            commands.entity(entity).despawn();
            continue;
        };
        color.0 = clear_text_color(text.lines).with_alpha(alpha);
        shadow.color = shadow.color.with_alpha(alpha * TEXT_SHADOW_ALPHA);
        transform.scale = Vec3::new(scale / TEXT_RASTER, scale / TEXT_RASTER, 1.0);
    }
}
