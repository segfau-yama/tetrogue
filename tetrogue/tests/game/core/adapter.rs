use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::adapter::{Active, ActiveMino, ActiveMinoReadOnly};
use tetrogue::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};

#[derive(Resource, Default)]
struct NextWrite(Option<Mino>);

#[derive(Resource, Default, Debug, PartialEq, Eq)]
struct ChangedFlags {
    kind: bool,
    index: bool,
    direction: bool,
    lock_down: bool,
}

fn write_system(mut next: ResMut<NextWrite>, mut active: Single<ActiveMino>) {
    if let Some(mino) = next.0.take() {
        active.set(mino);
    }
}

fn observe_changed_system(
    mut flags: ResMut<ChangedFlags>,
    kind: Query<(), (With<Active>, Changed<MinoKind>)>,
    index: Query<(), (With<Active>, Changed<Index>)>,
    direction: Query<(), (With<Active>, Changed<Direction>)>,
    lock_down: Query<(), (With<Active>, Changed<LockDownState>)>,
) {
    *flags = ChangedFlags {
        kind: !kind.is_empty(),
        index: !index.is_empty(),
        direction: !direction.is_empty(),
        lock_down: !lock_down.is_empty(),
    };
}

#[test]
fn active_mino_は_active_の付いた_entity_だけを読み取れる() {
    let mut world = World::new();
    let expected_lock_down = LockDownState::new(
        4,
        Duration::from_millis(500),
        Duration::from_millis(500),
        Some(Direction::North),
        19,
        4,
    );
    let expected = Mino::from((
        MinoKind::T,
        Index { i: 19, j: 3 },
        Direction::East,
        expected_lock_down,
    ));
    world.spawn((
        Active,
        MinoKind::T,
        Index { i: 19, j: 3 },
        Direction::East,
        expected_lock_down,
    ));
    // `Active` がない Entity には一致しない。
    world.spawn((
        MinoKind::I,
        Index { i: 0, j: 0 },
        Direction::North,
        LockDownState::new(0, Duration::ZERO, Duration::ZERO, None, 0, 0),
    ));

    let read_only = world
        .query::<ActiveMinoReadOnly>()
        .iter(&world)
        .map(|item| item.mino())
        .collect::<Vec<_>>();
    assert_eq!(read_only, vec![expected]);

    let mutable = world
        .query::<ActiveMino>()
        .iter(&world)
        .map(|item| item.mino())
        .collect::<Vec<_>>();
    assert_eq!(mutable, vec![expected]);
}

#[test]
fn set_は変わった部品だけを_changed_にし_同じ値ではどれも_changed_にしない() {
    let mut app = App::new();
    app.init_resource::<NextWrite>();
    app.init_resource::<ChangedFlags>();
    app.add_systems(Update, (write_system, observe_changed_system).chain());

    let initial_lock_down = LockDownState::new(
        4,
        Duration::from_millis(500),
        Duration::from_millis(500),
        None,
        19,
        4,
    );
    app.world_mut().spawn((
        Active,
        MinoKind::T,
        Index { i: 19, j: 3 },
        Direction::North,
        initial_lock_down,
    ));
    // 初回の更新で追加時の `Changed` を消化する。
    app.update();

    // `LockDownState` だけを変えて書き戻す。
    let ticked_lock_down = LockDownState::new(
        4,
        Duration::from_millis(484),
        Duration::from_millis(500),
        None,
        19,
        4,
    );
    let ticked = Mino::from((
        MinoKind::T,
        Index { i: 19, j: 3 },
        Direction::North,
        ticked_lock_down,
    ));
    app.world_mut().resource_mut::<NextWrite>().0 = Some(ticked);
    app.update();
    assert_eq!(
        *app.world().resource::<ChangedFlags>(),
        ChangedFlags {
            kind: false,
            index: false,
            direction: false,
            lock_down: true,
        }
    );

    // 同じ `Mino` を書き戻すと、どの部品も `Changed` にならない。
    app.world_mut().resource_mut::<NextWrite>().0 = Some(ticked);
    app.update();
    assert_eq!(
        *app.world().resource::<ChangedFlags>(),
        ChangedFlags {
            kind: false,
            index: false,
            direction: false,
            lock_down: false,
        }
    );
}
