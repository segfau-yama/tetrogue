use super::fixtures::mino_at;
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::events::{LockResult, Locked};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::gui::components::{
    Display, Fade, Ghost, Lifetime, ResultLog, Smooth, Trauma, Velocity,
};
use crate::adapter_bevy::gui::style::{
    CELL, GHOST_ALPHA, HARD_DROP_TRAUMA, LINE_TRAUMA, SPIN_TRAUMA, cell_center,
};
use crate::adapter_bevy::gui::systems::effects::{labels, name};
use crate::adapter_bevy::gui::systems::{
    flash_system, ghost_setup_system, ghost_system, line_system, particle_system, result_system,
    shake_system, trail_system,
};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

/// 設定、プレイヤー(`Board`)、カメラ(`Trauma`)、結果の枠、ゴーストを持つ World。
fn world() -> World {
    let config = BoardConfig::load();
    let mut world = World::new();
    world.spawn(Board::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
    world.insert_resource(config);
    world.init_resource::<Messages<Locked>>();
    world.init_resource::<crate::adapter_bevy::gui::components::Textures>();
    world.spawn((Camera2d, Trauma::default()));
    world.spawn(ResultLog);
    world.run_system_once(ghost_setup_system).unwrap();
    world
}

/// 行 `rows`(消去前の番号)を消して固定した、O の `Locked`。
fn locked(rows: Vec<usize>, result: LockResult) -> Locked {
    let mino = mino_at(MinoKind::O, 38, 3);
    Locked {
        cells: mino.cells(),
        mino,
        rows,
        result,
    }
}

fn count<D: Component>(world: &mut World) -> usize {
    world.query_filtered::<(), With<D>>().iter(world).count()
}

fn trauma(world: &mut World) -> f32 {
    world.query::<&Trauma>().single(world).unwrap().value()
}

/// `locked` だけを読ませて、system を1回実行する。
fn run<M>(world: &mut World, system: impl IntoSystem<(), (), M>, locked: Locked) {
    world.resource_mut::<Messages<Locked>>().clear();
    world.write_message(locked);
    world.run_system_once(system).unwrap();
}

#[test]
fn labels_name_the_clear_the_spin_and_the_bonuses() {
    let of = |kind, result| Locked {
        mino: mino_at(kind, 0, 0),
        cells: vec![],
        rows: vec![],
        result,
    };
    let none = LockResult::default();
    assert!(labels(&of(MinoKind::O, none)).is_empty());
    let lines = |lines| LockResult { lines, ..none };
    assert_eq!(labels(&of(MinoKind::O, lines(1))), ["SINGLE"]);
    assert_eq!(labels(&of(MinoKind::O, lines(4))), ["TETRIS"]);
    let spin = LockResult { spin: true, ..none };
    assert_eq!(labels(&of(MinoKind::T, spin)), ["T-SPIN"]);
    let all = LockResult {
        spin: true,
        lines: 2,
        back_to_back: true,
        ren: 3,
        perfect_clear: true,
        points: 0,
    };
    assert_eq!(
        labels(&of(MinoKind::T, all)),
        ["PERFECT CLEAR", "T-SPIN DOUBLE", "BACK-TO-BACK", "REN 3"]
    );
}

#[test]
fn ghost_shows_the_landing_position_in_a_faint_color() {
    let config = BoardConfig::load();
    let mut world = world();
    world.spawn(mino_at(MinoKind::O, 20, 3));
    world.run_system_once(ghost_system).unwrap();
    let (ghost, visibility) = world
        .query_filtered::<(&Children, &Visibility), With<Ghost>>()
        .single(&world)
        .unwrap();
    assert_eq!(*visibility, Visibility::Inherited);
    let children = ghost.iter().collect::<Vec<_>>();
    let mut cells = children
        .iter()
        .map(|&child| {
            world
                .get::<Transform>(child)
                .unwrap()
                .translation
                .truncate()
        })
        .collect::<Vec<_>>();
    cells.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    // O は 3x3 の右上の 2x2。空の盤面では、行 39(最下段)とその上に落ちる。列は 4 と 5。
    let expected =
        [(39, 4), (38, 4), (39, 5), (38, 5)].map(|(i, j)| cell_center(&config, Index { i, j }));
    assert_eq!(cells, expected);
    let sprite = world.get::<Sprite>(children[0]).unwrap();
    assert_eq!(
        sprite.color,
        Display::from(MinoKind::O).0.with_alpha(GHOST_ALPHA)
    );
}

#[test]
fn ghost_updates_only_when_the_mino_or_board_changes_and_hides_without_a_moving_mino() {
    let mut world = world();
    let mino = world.spawn(mino_at(MinoKind::O, 20, 3)).id();
    let mut schedule = Schedule::default();
    schedule.add_systems(ghost_system);
    schedule.run(&mut world);
    let first = world
        .query_filtered::<&Children, With<Ghost>>()
        .single(&world)
        .unwrap()[0];
    // 手で動かした位置は、変化がなければ、そのまま残る。
    world.get_mut::<Transform>(first).unwrap().translation.x = 12345.0;
    schedule.run(&mut world);
    assert_eq!(
        world.get::<Transform>(first).unwrap().translation.x,
        12345.0
    );
    // ロックダウンの更新(位置と向きは同じ)でも、更新しない。
    *world.get_mut::<Mino>(mino).unwrap() = mino_at(MinoKind::O, 20, 3);
    schedule.run(&mut world);
    assert_eq!(
        world.get::<Transform>(first).unwrap().translation.x,
        12345.0
    );
    // 動くと、更新する。
    *world.get_mut::<Mino>(mino).unwrap() = mino_at(MinoKind::O, 20, 5);
    schedule.run(&mut world);
    assert_ne!(
        world.get::<Transform>(first).unwrap().translation.x,
        12345.0
    );
    // ゲームオーバーでは、隠す。
    let player = world
        .query_filtered::<Entity, With<Board>>()
        .single(&world)
        .unwrap();
    world.entity_mut(player).insert(GameOver);
    schedule.run(&mut world);
    let visibility = world
        .query_filtered::<&Visibility, With<Ghost>>()
        .single(&world)
        .unwrap();
    assert_eq!(*visibility, Visibility::Hidden);
}

#[test]
fn flash_covers_the_visible_locked_cells_and_fades() {
    let mut world = world();
    // 行 19(隠し行)から 20 に置いた O: 隠し行のマスには出さない。
    let mino = mino_at(MinoKind::O, 19, 3);
    let locked = Locked {
        cells: mino.cells(),
        mino,
        rows: vec![],
        result: LockResult::default(),
    };
    run(&mut world, flash_system, locked);
    let flashes = world
        .query_filtered::<(&Fade, &Lifetime, &Transform), With<Sprite>>()
        .iter(&world)
        .map(|(_, _, transform)| transform.translation.truncate())
        .collect::<Vec<_>>();
    assert_eq!(flashes.len(), 2);
    let config = BoardConfig::load();
    assert!(flashes.contains(&cell_center(&config, Index { i: 20, j: 4 })));
}

#[test]
fn line_clear_makes_a_bar_per_visible_cleared_row() {
    let mut world = world();
    run(
        &mut world,
        line_system,
        locked(
            vec![5, 38, 39],
            LockResult {
                lines: 3,
                ..default()
            },
        ),
    );
    // 隠し行(5)は出さない。
    let bars = world
        .query_filtered::<(&Sprite, &Transform), With<Lifetime>>()
        .iter(&world)
        .map(|(sprite, transform)| (sprite.custom_size.unwrap(), transform.translation.y))
        .collect::<Vec<_>>();
    let config = BoardConfig::load();
    assert_eq!(bars.len(), 2);
    assert!(bars.contains(&(
        Vec2::new(10.0 * CELL, CELL),
        cell_center(&config, Index { i: 39, j: 0 }).y
    )));
}

#[test]
fn particles_come_from_locked_cells_and_cleared_rows() {
    let mut world = world();
    run(
        &mut world,
        particle_system,
        locked(
            vec![39],
            LockResult {
                lines: 1,
                ..default()
            },
        ),
    );
    // 固定した4マス × 2 と、消えた1行の10マス × 3。
    assert_eq!(count::<Velocity>(&mut world), 4 * 2 + 10 * 3);
    // すべて、寿命と不透明度の減衰を持つ。
    assert_eq!(
        world
            .query_filtered::<(), (With<Velocity>, With<Lifetime>, With<Fade>)>()
            .iter(&world)
            .count(),
        38
    );
}

#[test]
fn shake_grows_with_lines_spin_and_perfect_clear() {
    let mut world = world();
    run(
        &mut world,
        shake_system,
        locked(vec![], LockResult::default()),
    );
    assert_eq!(trauma(&mut world), 0.0);
    run(
        &mut world,
        shake_system,
        locked(
            vec![],
            LockResult {
                lines: 1,
                ..default()
            },
        ),
    );
    assert_eq!(trauma(&mut world), LINE_TRAUMA[1]);
    run(
        &mut world,
        shake_system,
        locked(
            vec![],
            LockResult {
                lines: 2,
                spin: true,
                ..default()
            },
        ),
    );
    assert_eq!(
        trauma(&mut world),
        LINE_TRAUMA[1] + LINE_TRAUMA[2] + SPIN_TRAUMA
    );
    // 上限は 1。
    run(
        &mut world,
        shake_system,
        locked(
            vec![],
            LockResult {
                lines: 4,
                perfect_clear: true,
                ..default()
            },
        ),
    );
    assert_eq!(trauma(&mut world), 1.0);
}

#[test]
fn result_texts_are_added_to_the_log_with_a_lifetime() {
    let mut world = world();
    run(
        &mut world,
        result_system,
        locked(
            vec![39],
            LockResult {
                lines: 1,
                ren: 2,
                ..default()
            },
        ),
    );
    let log = world
        .query_filtered::<&Children, With<ResultLog>>()
        .single(&world)
        .unwrap();
    let texts = log
        .iter()
        .map(|child| world.get::<Text>(child).unwrap().0.clone())
        .collect::<Vec<_>>();
    assert_eq!(texts, ["SINGLE", "REN 2"]);
    assert!(
        log.iter()
            .all(|child| world.get::<Lifetime>(child).is_some())
    );
    // 何も起きない固定では、出さない。
    run(
        &mut world,
        result_system,
        locked(vec![], LockResult::default()),
    );
    assert_eq!(
        world
            .query_filtered::<&Children, With<ResultLog>>()
            .single(&world)
            .unwrap()
            .len(),
        2
    );
}

/// 目標を `previous` から `target` に変えた、操作中の O。
fn dropped(world: &mut World, previous: Vec3, target: Vec3) -> Entity {
    let smooth = Smooth::new(previous, 1.0).retargeted(target, 1.0);
    world
        .spawn((
            mino_at(MinoKind::O, 38, 3),
            Display::from(MinoKind::O),
            smooth,
        ))
        .id()
}

#[test]
fn trail_follows_a_large_drop_and_adds_trauma() {
    let config = BoardConfig::load();
    let mut world = world();
    let landed = cell_center(&config, Index { i: 38, j: 3 }).extend(5.0);
    dropped(
        &mut world,
        landed + Vec3::new(0.0, 10.0 * CELL, 0.0),
        landed,
    );
    world.run_system_once(trail_system).unwrap();
    // O は2列。列ごとに1枚。
    let trails = world
        .query_filtered::<(&Sprite, &Transform), With<Lifetime>>()
        .iter(&world)
        .map(|(sprite, transform)| {
            (
                sprite.custom_size.unwrap(),
                transform.translation.truncate(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(trails.len(), 2);
    // 着地した一番上のマスから、10マス上までを覆う。
    let top = cell_center(&config, Index { i: 38, j: 4 });
    assert!(trails.contains(&(
        Vec2::new(CELL, 11.0 * CELL),
        top + Vec2::new(0.0, 5.0 * CELL)
    )));
    assert_eq!(trauma(&mut world), HARD_DROP_TRAUMA);
}

#[test]
fn trail_is_not_made_for_small_drops_sideways_jumps_or_other_states() {
    let mut world = world();
    let base = Vec3::new(0.0, 0.0, 5.0);
    // 1マスだけ落ちた。
    dropped(&mut world, base + Vec3::Y * CELL, base);
    // 横に大きく動いた(Next から出てきたときなど)。
    dropped(&mut world, base + Vec3::new(600.0, 800.0, 0.0), base);
    // 操作中ではない。
    let next = dropped(&mut world, base + Vec3::Y * 800.0, base);
    *world.get_mut::<Mino>(next).unwrap() =
        crate::adapter_bevy::gui::tests::fixtures::held(MinoKind::O, false);
    world.run_system_once(trail_system).unwrap();
    assert_eq!(count::<Lifetime>(&mut world), 0);
    assert_eq!(trauma(&mut world), 0.0);
}

#[test]
fn trail_follows_a_hard_drop_that_locks_in_the_same_update() {
    let config = BoardConfig::load();
    let mut world = world();
    let mut schedule = Schedule::default();
    schedule.add_systems(trail_system);
    // 前の更新で、操作中のミノは、行 20 にいた。
    let moving = mino_at(MinoKind::O, 20, 3);
    let start = cell_center(&config, moving.index()).extend(5.0);
    let entity = world
        .spawn((moving, Display::from(MinoKind::O), Smooth::new(start, 1.0)))
        .id();
    schedule.run(&mut world);
    assert_eq!(count::<Lifetime>(&mut world), 0);
    // ハードドロップで、同じ更新に固定され、Entity は消える。
    world.despawn(entity);
    world.write_message(locked(vec![], LockResult::default()));
    schedule.run(&mut world);
    assert_eq!(count::<Lifetime>(&mut world), 2);
    assert_eq!(trauma(&mut world), HARD_DROP_TRAUMA);
    // 固定のたびに出るわけではない。操作中のミノがいないので、次の固定では出ない。
    world.write_message(locked(vec![], LockResult::default()));
    schedule.run(&mut world);
    assert_eq!(count::<Lifetime>(&mut world), 2);
}

#[test]
fn trail_is_not_made_when_the_mino_locks_where_it_was() {
    let config = BoardConfig::load();
    let mut world = world();
    let mut schedule = Schedule::default();
    schedule.add_systems(trail_system);
    let moving = mino_at(MinoKind::O, 38, 3);
    let start = cell_center(&config, moving.index()).extend(5.0);
    let entity = world
        .spawn((moving, Display::from(MinoKind::O), Smooth::new(start, 1.0)))
        .id();
    schedule.run(&mut world);
    world.despawn(entity);
    world.write_message(locked(vec![], LockResult::default()));
    schedule.run(&mut world);
    assert_eq!(count::<Lifetime>(&mut world), 0);
}

#[test]
fn every_kind_has_its_display_name() {
    let names = MinoKind::ALL.map(name);
    assert_eq!(names, ["I", "O", "T", "S", "Z", "J", "L"]);
    // `MinoKind::ALL` の順に関わらず、種類ごとに対応する。
    assert_eq!(name(MinoKind::T), "T");
    assert_eq!(name(MinoKind::S), "S");
}
