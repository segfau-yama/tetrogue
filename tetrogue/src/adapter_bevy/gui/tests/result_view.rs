//! スコアの表示、T-Spin・REN・Perfect Clear の演出。ウィンドウも GPU も使わず、時間は手で進める。
use super::fixtures::{config, t_at};
use crate::adapter_bevy::core::models::mino::{Index, MinoKind};
use crate::adapter_bevy::core::models::score::LockScore;
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::adapter_bevy::gui::models::{GuiLocked, GuiMino, GuiScore};
use crate::adapter_bevy::gui::systems::{
    board_shake_system, clear_text_animate_system, effect_animate_system, lock_effect_system,
    perfect_clear_animate_system, ren_view_system, result_text_animate_system, score_view_system,
    setup_text_view_system,
};
use crate::adapter_bevy::gui::view::text::{fit_font, format_score, score_font, score_spacing};
use crate::adapter_bevy::gui::view::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::{FontSize, LetterSpacing};
use std::time::Duration;

// --- 純粋な計算 ---

#[test]
fn score_is_grouped_by_three_digits() {
    for (score, text) in [
        (0, "0"),
        (7, "7"),
        (999, "999"),
        (1000, "1,000"),
        (12_345, "12,345"),
        (123_456, "123,456"),
        (1_234_567, "1,234,567"),
        (999_999_999, "999,999,999"),
        (u64::MAX, "18,446,744,073,709,551,615"),
    ] {
        assert_eq!(format_score(score), text);
    }
}

#[test]
fn score_font_shrinks_with_the_digits_and_fits_the_width() {
    let values = [
        0,
        999,
        99_999,
        999_999,
        9_999_999,
        99_999_999,
        999_999_999,
        9_999_999_999,
        1_000_000_000_000,
        u64::MAX,
    ];
    let fonts: Vec<f32> = values.iter().map(|&v| score_font(v)).collect();
    assert_eq!(fonts[0], STAT_VALUE_FONT);
    assert!(fonts.windows(2).all(|pair| pair[1] <= pair[0]));
    assert!(fonts.last().unwrap() < &(STAT_VALUE_FONT / 2.0));
    for &value in &values {
        let font = score_font(value);
        let chars = format_score(value).chars().count() as f32;
        let width = chars * (font * TEXT_ADVANCE + score_spacing(font));
        assert!(width <= SCORE_WIDTH + 0.01, "{value}: {width}");
    }
}

#[test]
fn ren_text_grows_and_changes_color_until_the_cap() {
    let fonts: Vec<f32> = (1..=REN_LEVEL_MAX).map(ren_font).collect();
    assert!(fonts.windows(2).all(|pair| pair[1] > pair[0]));
    assert!(fonts[0] > REN_FONT);
    // 上限より先では、桁が増えるまで変わらない。
    assert_eq!(ren_font(REN_LEVEL_MAX), ren_font(REN_LEVEL_MAX + 5));
    assert!(ren_font(REN_LEVEL_MAX) <= REN_FONT_MAX);
    assert_ne!(ren_color(1), ren_color(5));
    assert_eq!(ren_color(REN_LEVEL_MAX), ren_color(REN_LEVEL_MAX + 40));
    // 桁が多くても、強調で大きくなったときも幅に収まる。
    let chars = ren_label(u32::MAX - 1).chars().count();
    let font = ren_font(u32::MAX - 1);
    assert!(
        chars as f32 * (font * TEXT_ADVANCE + REN_SPACING) * REN_PULSE_SCALE <= SCORE_WIDTH + 0.01
    );
    assert!(fit_font(3, 100.0, 0.0, 30.0) < 100.0);
}

#[test]
fn ren_pulse_starts_large_and_settles_and_the_fade_ends() {
    assert_eq!(ren_pulse_scale(0.0), REN_PULSE_SCALE);
    assert_eq!(ren_pulse_scale(REN_PULSE_SECONDS), 1.0);
    assert_eq!(ren_pulse_scale(10.0), 1.0);
    let samples: Vec<f32> = (0..=10)
        .map(|n| ren_pulse_scale(REN_PULSE_SECONDS * n as f32 / 10.0))
        .collect();
    assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
    let fade: Vec<f32> = (0..10)
        .map(|n| ren_fade_alpha(REN_FADE_SECONDS * n as f32 / 10.0).unwrap())
        .collect();
    assert_eq!(fade[0], 1.0);
    assert!(fade.windows(2).all(|pair| pair[1] < pair[0]));
    assert_eq!(ren_fade_alpha(REN_FADE_SECONDS), None);
}

#[test]
fn perfect_clear_text_dims_quickly_and_ends_at_one_and_a_half_seconds() {
    assert_eq!(PERFECT_CLEAR_SECONDS, 1.5);
    assert_eq!(perfect_clear_style(PERFECT_CLEAR_SECONDS), None);
    assert!(perfect_clear_style(PERFECT_CLEAR_SECONDS - 0.001).is_some());
    let alpha = |age: f32| perfect_clear_style(age).unwrap().1;
    // 出た直後は濃く、操作中のミノが見えにくくならないように、0.5 秒後には薄い。
    assert!(alpha(PERFECT_CLEAR_POP_SECONDS) > 0.9);
    assert!(alpha(0.5) <= PERFECT_CLEAR_REST_ALPHA);
    // 濃さの最大のあとは、増えない(点滅しない)。
    let after_peak: Vec<f32> = (0..100)
        .map(|n| alpha(PERFECT_CLEAR_POP_SECONDS + n as f32 * 0.0139))
        .collect();
    assert!(after_peak.windows(2).all(|pair| pair[1] <= pair[0] + 1e-6));
    assert!((0..150).all(|n| (0.0..=1.0).contains(&alpha(n as f32 * 0.01))));
    // 2 行で、盤面に収まる。
    let width =
        "PERFECT".len() as f32 * (PERFECT_CLEAR_FONT * TEXT_ADVANCE + PERFECT_CLEAR_SPACING);
    let height = 2.0 * PERFECT_CLEAR_FONT * TEXT_LINE_HEIGHT;
    assert!(width * PERFECT_CLEAR_POP_SCALE < 10.0 * CELL);
    assert!(height * PERFECT_CLEAR_POP_SCALE < 20.0 * CELL);
}

#[test]
fn spin_effects_fade_without_flicker_and_mini_is_gentler() {
    let kinds = |strength| {
        [
            EffectKind::SpinGlow { strength },
            EffectKind::SpinFrame {
                direction: Vec2::X,
                strength,
            },
            EffectKind::SpinFrame {
                direction: Vec2::Y,
                strength,
            },
        ]
    };
    for kind in kinds(1.0).into_iter().chain(kinds(SPIN_MINI_STRENGTH)) {
        assert_eq!(effect_seconds(kind), SPIN_SECONDS);
        let alphas: Vec<f32> = (0..=20)
            .map(|n| effect_look(kind, SPIN_SECONDS * n as f32 / 20.0).alpha)
            .collect();
        assert!(alphas.windows(2).all(|pair| pair[1] <= pair[0]), "{kind:?}");
        assert_eq!(*alphas.last().unwrap(), 0.0);
        assert!(alphas[0] <= SPIN_FRAME_ALPHA.max(SPIN_GLOW_ALPHA));
    }
    for (full, mini) in kinds(1.0).into_iter().zip(kinds(SPIN_MINI_STRENGTH)) {
        assert!(effect_look(mini, 0.05).alpha < effect_look(full, 0.05).alpha);
    }
    assert!(spin_particle_count(TSpin::Mini) < spin_particle_count(TSpin::Full));
    assert_eq!(spin_particle_count(TSpin::None), 0);
    assert_eq!(spin_strength(TSpin::None), 0.0);
    assert!(spin_strength(TSpin::Mini) < spin_strength(TSpin::Full));
}

#[test]
fn spin_frame_bars_surround_the_center_and_grow_to_meet_at_the_corners() {
    let center = Vec2::new(30.0, -50.0);
    let bars = spin_frame_bars(center);
    assert_eq!(bars.len(), 4);
    let direction_sum: Vec2 = bars.iter().map(|bar| bar.2).sum();
    assert_eq!(direction_sum, Vec2::ZERO);
    for (origin, size, direction) in bars {
        assert_eq!(origin, center + direction * SPIN_FRAME_START);
        // 辺は、向きに垂直に伸びている。
        assert!(if direction.x != 0.0 {
            size.y > size.x
        } else {
            size.x > size.y
        });
        // 広がると、中心から離れ、長さも伸びる。
        let kind = EffectKind::SpinFrame {
            direction,
            strength: 1.0,
        };
        let start = effect_look(kind, 0.0);
        let end = effect_look(kind, SPIN_SECONDS * 0.99);
        assert_eq!(start.offset, Vec2::ZERO);
        assert!(end.offset.length() > 0.5 * CELL);
        assert!(end.scale.max_element() > start.scale.max_element());
    }
}

#[test]
fn particle_launches_are_deterministic_and_inside_the_speed_limits() {
    for count in [SPIN_MINI_PARTICLES, SPIN_PARTICLES] {
        for n in 0..count {
            let velocity = spin_particle_launch(n, count);
            assert_eq!(velocity, spin_particle_launch(n, count));
            assert!(velocity.length() <= SPIN_PARTICLE_SPEED);
            assert!(velocity.length() > 0.0);
        }
    }
    for n in 0..PERFECT_CLEAR_PARTICLES {
        let (offset, velocity) = perfect_clear_particle_launch(n, 10.0 * CELL);
        assert!(offset.x.abs() <= 5.0 * CELL && offset.y.abs() <= 2.0 * CELL);
        assert!(velocity.length() <= PERFECT_CLEAR_PARTICLE_SPEED * 1.2);
    }
}

#[test]
fn per_lock_particles_fit_in_the_alive_limit() {
    assert!(SPIN_PARTICLES + PERFECT_CLEAR_PARTICLES + CLEAR_PARTICLES_MAX <= PARTICLES_ALIVE_MAX);
}

// --- スコアの文字 ---

fn score_world() -> World {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_text_view_system).unwrap();
    world
}

/// 文字の外接する四角形の見積もり(字の幅は文字の大きさの 0.6 倍、行の高さは 1.2 倍)。
fn text_rect(world: &World, entity: Entity, scale: f32) -> Rect {
    let font = match world.get::<TextFont>(entity).unwrap().font_size {
        FontSize::Px(px) => px / TEXT_RASTER,
        _ => panic!("文字の大きさは Px で指定する"),
    };
    let spacing = match world.get::<LetterSpacing>(entity).unwrap() {
        LetterSpacing::Px(px) => px / TEXT_RASTER,
        _ => panic!("字間は Px で指定する"),
    };
    let text = &world.get::<Text2d>(entity).unwrap().0;
    let lines = text.lines().count().max(1) as f32;
    let chars = text
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as f32;
    let size = Vec2::new(
        chars * (font * TEXT_ADVANCE + spacing),
        lines * font * TEXT_LINE_HEIGHT,
    ) * scale;
    let position = world
        .get::<Transform>(entity)
        .unwrap()
        .translation
        .truncate();
    let anchor = world.get::<Anchor>(entity).unwrap().as_vec();
    Rect::from_center_size(position - anchor * size, size)
}

fn score_value(world: &mut World) -> Entity {
    world
        .query_filtered::<Entity, With<ScoreValue>>()
        .single(world)
        .unwrap()
}

#[test]
fn score_is_shown_at_the_right_of_the_board_below_next_aligned_to_the_board_bottom() {
    let mut world = score_world();
    let config = config();
    let label = world
        .query_filtered::<Entity, With<ScoreLabel>>()
        .single(&world)
        .unwrap();
    assert_eq!(world.get::<Text2d>(label).unwrap().0, "SCORE");
    let value = score_value(&mut world);
    assert_eq!(world.get::<Text2d>(value).unwrap().0, "0");
    let next_left = next_panel_center(&config).x - PANEL / 2.0;
    let next_bottom = next_panel_center(&config).y - next_panel_height(&config) / 2.0;
    let board_bottom = -10.0 * CELL;
    for entity in [label, value] {
        assert_eq!(
            world.get::<Anchor>(entity).unwrap().as_vec(),
            Anchor::BOTTOM_LEFT.as_vec()
        );
        let rect = text_rect(&world, entity, 1.0);
        // 盤面側に左寄せ。NEXT 枠の左端と同じ。
        assert_eq!(rect.min.x, next_left);
        assert!(rect.max.y < next_bottom);
    }
    // 数字のベースライン(下端から、下の余白の分だけ上)は、盤面の下端にそろう。
    let rect = text_rect(&world, value, 1.0);
    assert!((rect.min.y + TEXT_DESCENT * STAT_VALUE_FONT - board_bottom).abs() < 0.01);
    // 項目名は、数字より小さく、数字の上にある。
    let label_rect = text_rect(&world, label, 1.0);
    assert!(label_rect.min.y >= rect.min.y);
    assert!(label_rect.height() < rect.height());
    // 統計の数字と同じ書体(フォントの指定を変えない)・同じ字間の比。
    let stat = world
        .query_filtered::<(&TextFont, &Text2d), With<StatValue>>()
        .iter(&world)
        .next()
        .map(|(font, _)| font.font.clone())
        .unwrap();
    assert_eq!(world.get::<TextFont>(value).unwrap().font, stat);
}

#[test]
fn score_text_follows_the_score_and_never_leaves_the_screen() {
    let mut world = score_world();
    let config = config();
    let half = view_size(&config) / 2.0;
    let view = Rect::from_center_half_size(Vec2::ZERO, half);
    let value = score_value(&mut world);
    let entity = world.spawn(GuiScore::default()).id();
    let next_left = next_panel_center(&config).x - PANEL / 2.0;
    for score in [
        0,
        5,
        999,
        1_000,
        99_999,
        999_999,
        9_999_999,
        99_999_999,
        999_999_999,
        1_000_000_000,
        123_456_789_012,
        u64::MAX,
    ] {
        world.get_mut::<GuiScore>(entity).unwrap().0.0 = score;
        world.run_system_once(score_view_system).unwrap();
        assert_eq!(world.get::<Text2d>(value).unwrap().0, format_score(score));
        let rect = text_rect(&world, value, 1.0);
        assert!(
            view.contains(rect.min) && view.contains(rect.max),
            "{score}: {rect:?}"
        );
        assert_eq!(rect.min.x, next_left);
        assert!(
            rect.max.x <= next_left + SCORE_WIDTH + 0.01,
            "{score}: {rect:?}"
        );
        // ベースラインは、桁数が変わっても動かない。
        let font = score_font(score);
        assert!(
            (rect.min.y + TEXT_DESCENT * font + 10.0 * CELL).abs() < 0.01,
            "{score}"
        );
        // 字間は、文字の大きさに比例する。
        let LetterSpacing::Px(px) = *world.get::<LetterSpacing>(value).unwrap() else {
            panic!("字間は Px で指定する");
        };
        assert!((px / TEXT_RASTER - score_spacing(font)).abs() < 0.001);
    }
}

#[test]
fn score_text_is_not_written_when_the_score_does_not_change() {
    let mut world = score_world();
    let value = score_value(&mut world);
    world.spawn(GuiScore::default());
    world.run_system_once(score_view_system).unwrap();
    world.clear_trackers();
    world.run_system_once(score_view_system).unwrap();
    assert!(
        !world
            .get_entity(value)
            .unwrap()
            .get_ref::<Text2d>()
            .unwrap()
            .is_changed()
    );
}

// --- 演出 ---

struct Rig {
    world: World,
    schedule: Schedule,
}

impl Rig {
    fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<Messages<GuiLocked>>();
        world.spawn(BoardRoot);
        world.insert_resource(config());
        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                lock_effect_system,
                board_shake_system,
                effect_animate_system,
                clear_text_animate_system,
                result_text_animate_system,
                perfect_clear_animate_system,
                ren_view_system,
            )
                .chain(),
        );
        let mut rig = Self { world, schedule };
        rig.step(0);
        rig
    }

    fn step(&mut self, ms: u64) {
        self.world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
    }

    fn send(&mut self, lock: GuiLocked) {
        self.world.resource_mut::<Messages<GuiLocked>>().write(lock);
    }

    fn count<T: Component>(&mut self) -> usize {
        self.world
            .query_filtered::<(), With<T>>()
            .iter(&self.world)
            .count()
    }

    fn kinds(&mut self) -> Vec<EffectKind> {
        self.world
            .query::<&Effect>()
            .iter(&self.world)
            .map(|effect| effect.kind)
            .collect()
    }

    fn particles(&mut self) -> usize {
        self.kinds()
            .into_iter()
            .filter(|kind| matches!(kind, EffectKind::Particle { .. }))
            .count()
    }

    fn effects(&mut self) -> usize {
        self.world.query::<&Effect>().iter(&self.world).count()
    }

    fn texts<T: Component>(&mut self) -> Vec<String> {
        self.world
            .query_filtered::<&Text2d, With<T>>()
            .iter(&self.world)
            .map(|text| text.0.clone())
            .collect()
    }

    fn entities<T: Component>(&mut self) -> Vec<Entity> {
        self.world
            .query_filtered::<Entity, With<T>>()
            .iter(&self.world)
            .collect()
    }

    fn entity<T: Component>(&mut self) -> Entity {
        self.world
            .query_filtered::<Entity, With<T>>()
            .single(&self.world)
            .unwrap()
    }

    fn alpha<T: Component>(&mut self) -> f32 {
        let entity = self.entity::<T>();
        self.world.get::<TextColor>(entity).unwrap().0.alpha()
    }
}

/// 固定の通知。T は (10, 3) に固定され、中心は (11, 4)。`rows` の長さをライン数にする。
fn lock(result: LockScore, rows: Vec<usize>) -> GuiLocked {
    let landed = t_at(10, 3);
    GuiLocked {
        from: GuiMino(landed),
        landed: GuiMino(landed),
        hard_drop: false,
        cells: landed.cells(),
        result: LockScore {
            lines: rows.len(),
            ..result
        },
        rows,
    }
}

fn spin(spin: TSpin, lines: usize) -> GuiLocked {
    lock(
        LockScore {
            spin,
            ..LockScore::default()
        },
        (22 - lines..22).collect(),
    )
}

fn clear(lines: usize, back_to_back: bool, ren: u32) -> GuiLocked {
    lock(
        LockScore {
            back_to_back,
            ren,
            ..LockScore::default()
        },
        (22 - lines..22).collect(),
    )
}

fn perfect_clear(lines: usize) -> GuiLocked {
    lock(
        LockScore {
            perfect_clear: true,
            ..LockScore::default()
        },
        (22 - lines..22).collect(),
    )
}

#[test]
fn t_spin_spawns_a_text_in_the_t_color_and_light_at_the_center_of_the_t() {
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Full, 0));
    rig.step(16);
    assert_eq!(rig.texts::<SpinText>(), ["T-SPIN"]);
    // 0 ラインでは、SINGLE などの文字は出ない。
    assert_eq!(rig.count::<ClearText>(), 0);
    let text = rig.entity::<SpinText>();
    assert_eq!(
        rig.world.get::<ResultText>(text).unwrap().color,
        mino_color(MinoKind::T)
    );
    let config = config();
    let center = cell_center(&config, Index { i: 11, j: 4 }).unwrap();
    let kinds = rig.kinds();
    assert_eq!(
        kinds
            .iter()
            .filter(|kind| matches!(kind, EffectKind::SpinGlow { .. }))
            .count(),
        1
    );
    assert_eq!(
        kinds
            .iter()
            .filter(|kind| matches!(kind, EffectKind::SpinFrame { .. }))
            .count(),
        4
    );
    assert_eq!(rig.particles(), SPIN_PARTICLES);
    let glow = rig
        .world
        .query::<&Effect>()
        .iter(&rig.world)
        .find(|effect| matches!(effect.kind, EffectKind::SpinGlow { .. }))
        .map(|effect| (effect.origin, effect.color))
        .unwrap();
    assert_eq!(glow, (center, mino_color(MinoKind::T)));
}

#[test]
fn t_spin_mini_is_gentler_with_a_small_light_and_few_particles() {
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Mini, 1));
    rig.step(16);
    assert_eq!(rig.texts::<SpinText>(), ["T-SPIN MINI"]);
    assert_eq!(rig.texts::<ClearText>(), ["SINGLE"]);
    assert_eq!(rig.particles(), SPIN_MINI_PARTICLES + particles_per_row(1));
    assert!(
        rig.kinds()
            .iter()
            .all(|kind| !matches!(kind, EffectKind::SpinFrame { .. }))
    );
    let strength = rig
        .kinds()
        .into_iter()
        .find_map(|kind| match kind {
            EffectKind::SpinGlow { strength } => Some(strength),
            _ => None,
        })
        .unwrap();
    assert_eq!(strength, SPIN_MINI_STRENGTH);
}

#[test]
fn no_spin_means_no_spin_effects() {
    let mut rig = Rig::new();
    rig.send(clear(2, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<SpinText>(), 0);
    assert!(rig.kinds().iter().all(|kind| !matches!(
        kind,
        EffectKind::SpinGlow { .. } | EffectKind::SpinFrame { .. }
    )));
    assert_eq!(rig.count::<PerfectClearText>(), 0);
}

#[test]
fn back_to_back_text_appears_only_with_the_multiplier() {
    let mut rig = Rig::new();
    rig.send(clear(4, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<BackToBackText>(), 0);
    rig.send(clear(4, true, 1));
    rig.step(16);
    assert_eq!(rig.texts::<BackToBackText>(), ["BACK-TO-BACK"]);
    assert_eq!(rig.texts::<ClearText>(), ["QUAD"]);
    // 0 ラインの T-Spin には付かない。
    rig.send(spin(TSpin::Full, 0));
    rig.step(16);
    assert_eq!(rig.count::<BackToBackText>(), 0);
    assert_eq!(rig.count::<SpinText>(), 1);
}

#[test]
fn newer_texts_replace_older_ones() {
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Full, 2));
    rig.step(16);
    assert_eq!(rig.texts::<ClearText>(), ["DOUBLE"]);
    assert_eq!(rig.count::<SpinText>(), 1);
    // 0 ラインの T-Spin は、前の SINGLE などを消して置き換える。
    rig.send(spin(TSpin::Mini, 0));
    rig.step(16);
    assert_eq!(rig.count::<ClearText>(), 0);
    assert_eq!(rig.texts::<SpinText>(), ["T-SPIN MINI"]);
    // T-Spin でない消去は、T-SPIN の文字を消す。
    rig.send(clear(1, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<SpinText>(), 0);
    assert_eq!(rig.texts::<ClearText>(), ["SINGLE"]);
    // 何も起きない固定では、出ている文字を消さない。
    rig.send(clear(0, false, 0));
    rig.step(16);
    assert_eq!(rig.texts::<ClearText>(), ["SINGLE"]);
}

#[test]
fn several_locks_in_one_update_show_the_last_text_and_all_lights() {
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Full, 0));
    rig.send(clear(4, true, 2));
    rig.step(16);
    assert_eq!(rig.texts::<ClearText>(), ["QUAD"]);
    assert_eq!(rig.count::<SpinText>(), 0);
    assert_eq!(rig.count::<BackToBackText>(), 1);
    // T-Spin の光は、通知ごとに出る。
    assert_eq!(
        rig.kinds()
            .iter()
            .filter(|kind| matches!(kind, EffectKind::SpinGlow { .. }))
            .count(),
        1
    );
    // 続けて T-Spin のあとに 0 ラインの固定が来ても、T-SPIN の文字は残る。
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Full, 0));
    rig.send(clear(0, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<SpinText>(), 1);
}

#[test]
fn spin_effects_and_texts_end_and_leave_no_entities() {
    let mut rig = Rig::new();
    rig.send(spin(TSpin::Full, 3));
    rig.step(16);
    assert!(rig.effects() > 0);
    rig.step(2000);
    assert_eq!(rig.effects(), 0);
    assert_eq!(rig.count::<SpinText>(), 0);
    assert_eq!(rig.count::<ClearText>(), 0);
    assert_eq!(rig.count::<BackToBackText>(), 0);
    let mut rig = Rig::new();
    rig.send(clear(4, true, 0));
    rig.step(16);
    rig.step(2000);
    assert_eq!(rig.count::<BackToBackText>(), 0);
}

#[test]
fn perfect_clear_shows_a_two_line_text_in_the_middle_and_particles() {
    let mut rig = Rig::new();
    rig.send(perfect_clear(4));
    rig.step(16);
    assert_eq!(rig.texts::<PerfectClearText>(), ["PERFECT\nCLEAR"]);
    let text = rig.entity::<PerfectClearText>();
    let position = rig
        .world
        .get::<Transform>(text)
        .unwrap()
        .translation
        .truncate();
    assert_eq!(position, Vec2::ZERO);
    assert!(rig.particles() >= PERFECT_CLEAR_PARTICLES);
    assert!(rig.particles() <= PARTICLES_ALIVE_MAX);
    // 出てから 0.5 秒後には薄く、1.5 秒後には消えている。
    rig.step(500);
    assert!(rig.alpha::<PerfectClearText>() <= PERFECT_CLEAR_REST_ALPHA + 0.001);
    rig.step(1100);
    assert_eq!(rig.count::<PerfectClearText>(), 0);
    assert_eq!(rig.effects(), 0);
}

#[test]
fn perfect_clear_text_stays_below_the_other_texts_in_alpha_and_on_the_text_layer() {
    let mut rig = Rig::new();
    rig.send(perfect_clear(1));
    rig.step(16);
    let text = rig.entity::<PerfectClearText>();
    assert_eq!(
        rig.world.get::<Transform>(text).unwrap().translation.z,
        layer::TEXT
    );
    // 文字は盤面の幅に収まる(最大に膨らんだときも)。
    let rect = text_rect(&rig.world, text, PERFECT_CLEAR_POP_SCALE);
    assert!(
        rect.min.x >= -5.0 * CELL && rect.max.x <= 5.0 * CELL,
        "{rect:?}"
    );
    assert!(
        rect.min.y >= -10.0 * CELL && rect.max.y <= 10.0 * CELL,
        "{rect:?}"
    );
}

#[test]
fn a_new_perfect_clear_replaces_the_old_text() {
    let mut rig = Rig::new();
    for _ in 0..50 {
        rig.send(perfect_clear(2));
        rig.step(16);
        assert_eq!(rig.count::<PerfectClearText>(), 1);
        assert!(rig.particles() <= PARTICLES_ALIVE_MAX);
    }
    rig.step(2000);
    assert_eq!(rig.count::<PerfectClearText>(), 0);
    assert_eq!(rig.effects(), 0);
}

#[test]
fn particles_never_exceed_the_alive_limit_even_with_everything_at_once() {
    let mut rig = Rig::new();
    for _ in 0..100 {
        rig.send(lock(
            LockScore {
                spin: TSpin::Full,
                perfect_clear: true,
                back_to_back: true,
                ren: 3,
                ..LockScore::default()
            },
            vec![18, 19, 20, 21],
        ));
        rig.send(spin(TSpin::Full, 0));
        rig.step(16);
        assert!(rig.particles() <= PARTICLES_ALIVE_MAX);
    }
    rig.step(3000);
    assert_eq!(rig.effects(), 0);
    assert_eq!(rig.count::<PerfectClearText>(), 0);
    assert_eq!(rig.count::<SpinText>(), 0);
    assert_eq!(rig.count::<ClearText>(), 0);
    assert_eq!(rig.count::<BackToBackText>(), 0);
}

// --- REN ---

#[test]
fn ren_text_is_absent_at_zero_ren_and_stays_while_the_combo_continues() {
    let mut rig = Rig::new();
    rig.send(clear(1, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<RenText>(), 0);
    rig.send(clear(1, false, 1));
    rig.step(16);
    assert_eq!(rig.texts::<RenText>(), ["1 REN"]);
    // ほかの文字が消える長さが過ぎても、REN は出したまま。
    rig.step(5000);
    assert_eq!(rig.texts::<RenText>(), ["1 REN"]);
    assert_eq!(rig.alpha::<RenText>(), 1.0);
    // 増えると同じ文字を書き換える(1 つだけ)。
    rig.send(clear(2, false, 2));
    rig.step(16);
    assert_eq!(rig.texts::<RenText>(), ["2 REN"]);
}

#[test]
fn ren_text_pulses_when_it_grows_and_gets_stronger() {
    let mut rig = Rig::new();
    rig.send(clear(1, false, 1));
    rig.step(0);
    let text = rig.entity::<RenText>();
    let scale = |rig: &Rig| rig.world.get::<Transform>(text).unwrap().scale.x * TEXT_RASTER;
    // 出た直後は大きく、少したつと元の大きさに戻る。
    assert!((scale(&rig) - REN_PULSE_SCALE).abs() < 0.001);
    rig.step((REN_PULSE_SECONDS * 1000.0) as u64 + 20);
    assert_eq!(scale(&rig), 1.0);
    let small = rig.world.get::<TextFont>(text).unwrap().font_size.clone();
    let small_color = rig.world.get::<TextColor>(text).unwrap().0;
    // 増えると、もう一度強調される。大きさと色が強まる。
    rig.send(clear(1, false, 6));
    rig.step(0);
    assert!(scale(&rig) > 1.1);
    assert_ne!(rig.world.get::<TextColor>(text).unwrap().0, small_color);
    assert_ne!(
        format!("{:?}", rig.world.get::<TextFont>(text).unwrap().font_size),
        format!("{small:?}")
    );
    // 上限を超えても、これ以上は強まらない。
    rig.step(500);
    rig.send(clear(1, false, REN_LEVEL_MAX));
    rig.step(0);
    let at_cap = (
        rig.world.get::<TextFont>(text).unwrap().font_size.clone(),
        rig.world.get::<TextColor>(text).unwrap().0,
    );
    rig.step(500);
    rig.send(clear(1, false, REN_LEVEL_MAX + 30));
    rig.step(0);
    assert_eq!(
        (
            rig.world.get::<TextFont>(text).unwrap().font_size.clone(),
            rig.world.get::<TextColor>(text).unwrap().0
        ),
        at_cap
    );
}

#[test]
fn ren_text_fades_smoothly_when_the_combo_ends_and_then_disappears() {
    let mut rig = Rig::new();
    rig.send(clear(1, false, 3));
    rig.step(16);
    rig.step(1000);
    // 消去のない固定で途切れる(ZERO ラインの T-Spin でも同じ)。
    rig.send(spin(TSpin::Full, 0));
    rig.step(16);
    assert_eq!(rig.count::<RenText>(), 1);
    let mut alphas = vec![rig.alpha::<RenText>()];
    for _ in 0..30 {
        rig.step(10);
        if rig.count::<RenText>() == 0 {
            break;
        }
        alphas.push(rig.alpha::<RenText>());
    }
    assert!(alphas.len() > 5, "なめらかに消える: {alphas:?}");
    assert!(
        alphas.windows(2).all(|pair| pair[1] < pair[0]),
        "{alphas:?}"
    );
    assert!(alphas[0] < 1.0 && alphas[0] > 0.8);
    rig.step(1000);
    assert_eq!(rig.count::<RenText>(), 0);
}

#[test]
fn ren_text_after_the_fade_is_replaced_by_a_new_one() {
    let mut rig = Rig::new();
    rig.send(clear(1, false, 2));
    rig.step(16);
    rig.send(clear(0, false, 0));
    rig.step(16);
    let fading = rig.entity::<RenText>();
    // 消えている途中でまた 1 REN 以上になった(途切れたあとは 0 REN から)。古い文字は消えて、新しい文字になる。
    rig.send(clear(1, false, 1));
    rig.step(16);
    assert_eq!(rig.count::<RenText>(), 1);
    assert!(rig.world.get_entity(fading).is_err());
    assert_eq!(rig.alpha::<RenText>(), 1.0);
}

#[test]
fn several_locks_in_one_update_decide_the_ren_text_by_the_last_one() {
    let mut rig = Rig::new();
    rig.send(clear(1, false, 1));
    rig.send(clear(1, false, 2));
    rig.step(16);
    assert_eq!(rig.texts::<RenText>(), ["2 REN"]);
    rig.send(clear(1, false, 3));
    rig.send(clear(0, false, 0));
    rig.step(16);
    assert!(rig.alpha::<RenText>() < 1.0);
    let mut rig = Rig::new();
    rig.send(clear(1, false, 1));
    rig.send(clear(0, false, 0));
    rig.step(16);
    assert_eq!(rig.count::<RenText>(), 0);
}

// --- 重なりとはみ出し ---

/// 画面に出ている消去の文字(右寄せの 4 種類)の四角形。一番大きくなったときの大きさで見積もる。
fn result_rects(rig: &mut Rig) -> Vec<(Entity, Rect)> {
    let pops: Vec<(Entity, f32)> = [
        (rig.entities::<ClearText>(), CLEAR_TEXT_POP_SCALE),
        (rig.entities::<ResultText>(), CLEAR_TEXT_POP_SCALE),
        (rig.entities::<RenText>(), REN_PULSE_SCALE),
    ]
    .into_iter()
    .flat_map(|(entities, scale)| entities.into_iter().map(move |entity| (entity, scale)))
    .collect();
    pops.into_iter()
        .map(|(entity, scale)| (entity, text_rect(&rig.world, entity, scale)))
        .collect()
}

#[test]
fn every_combination_of_result_texts_stays_apart_and_inside_the_left_margin() {
    let config = config();
    let half = view_size(&config) / 2.0;
    let view = Rect::from_center_half_size(Vec2::ZERO, half);
    let hold = Rect::from_center_size(hold_center(&config), Vec2::new(PANEL, HOLD_HEIGHT));
    let stats_top = stat_label_point(&config, 2).y + STAT_LABEL_FONT * TEXT_LINE_HEIGHT;
    let board_left = -5.0 * CELL;
    let mut checked = 0;
    for spin_kind in [TSpin::None, TSpin::Mini, TSpin::Full] {
        for lines in 0..=4usize {
            for back_to_back in [false, true] {
                for ren in [0, 1, 5, REN_LEVEL_MAX, 123, u32::MAX - 1] {
                    let mut rig = Rig::new();
                    rig.send(lock(
                        LockScore {
                            spin: spin_kind,
                            back_to_back: back_to_back && lines > 0,
                            ren: if lines > 0 { ren } else { 0 },
                            ..LockScore::default()
                        },
                        (22 - lines..22).collect(),
                    ));
                    rig.step(0);
                    let rects = result_rects(&mut rig);
                    for (a, (_, rect)) in rects.iter().enumerate() {
                        let name = format!("{spin_kind:?} {lines} {back_to_back} {ren}: {rect:?}");
                        assert!(view.contains(rect.min) && view.contains(rect.max), "{name}");
                        assert!(rect.max.x < board_left, "{name}");
                        assert!(rect.intersect(hold).is_empty(), "{name}");
                        assert!(rect.min.y > stats_top, "{name}");
                        for (_, other) in &rects[a + 1..] {
                            assert!(rect.intersect(*other).is_empty(), "{name} {other:?}");
                        }
                        // 右端は、統計と同じで、盤面側にそろう。
                        assert!((rect.max.x - (board_left - 40.0)).abs() < 0.01, "{name}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 300);
}

#[test]
fn result_rows_are_ordered_spin_clear_back_to_back_ren_from_the_top() {
    let config = config();
    let spin_y = result_point(&config, ResultRow::Spin).y;
    let clear_y = clear_label_point(&config).y;
    let b2b_y = result_point(&config, ResultRow::BackToBack).y;
    let ren_y = result_point(&config, ResultRow::Ren).y;
    assert!(spin_y > clear_y && clear_y > b2b_y && b2b_y > ren_y);
    // どの行も、右端がそろう。
    let x = clear_label_point(&config).x;
    for row in [ResultRow::Spin, ResultRow::BackToBack, ResultRow::Ren] {
        assert_eq!(result_point(&config, row).x, x);
    }
}

#[test]
fn all_new_texts_are_on_the_text_layer_and_scaled_back_by_the_transform() {
    let mut rig = Rig::new();
    rig.send(lock(
        LockScore {
            spin: TSpin::Full,
            back_to_back: true,
            ren: 4,
            perfect_clear: true,
            ..LockScore::default()
        },
        vec![20, 21],
    ));
    rig.step(0);
    let entities: Vec<Entity> = rig
        .world
        .query_filtered::<Entity, With<Text2d>>()
        .iter(&rig.world)
        .collect();
    assert_eq!(entities.len(), 5);
    for entity in entities {
        let transform = rig.world.get::<Transform>(entity).unwrap();
        assert_eq!(transform.translation.z, layer::TEXT);
        assert_eq!(transform.scale.x, transform.scale.y);
        assert!(transform.scale.x * TEXT_RASTER >= 1.0);
    }
    // 光と粒は、操作中のミノの下にある。
    assert!(layer::SPIN_LIGHT < layer::ACTIVE);
    assert!(layer::SPIN_LIGHT > layer::LOCKED);
}
