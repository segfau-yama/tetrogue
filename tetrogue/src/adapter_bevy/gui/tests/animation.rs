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
        .spawn((Smooth::new(target), Transform::from_xyz(0.0, 0.0, 5.0)))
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
        .spawn((Smooth::new(target), Transform::from_xyz(0.0, 0.0, 3.0)))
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
        .spawn((Smooth::new(Vec3::ZERO), Transform::default()))
        .id();
    for target in [Vec3::new(80.0, 0.0, 0.0), Vec3::new(-80.0, 0.0, 0.0)] {
        *world.get_mut::<Smooth>(entity).unwrap() = Smooth::new(target);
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
        .spawn((Smooth::new(Vec3::X), Transform::from_translation(Vec3::X)))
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
