use super::fixtures::mino_at;
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::events::{LockResult, Locked};
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::gui::components::Stats;
use crate::adapter_bevy::gui::systems::stats_system;
use bevy::prelude::*;
use std::time::Duration;

fn locked() -> Locked {
    let mino = mino_at(MinoKind::O, 38, 3);
    Locked {
        cells: mino.cells(),
        mino,
        rows: vec![],
        result: LockResult::default(),
    }
}

fn setup() -> (World, Schedule, Entity) {
    let mut world = World::new();
    world.insert_resource(Time::<()>::default());
    world.init_resource::<Messages<Locked>>();
    let stats = world.spawn(Stats::default()).id();
    let mut schedule = Schedule::default();
    schedule.add_systems(stats_system);
    (world, schedule, stats)
}

fn step(world: &mut World, schedule: &mut Schedule, millis: u64) {
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    schedule.run(world);
}

#[test]
fn time_advances_and_each_lock_counts_one_piece() {
    let (mut world, mut schedule, stats) = setup();
    step(&mut world, &mut schedule, 500);
    world.write_message(locked());
    world.write_message(locked());
    step(&mut world, &mut schedule, 500);
    let stats = *world.get::<Stats>(stats).unwrap();
    assert_eq!(stats.elapsed(), Duration::from_secs(1));
    assert_eq!(stats.pieces(), 2);
    assert_eq!(stats.pps(), 2.0);
}

#[test]
fn pps_is_zero_before_any_time_passes() {
    assert_eq!(Stats::default().pps(), 0.0);
}

#[test]
fn time_stops_after_game_over() {
    let (mut world, mut schedule, stats) = setup();
    step(&mut world, &mut schedule, 1000);
    world.spawn(GameOver);
    step(&mut world, &mut schedule, 1000);
    assert_eq!(
        world.get::<Stats>(stats).unwrap().elapsed(),
        Duration::from_secs(1)
    );
}
