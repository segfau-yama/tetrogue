use crate::adapter_bevy::gui::components::Smooth;
use crate::adapter_bevy::gui::systems::smooth_system;
use bevy::prelude::*;
use std::time::Duration;

/// 指定した時間だけ進む `Time` を持つ World。
fn step(world: &mut World, schedule: &mut Schedule, millis: u64) {
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    schedule.run(world);
}

fn setup() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::<()>::default());
    let mut schedule = Schedule::default();
    schedule.add_systems(smooth_system);
    (world, schedule)
}

#[test]
fn smooth_moves_toward_the_target_without_overshooting() {
    let (mut world, mut schedule) = setup();
    let target = Vec3::new(80.0, -160.0, 5.0);
    let entity = world
        .spawn((Smooth::new(target, 1.0), Transform::from_xyz(0.0, 0.0, 5.0)))
        .id();
    step(&mut world, &mut schedule, 16);
    let after_one = world.get::<Transform>(entity).unwrap().translation;
    // 1フレームで、目標に向かって進むが、まだ着かない。
    assert!(after_one.x > 0.0 && after_one.x < target.x);
    assert!(after_one.y < 0.0 && after_one.y > target.y);
    assert_eq!(after_one.z, 5.0);
}

#[test]
fn smooth_converges_to_the_target_within_a_short_time() {
    let (mut world, mut schedule) = setup();
    let target = Vec3::new(0.0, -80.0, 3.0);
    let entity = world
        .spawn((Smooth::new(target, 1.0), Transform::from_xyz(0.0, 0.0, 3.0)))
        .id();
    // 1マスの移動は 100 ミリ秒(6フレーム強)で追いつく。
    for _ in 0..7 {
        step(&mut world, &mut schedule, 16);
    }
    assert_eq!(world.get::<Transform>(entity).unwrap().translation, target);
}

#[test]
fn smooth_follows_a_target_that_moves_again() {
    let (mut world, mut schedule) = setup();
    let entity = world
        .spawn((Smooth::new(Vec3::ZERO, 1.0), Transform::default()))
        .id();
    for target in [Vec3::new(80.0, 0.0, 0.0), Vec3::new(-80.0, 0.0, 0.0)] {
        *world.get_mut::<Smooth>(entity).unwrap() = Smooth::new(target, 1.0);
        for _ in 0..30 {
            step(&mut world, &mut schedule, 16);
        }
        assert_eq!(world.get::<Transform>(entity).unwrap().translation, target);
    }
}

#[test]
fn smooth_leaves_a_settled_transform_unchanged() {
    let (mut world, mut schedule) = setup();
    let entity = world
        .spawn((
            Smooth::new(Vec3::X, 1.0),
            Transform::from_translation(Vec3::X),
        ))
        .id();
    step(&mut world, &mut schedule, 16);
    // 追いついたあとは、`Transform` を書き換えない(変更を検出させない)。
    world.clear_trackers();
    step(&mut world, &mut schedule, 16);
    let changed = world
        .query_filtered::<Entity, Changed<Transform>>()
        .iter(&world)
        .count();
    assert_eq!(changed, 0);
    assert!(world.get::<Transform>(entity).is_some());
}

mod components {
    use crate::adapter_bevy::gui::components::{Fade, Scale, Smooth, Trauma, Velocity};
    use bevy::prelude::*;

    #[test]
    fn look_reports_only_changes() {
        use super::super::fixtures::mino_at;
        use crate::adapter_bevy::core::models::mino::MinoKind;
        use crate::adapter_bevy::gui::components::Look;
        let mut look = Look::default();
        assert!(look.update(mino_at(MinoKind::O, 20, 3)));
        assert!(!look.update(mino_at(MinoKind::O, 20, 3)));
        assert!(look.update(mino_at(MinoKind::O, 21, 3)));
    }

    #[test]
    fn smooth_remembers_the_previous_target_only_when_the_position_changes() {
        let a = Smooth::new(Vec3::ZERO, 1.0);
        let b = a.retargeted(Vec3::new(0.0, -800.0, 0.0), 1.0);
        assert_eq!(b.previous(), Vec3::ZERO);
        // 位置が同じで、大きさだけが変わるときは、飛んでいない。
        let c = b.retargeted(b.target(), 0.5);
        assert_eq!(c.previous(), c.target());
        assert_eq!(c.scale(), 0.5);
    }

    #[test]
    fn fade_holds_then_decreases_to_zero() {
        let fade = Fade::new(0.8, 0.5);
        assert_eq!(fade.alpha_at(0.0), 0.8);
        assert_eq!(fade.alpha_at(0.5), 0.8);
        assert!((fade.alpha_at(0.75) - 0.4).abs() < 1e-6);
        assert_eq!(fade.alpha_at(1.0), 0.0);
    }

    #[test]
    fn scale_interpolates_each_axis() {
        let scale = Scale::new(Vec2::ONE, Vec2::new(1.0, 0.0));
        assert_eq!(scale.at(0.5), Vec2::new(1.0, 0.5));
        assert_eq!(scale.at(2.0), Vec2::new(1.0, 0.0));
    }

    #[test]
    fn velocity_accelerates() {
        let mut velocity = Velocity::new(Vec2::new(100.0, 0.0), Vec2::new(0.0, -10.0));
        assert_eq!(velocity.step(1.0), Vec2::new(100.0, -10.0));
        assert_eq!(velocity.value(), Vec2::new(100.0, -10.0));
    }

    #[test]
    fn trauma_is_clamped_between_zero_and_one() {
        let mut trauma = Trauma::default();
        trauma.add(0.7);
        trauma.add(0.7);
        assert_eq!(trauma.value(), 1.0);
        trauma.decay(5.0);
        assert_eq!(trauma.value(), 0.0);
    }
}

mod systems {
    use super::{setup, step};
    use crate::adapter_bevy::gui::components::{Fade, Lifetime, Scale, Smooth, Trauma, Velocity};
    use crate::adapter_bevy::gui::style::{SHAKE_OFFSET, TRAUMA_DECAY};
    use crate::adapter_bevy::gui::systems::{
        fade_system, lifetime_system, scale_system, trauma_system, velocity_system,
    };
    use bevy::prelude::*;

    /// 演出の system(Plugin と同じ並び)。
    fn effects() -> (World, Schedule) {
        let (world, _) = setup();
        let mut schedule = Schedule::default();
        schedule.add_systems((velocity_system, scale_system, fade_system, lifetime_system).chain());
        (world, schedule)
    }

    #[test]
    fn smooth_scale_converges_too() {
        let (mut world, mut schedule) = setup();
        let entity = world
            .spawn((Smooth::new(Vec3::ZERO, 0.5), Transform::default()))
            .id();
        step(&mut world, &mut schedule, 16);
        let scale = world.get::<Transform>(entity).unwrap().scale.x;
        assert!(scale < 1.0 && scale > 0.5);
        for _ in 0..20 {
            step(&mut world, &mut schedule, 16);
        }
        assert_eq!(
            world.get::<Transform>(entity).unwrap().scale,
            Vec3::new(0.5, 0.5, 1.0)
        );
    }

    #[test]
    fn lifetime_despawns_the_entity_and_its_children_when_finished() {
        let (mut world, mut schedule) = effects();
        let child = world.spawn_empty().id();
        let entity = world.spawn(Lifetime::new(0.1)).add_child(child).id();
        step(&mut world, &mut schedule, 50);
        assert!(world.get_entity(entity).is_ok());
        step(&mut world, &mut schedule, 60);
        assert!(world.get_entity(entity).is_err());
        assert!(world.get_entity(child).is_err());
    }

    #[test]
    fn fade_lowers_the_alpha_of_sprites_and_texts_with_the_lifetime() {
        let (mut world, mut schedule) = effects();
        let sprite = world
            .spawn((
                Sprite::from_color(Color::WHITE, Vec2::ONE),
                Lifetime::new(1.0),
                Fade::new(0.8, 0.0),
            ))
            .id();
        let text = world
            .spawn((
                TextColor(Color::WHITE),
                Lifetime::new(1.0),
                Fade::new(1.0, 0.5),
            ))
            .id();
        // 寿命を進める前の割合で動くので、時間を進めずに、もう1回動かす。
        step(&mut world, &mut schedule, 500);
        step(&mut world, &mut schedule, 0);
        let alpha = |world: &World| {
            (
                world.get::<Sprite>(sprite).unwrap().color.alpha(),
                world.get::<TextColor>(text).unwrap().0.alpha(),
            )
        };
        let (sprite_alpha, text_alpha) = alpha(&world);
        assert!((sprite_alpha - 0.4).abs() < 1e-3);
        // 文字は、寿命の半分まで保つ。
        assert_eq!(text_alpha, 1.0);
        step(&mut world, &mut schedule, 400);
        step(&mut world, &mut schedule, 0);
        let (sprite_alpha, text_alpha) = alpha(&world);
        assert!(sprite_alpha < 0.1 && text_alpha < 0.3);
    }

    #[test]
    fn scale_follows_the_lifetime() {
        let (mut world, mut schedule) = effects();
        let entity = world
            .spawn((
                Transform::default(),
                Lifetime::new(1.0),
                Scale::new(Vec2::ONE, Vec2::new(1.0, 0.0)),
            ))
            .id();
        step(&mut world, &mut schedule, 500);
        step(&mut world, &mut schedule, 0);
        let scale = world.get::<Transform>(entity).unwrap().scale;
        assert!((scale.y - 0.5).abs() < 1e-3 && scale.x == 1.0);
    }

    #[test]
    fn velocity_moves_the_transform() {
        let (mut world, mut schedule) = effects();
        let entity = world
            .spawn((
                Transform::default(),
                Velocity::new(Vec2::new(100.0, 0.0), Vec2::ZERO),
            ))
            .id();
        step(&mut world, &mut schedule, 500);
        assert!((world.get::<Transform>(entity).unwrap().translation.x - 50.0).abs() < 1e-3);
    }

    #[test]
    fn trauma_shakes_the_camera_and_settles() {
        let (mut world, _) = setup();
        let mut schedule = Schedule::default();
        schedule.add_systems(trauma_system);
        let camera = world.spawn((Transform::default(), Trauma::default())).id();
        // 強さが 0 のときは、揺れない。
        step(&mut world, &mut schedule, 16);
        assert_eq!(
            world.get::<Transform>(camera).unwrap().translation,
            Vec3::ZERO
        );
        world.get_mut::<Trauma>(camera).unwrap().add(1.0);
        let mut moved = false;
        for _ in 0..10 {
            step(&mut world, &mut schedule, 16);
            let offset = world
                .get::<Transform>(camera)
                .unwrap()
                .translation
                .truncate();
            assert!(offset.x.abs() <= SHAKE_OFFSET && offset.y.abs() <= SHAKE_OFFSET);
            moved |= offset != Vec2::ZERO;
        }
        assert!(moved);
        // 強さが減って 0 になると、元の位置に戻る。
        let frames = (1.0 / TRAUMA_DECAY / 0.016) as usize + 2;
        for _ in 0..frames {
            step(&mut world, &mut schedule, 16);
        }
        assert_eq!(world.get::<Trauma>(camera).unwrap().value(), 0.0);
        assert_eq!(
            world.get::<Transform>(camera).unwrap().translation,
            Vec3::ZERO
        );
    }
}
