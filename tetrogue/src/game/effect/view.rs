//! Message を読んで演出 Entity を生成する system 群と、弾の着弾時に火花・ダメージ数値・撃破演出を出す system 群。
use crate::game::board::component::{Colored, Display, Field, Textures};
use crate::game::core::models::mino::Index;
use crate::game::effect::component::{
    AttackImpact, Callout, DamageImpact, DamageNumber, DefeatBanner, Drift, FadeOut, HealthTrail,
    HitFlash, Kick, Lifetime, Origin, Particle, PopScale, Projectile, Shake,
};
use crate::game::enemy::component::{Enemy, EnemyFigure, Health};
use crate::game::enemy::view::{
    BAR_SIZE, BOSS_FIGURE_COLOR, FIGURE_COLOR, FIGURE_SIZE, FIGURE_Y, HEALTH_BAR_Y,
};
use crate::game::shared::component::{BoardSize, Player};
use crate::game::shared::layout::{
    BOARD_CENTER, CELL, ENEMY_PANEL, NORMAL_COLOR, Z_ACTIVE, Z_EFFECT, Z_EFFECT_TEXT, Z_GHOST,
    Z_GRID, Z_PANEL, board_size, cell_center, incoming_gauge, text_font,
};
use crate::game::shared::message::{Attacked, Damaged, HardDropped, LinesRisen, Locked};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Gauge;
use bevy::prelude::*;
use rand::Rng;
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::time::Duration;

/// 白残像バー、相殺、攻撃弾、せり上がりフラッシュ、撃破バナーの色。
const TRAIL_COLOR: Color = Color::srgba(0.95, 0.92, 0.85, 0.9);
const OFFSET_COLOR: Color = Color::srgb(0.4, 0.92, 1.0);
const ATTACK_BOLT_COLOR: Color = Color::srgb(1.0, 0.34, 0.24);
const RISE_FLASH_COLOR: Color = Color::srgba(0.92, 0.2, 0.18, 0.55);
const ROW_FLASH_COLOR: Color = Color::srgba(1.0, 0.97, 0.85, 0.88);
const VICTORY_COLOR: Color = Color::srgb(1.0, 0.88, 0.32);
const BOSS_VICTORY_COLOR: Color = Color::srgb(1.0, 0.48, 0.32);
const B2B_COLOR: Color = Color::srgb(1.0, 0.82, 0.32);
const PC_COLOR: Color = Color::srgb(1.0, 0.92, 0.36);

type FigureRef<'a> = (
    Entity,
    &'a Transform,
    &'a Sprite,
    Option<&'a Origin>,
    Option<&'a HitFlash>,
);

type FigureMut<'a> = (
    Entity,
    &'a Transform,
    &'a Sprite,
    &'a mut Visibility,
    Option<&'a Origin>,
    Option<&'a HitFlash>,
);

/// 敵 Entity が作られたとき、HP バーの背後に白い残像バー(`HealthTrail`)を子として足す。
pub fn health_trail_setup_system(mut commands: Commands, enemies: Query<Entity, Added<Enemy>>) {
    for enemy in &enemies {
        commands.entity(enemy).with_child((
            HealthTrail::new(),
            Gauge::new(BAR_SIZE).with_fraction(1.0),
            Sprite::from_color(TRAIL_COLOR, BAR_SIZE),
            Transform::from_xyz(0.0, HEALTH_BAR_Y, Z_GRID - Z_PANEL + 0.5),
        ));
    }
}

/// ハードドロップ(`HardDropped`)で、列ごとの淡い縦トレイルと、盤面の軽い下バウンス(`Kick`)を出す。
pub fn hard_drop_effect_system(
    mut commands: Commands,
    mut dropped: MessageReader<HardDropped>,
    board: Single<&BoardSize, With<Player>>,
    colored: Single<Has<Colored>, With<Player>>,
    field: Single<(Entity, &Transform, Option<&Origin>), With<Field>>,
) {
    let events: Vec<HardDropped> = dropped.read().copied().collect();
    if events.is_empty() {
        return;
    }
    let board = *board;
    let hidden = board.hidden_rows() as i32;
    let (field_entity, field_transform, origin) = *field;
    if origin.is_none() {
        commands
            .entity(field_entity)
            .insert(Origin::new(field_transform.translation));
    }
    commands
        .entity(field_entity)
        .insert(Kick::new(Vec2::new(0.0, -7.0), Duration::from_millis(100)));

    for event in events {
        let base_color = Display::of(event.after.kind(), *colored).color();
        let mut columns: BTreeMap<i32, (i32, i32)> = BTreeMap::new();
        for (start, end) in event.before.cells().into_iter().zip(event.after.cells()) {
            let top = start.i.max(hidden);
            let bottom = end.i;
            if bottom <= top {
                continue;
            }
            columns
                .entry(end.j)
                .and_modify(|(min_top, max_bottom)| {
                    *min_top = (*min_top).min(top);
                    *max_bottom = (*max_bottom).max(bottom);
                })
                .or_insert((top, bottom));
        }
        for (col, (top, bottom)) in columns {
            let rows = (bottom - top + 1) as f32;
            let top_pos = cell_center(board, Index { i: top, j: col });
            let bottom_pos = cell_center(board, Index { i: bottom, j: col });
            let center = Vec2::new(top_pos.x, (top_pos.y + bottom_pos.y) / 2.0);
            let trail_color = base_color.with_alpha(0.22);
            commands.spawn((
                Sprite::from_color(trail_color, Vec2::new(CELL * 0.88, rows * CELL)),
                Transform::from_translation(center.extend(Z_GHOST - 0.5)),
                Lifetime::new(Duration::from_millis(140)),
                FadeOut::new(0.22, 0.0),
                DespawnOnExit(AppState::Battle),
            ));
        }
    }
}

/// 固定(`Locked`)で、ライン消去の行フラッシュ・ブロック破片・技名/コンボのポップ表示を出す。
pub fn clear_effect_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    board: Single<&BoardSize, With<Player>>,
    colored: Single<Has<Colored>, With<Player>>,
    textures: Res<Textures>,
    old_callouts: Query<Entity, With<Callout>>,
) {
    let events: Vec<Locked> = locked.read().cloned().collect();
    if events.is_empty() {
        return;
    }
    let board = *board;
    let area = board_size(board);
    let hidden = board.hidden_rows();
    let mut rng = rand::rng();

    for event in events {
        let block_color = Display::of(event.mino.kind(), *colored).color();
        for &row in &event.rows {
            if row < hidden {
                continue;
            }
            let y = cell_center(
                board,
                Index {
                    i: row as i32,
                    j: 0,
                },
            )
            .y;
            commands.spawn((
                Sprite::from_color(ROW_FLASH_COLOR, Vec2::new(area.x, CELL)),
                Transform::from_xyz(BOARD_CENTER.x, y, Z_ACTIVE + 0.5),
                Lifetime::new(Duration::from_millis(180)),
                PopScale::new(1.0, 1.06, 0.92, 0.25),
                FadeOut::new(0.88, 0.0),
                DespawnOnExit(AppState::Battle),
            ));
            for col in 0..board.width() {
                let cell_pos = cell_center(
                    board,
                    Index {
                        i: row as i32,
                        j: col as i32,
                    },
                );
                let vx = rng.random_range(-190.0..190.0);
                let vy = rng.random_range(60.0..280.0);
                let spin = rng.random_range(-9.0..9.0);
                let shard_size = rng.random_range(12.0..20.0);
                commands.spawn((
                    Particle,
                    Sprite {
                        image: textures.block().clone(),
                        color: block_color.mix(&Color::WHITE, 0.28),
                        custom_size: Some(Vec2::splat(shard_size)),
                        ..default()
                    },
                    Transform::from_translation(cell_pos.extend(Z_EFFECT)),
                    Drift::new(Vec2::new(vx, vy), 680.0, spin),
                    Lifetime::new(Duration::from_millis(380)),
                    FadeOut::new(0.95, 0.35),
                    DespawnOnExit(AppState::Battle),
                ));
            }
        }

        let move_label = Callout::move_label(event.mino.kind(), event.result);
        if move_label.is_none() && !event.result.perfect_clear {
            continue;
        }
        for old in &old_callouts {
            commands.entity(old).despawn();
        }
        if event.result.back_to_back {
            commands.spawn(Callout::bundle(
                "BACK-TO-BACK",
                26.0,
                B2B_COLOR,
                Vec2::new(BOARD_CENTER.x, BOARD_CENTER.y + 235.0),
                Duration::from_millis(900),
            ));
        }
        if let Some(label) = move_label {
            let font_size = if event.result.spin || event.result.lines >= 4 {
                44.0
            } else {
                36.0
            };
            commands.spawn(Callout::bundle(
                label,
                font_size,
                Callout::move_color(event.result),
                Vec2::new(BOARD_CENTER.x, BOARD_CENTER.y + 180.0),
                Duration::from_millis(850),
            ));
        }
        if event.result.ren > 0 {
            let ren = event.result.ren;
            commands.spawn(Callout::bundle(
                format!("{ren} REN"),
                32.0 + (ren.min(8) as f32) * 2.0,
                Callout::ren_color(ren),
                Vec2::new(BOARD_CENTER.x, BOARD_CENTER.y + 125.0),
                Duration::from_millis(850),
            ));
        }
        if event.result.perfect_clear {
            commands.spawn(Callout::bundle(
                "PERFECT CLEAR!",
                50.0,
                PC_COLOR,
                Vec2::new(BOARD_CENTER.x, BOARD_CENTER.y + 40.0),
                Duration::from_millis(1150),
            ));
            for i in 0..24 {
                let angle = (i as f32 / 24.0) * TAU + rng.random_range(-0.1..0.1);
                let speed = rng.random_range(180.0..420.0);
                commands.spawn(Particle::spark(
                    Vec3::new(BOARD_CENTER.x, BOARD_CENTER.y + 40.0, Z_EFFECT),
                    Vec2::splat(rng.random_range(10.0..18.0)),
                    PC_COLOR,
                    angle,
                    speed,
                    220.0,
                    Duration::from_millis(550),
                ));
            }
        }
    }
}

/// ダメージ・相殺(`Damaged`)で、相殺の火花/ポップアップと、盤面→敵への攻撃弾(非消去トドメは即着弾弾)を出す。
pub fn damage_effect_system(
    mut commands: Commands,
    mut damaged: MessageReader<Damaged>,
    mut locked: MessageReader<Locked>,
    board: Single<&BoardSize, With<Player>>,
    health: Single<&Health, With<Enemy>>,
) {
    // 両方の MessageReader を必ず全件消費する(読み残し防止)。
    let locked_events: Vec<Locked> = locked.read().cloned().collect();
    let damage_events: Vec<Damaged> = damaged.read().copied().collect();
    if damage_events.is_empty() {
        return;
    }
    let board = *board;
    let hidden = board.hidden_rows();
    let had_clear = locked_events.iter().any(|l| l.result.points > 0);
    let visible_row_ys: Vec<f32> = locked_events
        .iter()
        .flat_map(|l| l.rows.iter().copied())
        .filter(|&row| row >= hidden)
        .map(|row| {
            cell_center(
                board,
                Index {
                    i: row as i32,
                    j: 0,
                },
            )
            .y
        })
        .collect();
    let origin_y = if visible_row_ys.is_empty() {
        BOARD_CENTER.y
    } else {
        visible_row_ys.iter().sum::<f32>() / visible_row_ys.len() as f32
    };
    let mut rng = rand::rng();
    let (gauge_center, _) = incoming_gauge(board);
    let enemy_center = ENEMY_PANEL.0 + Vec2::new(0.0, FIGURE_Y);
    let area = board_size(board);
    let start = Vec2::new(BOARD_CENTER.x + area.x * 0.35, origin_y);
    let lethal = health.is_dead();

    let mut total_damage: u64 = 0;
    let mut total_offset: u32 = 0;
    for event in damage_events {
        total_damage = total_damage.saturating_add(event.damage);
        total_offset = total_offset.saturating_add(event.offset_lines);
    }

    if total_offset > 0 {
        let spark_count = (6 + total_offset.min(6) * 2) as usize;
        for _ in 0..spark_count {
            let angle = rng.random_range(0.0..TAU);
            let speed = rng.random_range(120.0..340.0);
            commands.spawn(Particle::spark(
                gauge_center.extend(Z_EFFECT),
                Vec2::new(14.0, 8.0),
                OFFSET_COLOR,
                angle,
                speed,
                260.0,
                Duration::from_millis(320),
            ));
        }
        commands.spawn((
            Text2d::new(format!("相殺 -{total_offset}")),
            text_font(30.0),
            TextColor(OFFSET_COLOR),
            Transform::from_translation(
                (gauge_center + Vec2::new(40.0, 30.0)).extend(Z_EFFECT_TEXT),
            ),
            Drift::new(Vec2::new(0.0, 55.0), 0.0, 0.0),
            Lifetime::new(Duration::from_millis(700)),
            PopScale::new(0.6, 1.3, 1.0, 0.2),
            FadeOut::new(1.0, 0.45),
            DespawnOnExit(AppState::Battle),
        ));
    }

    if total_damage == 0 {
        return;
    }

    if had_clear {
        let impact = DamageImpact::new(total_damage, lethal);
        let bolt_color = impact.color();
        let flight = Duration::from_millis(if lethal { 110 } else { 145 });
        commands.spawn((
            impact,
            Projectile::new(start, enemy_center, 55.0, Z_EFFECT, flight),
            Sprite::from_color(bolt_color, Vec2::new(42.0, 14.0)),
            Transform::from_translation(start.extend(Z_EFFECT)),
            DespawnOnExit(AppState::Battle),
        ));
        let extra = DamageImpact::bolt_count(total_damage).saturating_sub(1);
        for idx in 0..extra {
            let sign = if idx % 2 == 0 { -1.0 } else { 1.0 };
            let arc = sign * (55.0 + (idx as f32) * 32.0);
            let duration = flight.saturating_add(Duration::from_millis(12 * (idx as u64 + 1)));
            commands.spawn((
                Projectile::new(start, enemy_center, arc, Z_EFFECT, duration),
                Sprite::from_color(bolt_color.mix(&Color::WHITE, 0.35), Vec2::new(30.0, 10.0)),
                Transform::from_translation(start.extend(Z_EFFECT)),
                DespawnOnExit(AppState::Battle),
            ));
        }
    } else if lethal {
        // 非消去(ドロップ点)でのトドメは即着弾弾として着弾・撃破演出へ合流させる。
        commands.spawn((
            DamageImpact::new(total_damage, true),
            Projectile::new(enemy_center, enemy_center, 0.0, Z_EFFECT, Duration::ZERO),
            Transform::from_translation(enemy_center.extend(Z_EFFECT)),
            DespawnOnExit(AppState::Battle),
        ));
    }
}

/// 敵の攻撃(`Attacked`)で、敵の左への踏み込み(`Kick`)・赤フラッシュ・被弾予定ゲージへの赤い攻撃弾を出す。
pub fn attack_effect_system(
    mut commands: Commands,
    mut attacked: MessageReader<Attacked>,
    board: Single<&BoardSize, With<Player>>,
    figure: Single<FigureRef, With<EnemyFigure>>,
) {
    let events: Vec<Attacked> = attacked.read().copied().collect();
    if events.is_empty() {
        return;
    }
    let (figure_entity, figure_transform, figure_sprite, origin, flash) = *figure;
    if origin.is_none() {
        commands
            .entity(figure_entity)
            .insert(Origin::new(figure_transform.translation));
    }
    let base_color = flash.map_or(figure_sprite.color, HitFlash::base);
    commands.entity(figure_entity).insert((
        Kick::new(Vec2::new(-28.0, 0.0), Duration::from_millis(180)),
        HitFlash::new(base_color, ATTACK_BOLT_COLOR, Duration::from_millis(180)),
    ));
    let enemy_center = ENEMY_PANEL.0 + Vec2::new(0.0, FIGURE_Y);
    let (gauge_center, _) = incoming_gauge(*board);
    for (idx, _) in events.into_iter().enumerate() {
        let arc = 90.0 + (idx as f32) * 30.0;
        commands.spawn((
            AttackImpact,
            Projectile::new(
                enemy_center,
                gauge_center,
                arc,
                Z_EFFECT,
                Duration::from_millis(200),
            ),
            Sprite::from_color(ATTACK_BOLT_COLOR, Vec2::new(38.0, 14.0)),
            Transform::from_translation(enemy_center.extend(Z_EFFECT)),
            DespawnOnExit(AppState::Battle),
        ));
    }
}

/// おじゃま行のせり上がり(`LinesRisen`)で、盤面の揺れ(`Shake`)・下端の赤い警告フラッシュ・上昇粉塵を出す。
pub fn rise_effect_system(
    mut commands: Commands,
    mut risen: MessageReader<LinesRisen>,
    board: Single<&BoardSize, With<Player>>,
    field: Single<(Entity, &Transform, Option<&Origin>), With<Field>>,
) {
    let total_lines: u32 = risen.read().map(|e| e.lines).sum();
    if total_lines == 0 {
        return;
    }
    let board = *board;
    let area = board_size(board);
    let (field_entity, field_transform, origin) = *field;
    if origin.is_none() {
        commands
            .entity(field_entity)
            .insert(Origin::new(field_transform.translation));
    }
    let amp = 6.0 + (total_lines.min(6) as f32) * 2.0;
    commands.entity(field_entity).insert(Shake::new(
        Vec2::new(amp, amp * 0.7),
        28.0,
        Duration::from_millis(220),
    ));

    let shown_rows = total_lines.min(board.visible_rows() as u32) as f32;
    let flash_height = shown_rows * CELL;
    let bottom_y = BOARD_CENTER.y - area.y / 2.0;
    commands.spawn((
        Sprite::from_color(RISE_FLASH_COLOR, Vec2::new(area.x, flash_height)),
        Transform::from_xyz(
            BOARD_CENTER.x,
            bottom_y + flash_height / 2.0,
            Z_ACTIVE + 0.5,
        ),
        Lifetime::new(Duration::from_millis(260)),
        FadeOut::new(0.55, 0.0),
        DespawnOnExit(AppState::Battle),
    ));

    let mut rng = rand::rng();
    let dust_count = (8 + total_lines.min(6) * 3) as usize;
    for _ in 0..dust_count {
        let x = BOARD_CENTER.x + rng.random_range(-area.x / 2.0..area.x / 2.0);
        let speed = rng.random_range(120.0..260.0);
        let angle = rng.random_range(1.15..1.99);
        commands.spawn(Particle::spark(
            Vec3::new(x, bottom_y + 12.0, Z_EFFECT),
            Vec2::splat(rng.random_range(8.0..14.0)),
            Color::srgba(0.85, 0.35, 0.3, 0.85),
            angle,
            speed,
            320.0,
            Duration::from_millis(320),
        ));
    }
}

/// ダメージ弾(`DamageImpact`)の着弾処理。ヒットフラッシュ・シェイク・火花・浮遊ダメージ数値を出し、トドメなら敵シルエットを破片飛散させて撃破バナーを出す。
pub fn damage_impact_system(
    mut commands: Commands,
    impacts: Query<(Entity, &Projectile, &DamageImpact)>,
    enemy: Single<&Enemy>,
    mut figure: Single<FigureMut, With<EnemyFigure>>,
) {
    let mut rng = rand::rng();
    let enemy_center = ENEMY_PANEL.0 + Vec2::new(0.0, FIGURE_Y);
    for (entity, projectile, impact) in &impacts {
        if !projectile.finished() {
            continue;
        }
        commands.entity(entity).despawn();

        let jitter_x = rng.random_range(-65.0..65.0);
        let jitter_y = rng.random_range(-20.0..35.0);
        commands.spawn((
            DamageNumber,
            Text2d::new(impact.label()),
            text_font(impact.font_size()),
            TextColor(impact.color()),
            Transform::from_translation(
                (enemy_center + Vec2::new(jitter_x, 70.0 + jitter_y)).extend(Z_EFFECT_TEXT),
            )
            .with_scale(Vec3::splat(0.45)),
            Drift::new(Vec2::new(jitter_x * 0.25, 78.0), 0.0, 0.0),
            Lifetime::new(Duration::from_millis(760)),
            PopScale::new(0.45, 1.4, 1.0, 0.16),
            FadeOut::new(1.0, 0.45),
            DespawnOnExit(AppState::Battle),
        ));

        for _ in 0..impact.spark_count() {
            let angle = rng.random_range(0.0..TAU);
            let speed = rng.random_range(160.0..460.0);
            commands.spawn(Particle::spark(
                enemy_center.extend(Z_EFFECT),
                Vec2::new(rng.random_range(12.0..22.0), rng.random_range(6.0..10.0)),
                impact.color(),
                angle,
                speed,
                420.0,
                Duration::from_millis(340),
            ));
        }

        let (figure_entity, figure_transform, figure_sprite, figure_vis, origin, flash) =
            &mut *figure;
        if impact.is_lethal() {
            if **figure_vis == Visibility::Hidden {
                continue;
            }
            figure_vis.set_if_neq(Visibility::Hidden);
            // 敵パネル全体の白フラッシュ。
            commands.spawn((
                Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.65), ENEMY_PANEL.1),
                Transform::from_translation(ENEMY_PANEL.0.extend(Z_EFFECT)),
                Lifetime::new(Duration::from_millis(300)),
                FadeOut::new(0.65, 0.0),
                DespawnOnExit(AppState::Battle),
            ));
            // 敵シルエットを 4x4 の破片に砕いて飛散させる。
            let shard_color = if enemy.is_boss() {
                BOSS_FIGURE_COLOR
            } else {
                FIGURE_COLOR
            };
            let cols = 4;
            let shard_size = FIGURE_SIZE / cols as f32;
            for r in 0..cols {
                for c in 0..cols {
                    let offset = Vec2::new(
                        (c as f32 + 0.5) * shard_size.x - FIGURE_SIZE.x / 2.0,
                        FIGURE_SIZE.y / 2.0 - (r as f32 + 0.5) * shard_size.y,
                    );
                    let dir = offset.normalize_or_zero();
                    let speed = rng.random_range(220.0..520.0);
                    let velocity = dir * speed + Vec2::new(rng.random_range(-90.0..90.0), 120.0);
                    commands.spawn((
                        Particle,
                        Sprite::from_color(shard_color.mix(&Color::WHITE, 0.25), shard_size * 0.9),
                        Transform::from_translation((enemy_center + offset).extend(Z_EFFECT)),
                        Drift::new(velocity, 620.0, rng.random_range(-10.0..10.0)),
                        Lifetime::new(Duration::from_millis(850)),
                        FadeOut::new(1.0, 0.4),
                        DespawnOnExit(AppState::Battle),
                    ));
                }
            }
            for i in 0..20 {
                let angle = (i as f32 / 20.0) * TAU + rng.random_range(-0.1..0.1);
                let speed = rng.random_range(220.0..540.0);
                commands.spawn(Particle::spark(
                    enemy_center.extend(Z_EFFECT),
                    Vec2::new(18.0, 9.0),
                    VICTORY_COLOR,
                    angle,
                    speed,
                    320.0,
                    Duration::from_millis(550),
                ));
            }
            let (banner_text, banner_color) = if enemy.is_boss() {
                ("ボス撃破！", BOSS_VICTORY_COLOR)
            } else {
                ("撃破！", VICTORY_COLOR)
            };
            commands.spawn((
                DefeatBanner,
                Text2d::new(banner_text),
                text_font(72.0),
                TextColor(banner_color),
                Transform::from_translation(
                    (enemy_center + Vec2::new(0.0, 16.0)).extend(Z_EFFECT_TEXT),
                )
                .with_scale(Vec3::splat(0.4)),
                Lifetime::new(Duration::from_millis(1200)),
                PopScale::new(0.4, 1.32, 1.0, 0.18),
                DespawnOnExit(AppState::Battle),
            ));
            commands.spawn((
                DefeatBanner,
                Text2d::new("Enter でスキップ"),
                text_font(24.0),
                TextColor(NORMAL_COLOR),
                Transform::from_translation(
                    (enemy_center + Vec2::new(0.0, -56.0)).extend(Z_EFFECT_TEXT),
                ),
                Lifetime::new(Duration::from_millis(1200)),
                DespawnOnExit(AppState::Battle),
            ));
        } else {
            if origin.is_none() {
                commands
                    .entity(*figure_entity)
                    .insert(Origin::new(figure_transform.translation));
            }
            let base_color = flash.map_or(figure_sprite.color, HitFlash::base);
            commands.entity(*figure_entity).insert((
                Shake::new(impact.shake_amplitude(), 32.0, Duration::from_millis(160)),
                HitFlash::new(base_color, Color::WHITE, Duration::from_millis(140)),
            ));
        }
    }
}

/// 敵攻撃弾(`AttackImpact`)の着弾処理。被弾予定ゲージに赤い火花を散らして弾を消す。
pub fn attack_impact_system(
    mut commands: Commands,
    impacts: Query<(Entity, &Projectile), With<AttackImpact>>,
) {
    let mut rng = rand::rng();
    for (entity, projectile) in &impacts {
        if !projectile.finished() {
            continue;
        }
        let pos = projectile.position();
        commands.entity(entity).despawn();
        for _ in 0..10 {
            let angle = rng.random_range(0.0..TAU);
            let speed = rng.random_range(110.0..300.0);
            commands.spawn(Particle::spark(
                pos,
                Vec2::new(12.0, 7.0),
                ATTACK_BOLT_COLOR,
                angle,
                speed,
                280.0,
                Duration::from_millis(280),
            ));
        }
    }
}
