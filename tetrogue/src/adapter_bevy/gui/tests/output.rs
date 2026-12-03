use super::fixtures::{held, mino_at, next};
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::systems::{Display, display_system, output_system};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use num_complex::Complex;

/// 設定どおりの空の盤面と、ミノを持つ World。ミノには `Display` を付ける。
fn world(minos: Vec<Mino>) -> World {
    let config = BoardConfig::load();
    let mut world = World::new();
    world.spawn((
        Board::new(config.width, config.visible_rows, config.hidden_rows),
        ScoreBoard::default(),
    ));
    world.insert_resource(config);
    for mino in minos {
        world.spawn((mino, Display::from(mino.kind())));
    }
    world
}

/// 描いた矩形の(中心、色)。
fn sprites(world: &mut World) -> Vec<(Vec2, Color)> {
    world
        .query::<(&Sprite, &Transform)>()
        .iter(world)
        .map(|(sprite, transform)| (transform.translation.truncate(), sprite.color))
        .collect()
}

fn texts(world: &mut World) -> Vec<String> {
    world
        .query::<&Text2d>()
        .iter(world)
        .map(|text| text.0.clone())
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
fn display_system_adds_display_of_the_kind_to_new_minos() {
    let mut world = World::new();
    let minos = MinoKind::ALL.map(|kind| world.spawn(mino_at(kind, 0, 0)).id());
    world.run_system_once(display_system).unwrap();
    for (kind, entity) in MinoKind::ALL.into_iter().zip(minos) {
        assert_eq!(world.get::<Display>(entity), Some(&Display::from(kind)));
    }
}

#[test]
fn output_draws_panels_texts_hold_next_and_the_moving_mino() {
    // 操作中の O、Hold の T、Next の 6 個(5 個まで描く)。
    let kinds = [
        MinoKind::I,
        MinoKind::S,
        MinoKind::Z,
        MinoKind::J,
        MinoKind::L,
        MinoKind::I,
    ];
    let mut minos = vec![mino_at(MinoKind::O, 20, 3), held(MinoKind::T, false)];
    minos.extend(next(&kinds));
    let mut world = world(minos);
    world.run_system_once(output_system).unwrap();
    // 盤面・HOLD・NEXT の板 3、操作中のミノ 4、Hold 4、Next 5 個分の 20。
    assert_eq!(sprites(&mut world).len(), 3 + 4 + 4 + 20);
    let mut labels = texts(&mut world);
    labels.sort();
    assert_eq!(labels, ["0", "HOLD", "NEXT", "SCORE"]);
    // 操作中の O は、盤面の中央の2列で、可視の最上段(行 20)とその下。
    let o = Display::from(MinoKind::O).0;
    let mut cells = sprites(&mut world)
        .into_iter()
        .filter(|(_, color)| *color == o)
        .map(|(center, _)| center)
        .collect::<Vec<_>>();
    cells.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    assert_eq!(
        cells,
        [
            Vec2::new(-40.0, 680.0),
            Vec2::new(-40.0, 760.0),
            Vec2::new(40.0, 680.0),
            Vec2::new(40.0, 760.0),
        ]
    );
}

#[test]
fn output_draws_locked_cells_of_visible_rows_only() {
    let config = BoardConfig::load();
    let mut world = world(vec![]);
    let mut board = Board::new(config.width, config.visible_rows, config.hidden_rows);
    let mut rows = board.rows().to_vec();
    // 隠し行の最下段(行 19)は描かない。可視の最下段の左端(行 39 の列 0)は描く。
    rows[19][0] = Complex::new(MinoKind::I.id(), 0);
    rows[39][0] = Complex::new(GARBAGE, 0);
    board = Board::from_rows(rows, config.hidden_rows);
    *world.query::<&mut Board>().single_mut(&mut world).unwrap() = board;
    world.run_system_once(output_system).unwrap();
    // 板 3 と、せり上がり 1 マスだけ。
    let cells = sprites(&mut world);
    assert_eq!(cells.len(), 3 + 1);
    let garbage = Display::from(Complex::new(GARBAGE, 0)).0;
    assert!(cells.contains(&(Vec2::new(-360.0, -760.0), garbage)));
}

#[test]
fn output_shows_score_and_game_over_only_when_game_over() {
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    *world
        .query::<&mut ScoreBoard>()
        .single_mut(&mut world)
        .unwrap() = ScoreBoard::new(1200, 0, 0, false, 0, false, false);
    world.run_system_once(output_system).unwrap();
    assert!(texts(&mut world).contains(&"1200".to_owned()));
    assert!(!texts(&mut world).contains(&"GAME OVER".to_owned()));
    let before = sprites(&mut world).len();

    let player = world
        .query_filtered::<Entity, With<Board>>()
        .single(&world)
        .unwrap();
    world.entity_mut(player).insert(GameOver);
    world.run_system_once(output_system).unwrap();
    assert!(texts(&mut world).contains(&"GAME OVER".to_owned()));
    // 盤面を暗くする覆いが1枚増える。
    assert_eq!(sprites(&mut world).len(), before + 1);
}

#[test]
fn output_does_not_redraw_while_the_screen_is_unchanged() {
    let mut schedule = Schedule::default();
    schedule.add_systems(output_system);
    let mut world = world(vec![mino_at(MinoKind::O, 20, 3)]);
    schedule.run(&mut world);
    let drawn = world
        .query::<(Entity, &Transform)>()
        .iter(&world)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    // 画面が変わらなければ、描いた Entity はそのまま。
    schedule.run(&mut world);
    let again = world
        .query::<(Entity, &Transform)>()
        .iter(&world)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    assert_eq!(drawn, again);
    // 操作中のミノが動くと、描き直す(Entity は同じ数のまま、置き換わる)。
    let mut mino = world.query::<&mut Mino>().single_mut(&mut world).unwrap();
    *mino = mino_at(MinoKind::O, 21, 3);
    schedule.run(&mut world);
    let moved = sprites(&mut world);
    assert_eq!(moved.len(), 3 + 4);
    assert!(moved.contains(&(Vec2::new(-40.0, 680.0), Display::from(MinoKind::O).0)));
    assert!(!moved.contains(&(Vec2::new(-40.0, 760.0), Display::from(MinoKind::O).0)));
}
