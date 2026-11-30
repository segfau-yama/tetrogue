//! T-Spin、REN、Perfect Clear の演出。固定の通知 `GuiLocked` の結果を使い、判定や加点は繰り返さない。
use super::effect_view::effect;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::core::models::score::LockScore;
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::models::GuiLocked;
use crate::adapter_bevy::gui::view::{
    BACK_TO_BACK_FONT, BACK_TO_BACK_LABEL, BACK_TO_BACK_SPACING, BackToBackText, CELL, EffectKind,
    PARTICLE_SIZE, PARTICLES_ALIVE_MAX, PERFECT_CLEAR_FONT, PERFECT_CLEAR_PARTICLES,
    PERFECT_CLEAR_SPACING, PerfectClearText, REN_SPACING, RenText, ResultRow, ResultText,
    SPIN_TEXT_FONT, SPIN_TEXT_SPACING, SpinText, TEXT_RASTER, TEXT_SHADOW_ALPHA,
    back_to_back_color, clear_text_style, layer, letter_spacing, line_height, mino_color,
    perfect_clear_color, perfect_clear_particle_launch, perfect_clear_point, perfect_clear_style,
    ren_color, ren_fade_alpha, ren_font, ren_label, ren_pulse_scale, result_point, spin_color,
    spin_frame_bars, spin_label, spin_particle_count, spin_particle_launch, spin_strength,
    text_font, text_shadow, text_transform,
};
use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};
use bevy::text::{Justify, LetterSpacing, TextLayout};

/// T-Spin の演出。T の中心 `center` から、枠と中心の光が広がり、粒が飛ぶ。Mini は控えめ。
/// 粒は、画面に同時にある数 `alive` が `PARTICLES_ALIVE_MAX` を超えないように出し、出した数を `alive` に足す。
pub(super) fn spin_effects(
    commands: &mut Commands,
    root: Entity,
    center: Vec2,
    spin: TSpin,
    alive: &mut usize,
) {
    let strength = spin_strength(spin);
    let color = mino_color(MinoKind::T);
    commands.spawn(effect(
        EffectKind::SpinGlow { strength },
        color,
        center,
        Vec2::splat(CELL),
        layer::SPIN_LIGHT,
        root,
    ));
    // 枠は通常の T-Spin だけ。Mini は中心の光と少しの粒だけ。
    if spin == TSpin::Full {
        for (origin, size, direction) in spin_frame_bars(center) {
            commands.spawn(effect(
                EffectKind::SpinFrame {
                    direction,
                    strength,
                },
                color,
                origin,
                size,
                layer::SPIN_LIGHT,
                root,
            ));
        }
    }
    let count = spin_particle_count(spin);
    for n in 0..count.min(PARTICLES_ALIVE_MAX.saturating_sub(*alive)) {
        commands.spawn(effect(
            EffectKind::Particle {
                velocity: spin_particle_launch(n, count),
            },
            color,
            center,
            Vec2::splat(PARTICLE_SIZE),
            layer::PARTICLE,
            root,
        ));
        *alive += 1;
    }
}

/// Perfect Clear の粒。盤面の中央付近から飛ぶ。`alive` の扱いは `spin_effects` と同じ。
pub(super) fn perfect_clear_particles(
    commands: &mut Commands,
    config: &BoardConfig,
    root: Entity,
    alive: &mut usize,
) {
    let width = config.width as f32 * CELL;
    for n in 0..PERFECT_CLEAR_PARTICLES.min(PARTICLES_ALIVE_MAX.saturating_sub(*alive)) {
        let (offset, velocity) = perfect_clear_particle_launch(n, width);
        commands.spawn(effect(
            EffectKind::Particle { velocity },
            perfect_clear_color(),
            perfect_clear_point() + offset,
            Vec2::splat(PARTICLE_SIZE),
            layer::PARTICLE,
            root,
        ));
        *alive += 1;
    }
}

/// 消去の文字のうち、T-SPIN と BACK-TO-BACK を作る。SINGLE〜QUAD は `lock_effect_system` が作る。
pub(super) fn spawn_result_texts(
    commands: &mut Commands,
    config: &BoardConfig,
    result: &LockScore,
) {
    if let Some(label) = spin_label(result.spin) {
        commands.spawn((
            SpinText,
            ResultText {
                age: 0.0,
                color: spin_color(),
            },
            Text2d::new(label),
            text_font(SPIN_TEXT_FONT),
            line_height(),
            letter_spacing(SPIN_TEXT_SPACING),
            TextColor(spin_color().with_alpha(0.0)),
            text_shadow(),
            Anchor::CENTER_RIGHT,
            text_transform(result_point(config, ResultRow::Spin)),
        ));
    }
    if result.back_to_back {
        commands.spawn((
            BackToBackText,
            ResultText {
                age: 0.0,
                color: back_to_back_color(),
            },
            Text2d::new(BACK_TO_BACK_LABEL),
            text_font(BACK_TO_BACK_FONT),
            line_height(),
            letter_spacing(BACK_TO_BACK_SPACING),
            TextColor(back_to_back_color().with_alpha(0.0)),
            text_shadow(),
            Anchor::CENTER_RIGHT,
            text_transform(result_point(config, ResultRow::BackToBack)),
        ));
    }
}

/// PERFECT CLEAR の文字を、盤面の中央に 2 行で作る。
pub(super) fn spawn_perfect_clear_text(commands: &mut Commands) {
    commands.spawn((
        PerfectClearText { age: 0.0 },
        Text2d::new("PERFECT\nCLEAR"),
        TextLayout::justify(Justify::Center),
        text_font(PERFECT_CLEAR_FONT),
        line_height(),
        letter_spacing(PERFECT_CLEAR_SPACING),
        TextColor(perfect_clear_color().with_alpha(0.0)),
        text_shadow(),
        Anchor::CENTER,
        text_transform(perfect_clear_point()),
    ));
}

/// T-SPIN と BACK-TO-BACK の文字を、出るときは素早く、消えるときはなめらかに動かし、終わったら消す。
pub fn result_text_animate_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut ResultText,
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
        color.0 = text.color.with_alpha(alpha);
        shadow.color = shadow.color.with_alpha(alpha * TEXT_SHADOW_ALPHA);
        transform.scale = Vec3::new(scale / TEXT_RASTER, scale / TEXT_RASTER, 1.0);
    }
}

/// PERFECT CLEAR の文字を進め、終わったら消す。出たあとはすぐ薄くなる。
pub fn perfect_clear_animate_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut PerfectClearText,
        &mut TextColor,
        &mut Text2dShadow,
        &mut Transform,
    )>,
) {
    for (entity, mut text, mut color, mut shadow, mut transform) in &mut query {
        text.age += time.delta_secs();
        let Some((scale, alpha)) = perfect_clear_style(text.age) else {
            commands.entity(entity).despawn();
            continue;
        };
        color.0 = perfect_clear_color().with_alpha(alpha);
        shadow.color = shadow.color.with_alpha(alpha * TEXT_SHADOW_ALPHA);
        transform.scale = Vec3::new(scale / TEXT_RASTER, scale / TEXT_RASTER, 1.0);
    }
}

/// REN の文字。固定の通知の最後の結果で、出す・更新する・消し始めるを決め、毎更新で動かす。
/// 1 REN 以上の間は出したままにし、増えるたびに短く強調する。途切れたら(消去のない固定)なめらかに消す。
/// 1 回の更新に複数の固定があっても、最後の結果だけで決める。
pub fn ren_view_system(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<BoardConfig>,
    mut locks: MessageReader<GuiLocked>,
    mut query: Query<(
        Entity,
        &mut RenText,
        &mut Text2d,
        &mut TextFont,
        &mut LetterSpacing,
        &mut TextColor,
        &mut Text2dShadow,
        &mut Transform,
    )>,
) {
    // 1 REN 以上が続いているなら `Some(REN)`、途切れたなら `None`。通知がなければ変えない。
    let latest = locks
        .read()
        .last()
        .map(|lock| (lock.result.lines > 0 && lock.result.ren >= 1).then_some(lock.result.ren));
    let mut live = false;
    for (
        entity,
        mut text,
        mut label,
        mut font,
        mut spacing,
        mut color,
        mut shadow,
        mut transform,
    ) in &mut query
    {
        match latest {
            Some(Some(ren)) if text.fade.is_none() => {
                live = true;
                if text.ren != ren {
                    text.ren = ren;
                    text.age = 0.0;
                    label.0 = ren_label(ren);
                    *font = text_font(ren_font(ren));
                    *spacing = letter_spacing(REN_SPACING);
                }
            }
            // 途切れたあとに、また 1 REN 以上になった。古い文字を消して、新しく作る。
            Some(Some(_)) => {
                commands.entity(entity).despawn();
                continue;
            }
            Some(None) if text.fade.is_none() => text.fade = Some(0.0),
            _ => {}
        }
        text.age += time.delta_secs();
        let alpha = match text.fade {
            None => 1.0,
            Some(fade) => {
                let fade = fade + time.delta_secs();
                text.fade = Some(fade);
                match ren_fade_alpha(fade) {
                    Some(alpha) => alpha,
                    None => {
                        commands.entity(entity).despawn();
                        continue;
                    }
                }
            }
        };
        color.0 = ren_color(text.ren).with_alpha(alpha);
        shadow.color = shadow.color.with_alpha(alpha * TEXT_SHADOW_ALPHA);
        let scale = ren_pulse_scale(text.age) / TEXT_RASTER;
        transform.scale = Vec3::new(scale, scale, 1.0);
    }
    if let Some(Some(ren)) = latest
        && !live
    {
        commands.spawn((
            RenText {
                ren,
                age: 0.0,
                fade: None,
            },
            Text2d::new(ren_label(ren)),
            text_font(ren_font(ren)),
            line_height(),
            letter_spacing(REN_SPACING),
            TextColor(ren_color(ren)),
            text_shadow(),
            Anchor::CENTER_RIGHT,
            text_transform(result_point(&config, ResultRow::Ren)).with_scale(Vec3::new(
                ren_pulse_scale(0.0) / TEXT_RASTER,
                ren_pulse_scale(0.0) / TEXT_RASTER,
                1.0,
            )),
        ));
    }
}
