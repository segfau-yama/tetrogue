use super::fixtures::{held, mino_at, next};
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::components::{
    Cell, Display, Field, GameOverCover, Smooth, Stat, StatText, Textures,
};
use crate::adapter_bevy::gui::style::{
    CELL, DIM, MINI_CELL, Z_ACTIVE, cell_center, design_size, hold_slot, next_slot,
};
use crate::adapter_bevy::gui::systems::{
    background_setup_system, board_system, camera_setup_system, field_setup_system,
    game_over_system, hud_setup_system, mino_system, panel_setup_system, score_system,
    spawn_system, stats_setup_system, stats_text_system, ui_scale_system,
};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use num_complex::Complex;

/// 起動時の Entity と、プレイヤー(`Board`・`ScoreBoard`)と、ミノを持つ World。
fn world(minos: Vec<Mino>) -> World {
    let config = BoardConfig::load();
    let mut world = World::new();
    world.spawn((
        Board::new(config.width, config.visible_rows, config.hidden_rows),
        ScoreBoard::default(),
    ));
    world.insert_resource(config);
    world.init_resource::<UiScale>();
    world.init_resource::<Textures>();
    world.run_system_once(background_setup_system).unwrap();
    world.run_system_once(stats_setup_system).unwrap();
    world.run_system_once(camera_setup_system).unwrap();
    world.run_system_once(field_setup_system).unwrap();
    world.run_system_once(panel_setup_system).unwrap();
    world.run_system_once(hud_setup_system).unwrap();
    for mino in minos {
        world.spawn(mino);
    }
    world
}

/// 状態を画面に反映する system(Plugin と同じ並び)。
fn sync() -> Schedule {
    let mut schedule = Schedule::default();
    schedule.add_systems((
        ui_scale_system,
        board_system,
        (spawn_system, mino_system).chain(),
        score_system,
        stats_text_system,
        game_over_system,
    ));
    schedule
}

fn config() -> BoardConfig {
    BoardConfig::load()
}

fn cell_color(world: &mut World, i: i32, j: i32) -> Color {
    world
        .query::<(&Cell, &Sprite)>()
        .iter(world)
        .find(|(cell, _)| cell.index() == Index { i, j })
        .map(|(_, sprite)| sprite.color)
        .unwrap()
}

fn mino_entity(world: &mut World, kind: MinoKind) -> Entity {
    world
        .query::<(Entity, &Mino)>()
        .iter(world)
        .find(|(_, mino)| mino.kind() == kind)
        .map(|(entity, _)| entity)
        .unwrap()
}

/// ミノの子のスプライトの(位置、色、可視)。
fn blocks(world: &mut World, mino: Entity) -> Vec<(Vec2, Color, Visibility)> {
    let children = world
        .get::<Children>(mino)
        .unwrap()
        .iter()
        .collect::<Vec<_>>();
    children
        .into_iter()
        .map(|child| {
            (
                world
                    .get::<Transform>(child)
                    .unwrap()
                    .translation
                    .truncate(),
                world.get::<Sprite>(child).unwrap().color,
                *world.get::<Visibility>(child).unwrap(),
            )
        })
        .collect()
}

#[test]
fn display_is_a_color_per_kind() {
    let colors = MinoKind::ALL.map(|kind| Display::from(kind).0);
    for (i, a) in colors.iter().enumerate() {
        assert_ne!(*a, Color::NONE);
        assert!(colors[i + 1..].iter().all(|b| a != b));
    }
}

#[test]
fn display_of_cell_is_transparent_gray_or_kind_color() {
    assert_eq!(Display::from(Complex::new(0, 0)).0, Color::NONE);
    let garbage = Display::from(Complex::new(GARBAGE, 0));
    // 知らない値は、せり上がりと同じ。
    assert_eq!(Display::from(Complex::new(GARBAGE + 1, 0)), garbage);
    for kind in MinoKind::ALL {
        assert_eq!(
            Display::from(Complex::new(kind.id(), 0)),
            Display::from(kind)
        );
        assert_ne!(Display::from(kind), garbage);
    }
}

#[test]
fn setup_creates_the_field_with_one_sprite_per_visible_cell() {
    let mut world = world(vec![]);
    let config = config();
    assert_eq!(world.query::<&Field>().iter(&world).count(), 1);
    assert_eq!(world.query::<&Camera2d>().iter(&world).count(), 1);
    let cells = world
        .query::<&Cell>()
        .iter(&world)
        .map(|cell| cell.index())
        .collect::<Vec<_>>();
    // 見える行(隠し行の次の行から)だけ。
    assert_eq!(cells.len(), config.width * config.visible_rows);
    assert!(
        cells
            .iter()
            .all(|index| index.i >= config.hidden_rows as i32)
    );
    // 左上のセルは、盤面の左上。
    let field = world
        .query_filtered::<Entity, With<Field>>()
        .single(&world)
        .unwrap();
    let top_left = world
        .query::<(&Cell, &Transform, &ChildOf)>()
        .iter(&world)
        .find(|(cell, _, _)| cell.index() == Index { i: 20, j: 0 })
        .map(|(_, transform, parent)| (transform.translation.truncate(), parent.parent()))
        .unwrap();
    assert_eq!(top_left, (Vec2::new(-360.0, 760.0), field));
}

#[test]
fn setup_creates_the_hud_with_a_hidden_game_over_cover() {
    let mut world = world(vec![]);
    let mut labels = world
        .query::<&Text>()
        .iter(&world)
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    labels.sort();
    assert_eq!(
        labels,
        [
            "0",
            "0",
            "0",
            "0.00",
            "0:00",
            "1",
            "GAME OVER",
            "HOLD",
            "LEVEL",
            "LINES",
            "NEXT",
            "PIECES",
            "PPS",
            "SCORE",
            "TIME"
        ]
    );
    // 文字には影が付く。
    assert_eq!(
        world.query::<(&Text, &TextShadow)>().iter(&world).count(),
        15
    );
    let cover = world
        .query_filtered::<&Visibility, With<GameOverCover>>()
        .single(&world)
        .unwrap();
    assert_eq!(*cover, Visibility::Hidden);
    assert_eq!(world.query::<&StatText>().iter(&world).count(), 6);
}

#[test]
fn board_system_colors_visible_cells_and_only_when_the_board_changes() {
    let config = config();
    let mut world = world(vec![]);
    let mut schedule = sync();
    schedule.run(&mut world);
    assert_eq!(cell_color(&mut world, 39, 0), Color::NONE);

    // 隠し行(19)は描かない。見える最下段の左端(39)は描く。
    let mut rows = Board::new(config.width, config.visible_rows, config.hidden_rows)
        .rows()
        .to_vec();
    rows[19][0] = Complex::new(MinoKind::I.id(), 0);
    rows[39][0] = Complex::new(GARBAGE, 0);
    rows[39][1] = Complex::new(MinoKind::T.id(), 0);
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() =
        Board::from_rows(rows, config.hidden_rows);
    schedule.run(&mut world);
    assert_eq!(
        cell_color(&mut world, 39, 0),
        Display::from(Complex::new(GARBAGE, 0)).0
    );
    assert_eq!(cell_color(&mut world, 39, 1), Display::from(MinoKind::T).0);
    assert_eq!(world.query::<&Cell>().iter(&world).count(), 200);

    // `Board` が変わらなければ、セルは更新されない(手で変えた色が、そのまま残る)。
    let red = Color::srgb(1.0, 0.0, 0.0);
    for (cell, mut sprite) in world.query::<(&Cell, &mut Sprite)>().iter_mut(&mut world) {
        if cell.index() == (Index { i: 39, j: 0 }) {
            sprite.color = red;
        }
    }
    schedule.run(&mut world);
    assert_eq!(cell_color(&mut world, 39, 0), red);
    // `Board` が変われば、戻る。
    world
        .query::<&mut Board>()
        .single_mut(&mut world)
        .unwrap()
        .set_changed();
    schedule.run(&mut world);
    assert_eq!(
        cell_color(&mut world, 39, 0),
        Display::from(Complex::new(GARBAGE, 0)).0
    );
}

#[test]
fn spawn_gives_each_new_mino_a_display_and_four_blocks_at_its_target() {
    let config = config();
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    sync().run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    assert_eq!(world.get::<Display>(o), Some(&Display::from(MinoKind::O)));
    // 出現した直後は、目標に直接置く(原点から滑ってこない)。
    let target = cell_center(&config, Index { i: 20, j: 3 }).extend(Z_ACTIVE);
    assert_eq!(world.get::<Smooth>(o).unwrap().target(), target);
    assert_eq!(world.get::<Transform>(o).unwrap().translation, target);
    let shape = blocks(&mut world, o);
    assert_eq!(shape.len(), 4);
    let mut offsets = shape.iter().map(|(offset, ..)| *offset).collect::<Vec<_>>();
    offsets.sort_by(|a, b| a.x.total_cmp(&b.x).then(b.y.total_cmp(&a.y)));
    assert_eq!(
        offsets,
        [
            // O は 3x3 の行列の、右上の2x2。
            Vec2::new(CELL, 0.0),
            Vec2::new(CELL, -CELL),
            Vec2::new(2.0 * CELL, 0.0),
            Vec2::new(2.0 * CELL, -CELL),
        ]
    );
    assert!(shape.iter().all(|(_, color, visibility)| {
        *color == Display::from(MinoKind::O).0 && *visibility == Visibility::Inherited
    }));
}

#[test]
fn mino_system_hides_cells_in_the_hidden_rows_of_the_moving_mino() {
    let mut world = world(vec![mino_at(MinoKind::O, 19, 3)]);
    sync().run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    // 行 19 の2マスは隠し行。行 20 の2マスは見える。
    let mut hidden = blocks(&mut world, o)
        .into_iter()
        .map(|(offset, _, visibility)| (offset.y, visibility))
        .collect::<Vec<_>>();
    hidden.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(
        hidden.iter().map(|(_, v)| *v).collect::<Vec<_>>(),
        [
            Visibility::Inherited,
            Visibility::Inherited,
            Visibility::Hidden,
            Visibility::Hidden
        ]
    );
}

#[test]
fn moving_a_mino_updates_the_target_and_not_the_entities() {
    let config = config();
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    let mut schedule = sync();
    schedule.run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    let children = world.get::<Children>(o).unwrap().iter().collect::<Vec<_>>();

    *world.get_mut::<Mino>(o).unwrap() = mino_at(MinoKind::O, 22, 4);
    schedule.run(&mut world);
    // 目標だけが変わり、`Transform` は `Smooth` が動かす。Entity は作り直さない。
    assert_eq!(
        world.get::<Smooth>(o).unwrap().target(),
        cell_center(&config, Index { i: 22, j: 4 }).extend(Z_ACTIVE)
    );
    assert_eq!(
        world.get::<Transform>(o).unwrap().translation,
        cell_center(&config, Index { i: 20, j: 3 }).extend(Z_ACTIVE)
    );
    assert_eq!(
        world.get::<Children>(o).unwrap().iter().collect::<Vec<_>>(),
        children
    );
}

/// 子のスプライトの形の中心(ミノの Entity からの位置)。
fn shape_center(world: &mut World, mino: Entity) -> Vec2 {
    let offsets = blocks(world, mino)
        .into_iter()
        .map(|(offset, ..)| offset)
        .collect::<Vec<_>>();
    let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
    let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
    (min + max) / 2.0
}

/// ミノの Entity の(目標、大きさ、可視)。
fn pose(world: &mut World, mino: Entity) -> (Vec3, f32, Visibility) {
    (
        world.get::<Smooth>(mino).unwrap().target(),
        world.get::<Transform>(mino).unwrap().scale.x,
        *world.get::<Visibility>(mino).unwrap(),
    )
}

#[test]
fn target_depends_on_the_state_move_hold_and_next() {
    let config = config();
    let kinds = [MinoKind::I, MinoKind::S, MinoKind::Z];
    let mut minos = vec![mino_at(MinoKind::O, 20, 3), held(MinoKind::T, false)];
    minos.extend(next(&kinds));
    let mut world = world(minos);
    sync().run(&mut world);

    // 操作中は盤面に実寸で。
    let o = mino_entity(&mut world, MinoKind::O);
    let (target, scale, _) = pose(&mut world, o);
    assert_eq!(
        target.truncate(),
        cell_center(&config, Index { i: 20, j: 3 })
    );
    assert_eq!(scale, 1.0);

    // Hold と Next は縮小して、形の中心が枠の中の決まった位置に来る。
    let mini = MINI_CELL / CELL;
    let t = mino_entity(&mut world, MinoKind::T);
    let (target, scale, _) = pose(&mut world, t);
    assert_eq!(scale, mini);
    let center = shape_center(&mut world, t);
    assert!((target.truncate() + center * mini - hold_slot(&config)).length() < 1e-3);
    for (count, kind) in kinds.into_iter().enumerate() {
        let entity = mino_entity(&mut world, kind);
        let (target, scale, visibility) = pose(&mut world, entity);
        let center = shape_center(&mut world, entity);
        assert_eq!(scale, mini);
        assert_eq!(visibility, Visibility::Inherited);
        assert!(
            (target.truncate() + center * mini - next_slot(&config, count as u32)).length() < 1e-3
        );
    }
}

#[test]
fn next_moves_up_when_its_count_decreases() {
    let config = config();
    let mut world = world(next(&[MinoKind::I, MinoKind::S]));
    let mut schedule = sync();
    schedule.run(&mut world);
    let s = mino_entity(&mut world, MinoKind::S);
    let before = pose(&mut world, s).0;
    // 先頭が出て、順番が繰り上がる。
    let i = mino_entity(&mut world, MinoKind::I);
    world.despawn(i);
    *world.get_mut::<Mino>(s).unwrap() = next(&[MinoKind::S])[0];
    schedule.run(&mut world);
    let after = pose(&mut world, s).0;
    let diff = next_slot(&config, 0).y - next_slot(&config, 1).y;
    assert!(((after.y - before.y) - diff).abs() < 1e-3);
    assert_eq!(after.x, before.x);
}

#[test]
fn next_beyond_the_visible_count_is_hidden() {
    let config = config();
    let kinds = [MinoKind::I; 7];
    let mut world = world(next(&kinds));
    sync().run(&mut world);
    let visibility = world
        .query::<(&Mino, &Visibility)>()
        .iter(&world)
        .map(|(mino, visibility)| match mino.state() {
            crate::adapter_bevy::core::models::mino::MinoState::Next { count } => {
                (count as usize, *visibility)
            }
            _ => unreachable!(),
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    for (count, visibility) in visibility {
        let expected = if count < config.next_visible_count {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        assert_eq!(visibility, expected, "count {count}");
    }
}

#[test]
fn locked_hold_is_dimmed_and_unlocked_hold_is_not() {
    let mut world = world(vec![held(MinoKind::T, true)]);
    let mut schedule = sync();
    schedule.run(&mut world);
    let t = mino_entity(&mut world, MinoKind::T);
    let normal = Display::from(MinoKind::T).0.to_srgba();
    let dimmed = blocks(&mut world, t)[0].1.to_srgba();
    assert!((dimmed.red - normal.red * DIM).abs() < 1e-6);
    assert_eq!(dimmed.alpha, normal.alpha);
    // ホールドできるようになると、元の色に戻る。
    *world.get_mut::<Mino>(t).unwrap() = held(MinoKind::T, false);
    schedule.run(&mut world);
    assert!(
        blocks(&mut world, t)
            .iter()
            .all(|(_, color, _)| *color == Display::from(MinoKind::T).0)
    );
}

#[test]
fn despawning_a_mino_removes_its_blocks() {
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    sync().run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    let children = world.get::<Children>(o).unwrap().iter().collect::<Vec<_>>();
    assert_eq!(children.len(), 4);
    world.despawn(o);
    assert!(
        children
            .iter()
            .all(|&child| world.get_entity(child).is_err())
    );
}

#[test]
fn score_text_follows_the_score_board() {
    let mut world = world(vec![]);
    let mut schedule = sync();
    let text = |world: &mut World| {
        world
            .query::<(&StatText, &Text)>()
            .iter(world)
            .find(|(stat, _)| stat.0 == Stat::Score)
            .map(|(_, text)| text.0.clone())
            .unwrap()
    };
    schedule.run(&mut world);
    assert_eq!(text(&mut world), "0");
    *world
        .query::<&mut ScoreBoard>()
        .single_mut(&mut world)
        .unwrap() = ScoreBoard::new(1200, 0, 0, false, 0, false, false);
    schedule.run(&mut world);
    assert_eq!(text(&mut world), "1200");
}

#[test]
fn game_over_cover_follows_game_over() {
    let mut world = world(vec![]);
    let mut schedule = sync();
    let cover = |world: &mut World| {
        *world
            .query_filtered::<&Visibility, With<GameOverCover>>()
            .single(world)
            .unwrap()
    };
    schedule.run(&mut world);
    assert_eq!(cover(&mut world), Visibility::Hidden);
    let player = world
        .query_filtered::<Entity, With<Board>>()
        .single(&world)
        .unwrap();
    world.entity_mut(player).insert(GameOver);
    schedule.run(&mut world);
    assert_eq!(cover(&mut world), Visibility::Inherited);
    // `GameOver` が外れると、また隠れる(リスタートへの備え)。
    world.entity_mut(player).remove::<GameOver>();
    schedule.run(&mut world);
    assert_eq!(cover(&mut world), Visibility::Hidden);
}

#[test]
fn ui_scale_matches_the_camera_scale_of_the_window() {
    let design = design_size(&config());
    let mut world = world(vec![]);
    let mut schedule = sync();
    let window = world
        .spawn((
            PrimaryWindow,
            Window {
                resolution: ((design.x / 2.0) as u32, (design.y / 2.0) as u32).into(),
                ..default()
            },
        ))
        .id();
    schedule.run(&mut world);
    assert_eq!(world.resource::<UiScale>().0, 0.5);
    // 横に広がっても、縦が足りない側(狭い方)に合わせる。縦だけ広がると、横に合わせる。
    world.get_mut::<Window>(window).unwrap().resolution =
        ((design.x * 2.0) as u32, design.y as u32).into();
    schedule.run(&mut world);
    assert_eq!(world.resource::<UiScale>().0, 1.0);
    world.get_mut::<Window>(window).unwrap().resolution =
        (design.x as u32, (design.y * 3.0) as u32).into();
    schedule.run(&mut world);
    assert_eq!(world.resource::<UiScale>().0, 1.0);
}

#[test]
fn mino_system_ignores_changes_that_do_not_affect_the_look() {
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    let mut schedule = sync();
    schedule.run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    let child = world.get::<Children>(o).unwrap()[0];
    world.get_mut::<Transform>(child).unwrap().translation.x = 12345.0;
    // 接地中のロックダウンのタイマーだけが変わった。
    let ticked = Mino::new(
        MinoKind::O,
        Index { i: 20, j: 3 },
        crate::adapter_bevy::core::models::mino::Direction::North,
        crate::adapter_bevy::core::models::mino::MinoState::Move {
            count: 3,
            timer: std::time::Duration::from_millis(100),
            last_rotation: None,
        },
    );
    *world.get_mut::<Mino>(o).unwrap() = ticked;
    schedule.run(&mut world);
    assert_eq!(
        world.get::<Transform>(child).unwrap().translation.x,
        12345.0
    );
    // 位置が変われば、処理する。
    *world.get_mut::<Mino>(o).unwrap() = mino_at(MinoKind::O, 21, 3);
    schedule.run(&mut world);
    assert_ne!(
        world.get::<Transform>(child).unwrap().translation.x,
        12345.0
    );
}

#[test]
fn smooth_remembers_where_the_target_jumped_from() {
    let config = config();
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    let mut schedule = sync();
    schedule.run(&mut world);
    let o = mino_entity(&mut world, MinoKind::O);
    *world.get_mut::<Mino>(o).unwrap() = mino_at(MinoKind::O, 38, 3);
    schedule.run(&mut world);
    let smooth = world.get::<Smooth>(o).unwrap();
    assert_eq!(
        smooth.previous(),
        cell_center(&config, Index { i: 20, j: 3 }).extend(Z_ACTIVE)
    );
    assert_eq!(
        smooth.target(),
        cell_center(&config, Index { i: 38, j: 3 }).extend(Z_ACTIVE)
    );
}

#[test]
fn scale_changes_by_smooth_when_next_becomes_the_moving_mino() {
    let mut world = world(next(&[MinoKind::I]));
    let mut schedule = sync();
    schedule.run(&mut world);
    let i = mino_entity(&mut world, MinoKind::I);
    assert_eq!(world.get::<Transform>(i).unwrap().scale.x, MINI_CELL / CELL);
    *world.get_mut::<Mino>(i).unwrap() = mino_at(MinoKind::I, 19, 3);
    schedule.run(&mut world);
    // 目標の大きさだけが変わる。`Transform` は `smooth_system` が動かす。
    assert_eq!(world.get::<Smooth>(i).unwrap().scale(), 1.0);
    assert_eq!(world.get::<Transform>(i).unwrap().scale.x, MINI_CELL / CELL);
}

#[test]
fn next_appearing_in_the_visible_slots_is_placed_without_sliding() {
    let config = config();
    let mut world = world(next(&[MinoKind::I; 7]));
    let mut schedule = sync();
    schedule.run(&mut world);
    let hidden = world
        .query::<(Entity, &Mino, &Visibility)>()
        .iter(&world)
        .find(|(_, _, visibility)| **visibility == Visibility::Hidden)
        .map(|(entity, ..)| entity)
        .unwrap();
    // 順番が繰り上がって、見える範囲に入る。
    *world.get_mut::<Mino>(hidden).unwrap() = next(&[MinoKind::I; 5])[4];
    schedule.run(&mut world);
    assert_eq!(
        *world.get::<Visibility>(hidden).unwrap(),
        Visibility::Inherited
    );
    assert_eq!(
        world.get::<Transform>(hidden).unwrap().translation,
        world.get::<Smooth>(hidden).unwrap().target()
    );
    assert!(world.get::<Transform>(hidden).unwrap().translation.y > next_slot(&config, 5).y);
}

/// 数値の文字(種類 → 文字)。
fn stat_texts(world: &mut World) -> std::collections::BTreeMap<String, String> {
    world
        .query::<(&StatText, &Text)>()
        .iter(world)
        .map(|(stat, text)| (format!("{:?}", stat.0), text.0.clone()))
        .collect()
}

#[test]
fn level_and_lines_texts_follow_the_score_board() {
    let mut world = world(vec![]);
    let mut schedule = sync();
    schedule.run(&mut world);
    let texts = stat_texts(&mut world);
    assert_eq!(
        (texts["Level"].as_str(), texts["Lines"].as_str()),
        ("1", "0")
    );
    // 25 ライン消すと、レベル 3。
    *world
        .query::<&mut ScoreBoard>()
        .single_mut(&mut world)
        .unwrap() = ScoreBoard::new(5000, 25, 0, false, 0, false, false);
    schedule.run(&mut world);
    let texts = stat_texts(&mut world);
    assert_eq!(texts["Score"], "5000");
    assert_eq!(texts["Lines"], "25");
    assert_eq!(texts["Level"], "3");
}

#[test]
fn stat_texts_are_written_only_when_the_value_changes() {
    let mut world = world(vec![]);
    let mut schedule = sync();
    schedule.run(&mut world);
    // 手で書き換えた文字は、得点板が変わらないかぎり、そのまま残る。
    for (stat, mut text) in world.query::<(&StatText, &mut Text)>().iter_mut(&mut world) {
        if stat.0 == Stat::Level {
            text.0 = "manual".to_owned();
        }
    }
    schedule.run(&mut world);
    assert_eq!(stat_texts(&mut world)["Level"], "manual");
}

#[test]
fn time_pieces_and_pps_texts_follow_the_stats() {
    use crate::adapter_bevy::gui::components::Stats;
    use std::time::Duration;
    let mut world = world(vec![]);
    let mut schedule = sync();
    schedule.run(&mut world);
    {
        let mut stats = world.query::<&mut Stats>().single_mut(&mut world).unwrap();
        stats.tick(Duration::from_secs(75));
        for _ in 0..30 {
            stats.place();
        }
    }
    schedule.run(&mut world);
    let texts = stat_texts(&mut world);
    assert_eq!(texts["Time"], "1:15");
    assert_eq!(texts["Pieces"], "30");
    assert_eq!(texts["Pps"], "0.40");
}
