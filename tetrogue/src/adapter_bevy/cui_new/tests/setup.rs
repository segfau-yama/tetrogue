use super::fixtures::mino_at;
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind};
use crate::adapter_bevy::cui_new::components::Display;
use crate::adapter_bevy::cui_new::systems::display_system;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

#[test]
fn display_system_adds_display_of_the_kind_to_new_minos() {
    let mut world = World::new();
    let minos = MinoKind::ALL.map(|kind| world.spawn(mino_at(kind, 0, 0)).id());
    world.run_system_once(display_system).unwrap();
    for (kind, entity) in MinoKind::ALL.into_iter().zip(minos) {
        assert_eq!(world.get::<Display>(entity), Some(&Display::from(kind)));
    }
}

#[test]
fn display_system_does_not_touch_minos_it_has_already_seen() {
    let mut schedule = Schedule::default();
    schedule.add_systems(display_system);
    let mut world = World::new();
    let entity = world.spawn(mino_at(MinoKind::T, 0, 0)).id();
    schedule.run(&mut world);
    // 次の更新では、追加されたミノがないので、付け直さない。
    world.entity_mut(entity).insert(Display('x'));
    schedule.run(&mut world);
    assert_eq!(world.get::<Display>(entity), Some(&Display('x')));
    // 新しく追加されたミノには、付く。
    let added = world.spawn(mino_at(MinoKind::O, 0, 0)).id();
    schedule.run(&mut world);
    assert_eq!(world.get::<Display>(added), Some(&Display('O')));
    assert_eq!(world.get::<Display>(entity), Some(&Display('x')));
    assert_eq!(world.query::<&Mino>().iter(&world).count(), 2);
}
