use crate::fixtures::{LIMITS, battle_app, grant_all, title_app};
use bevy::prelude::*;
use tetrogue::game::shared::component::{Limit, Price, Relic};

#[test]
fn 値段は_持っている数に比例して上がる() {
    let price = Price::new(100);
    assert_eq!(price.for_next(0), 100);
    assert_eq!(price.for_next(1), 200);
    assert_eq!(price.for_next(5), 600);
}

#[test]
fn 値段は_あふれたら最大で止まる() {
    assert_eq!(Price::new(u64::MAX).for_next(3), u64::MAX);
}

#[test]
fn レリックの定義には_すべて値段がある() {
    let mut app = title_app();
    let world = app.world_mut();
    let definitions = world
        .query_filtered::<(&Name, Has<Price>), (With<Relic>, With<Limit>)>()
        .iter(world)
        .map(|(name, priced)| (name.as_str().to_string(), priced))
        .collect::<Vec<_>>();
    assert_eq!(definitions.len(), LIMITS.len());
    for (name, priced) in definitions {
        assert!(priced, "値段がない: {name}");
    }
}

#[test]
fn 持っている1つには_値段が付かない() {
    use tetrogue::game::shared::component::InstanceOf;
    let mut app = battle_app(1);
    grant_all(&mut app, &[("next", 2)]);
    let world = app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), (With<InstanceOf>, With<Price>)>()
            .iter(world)
            .count(),
        0
    );
}
