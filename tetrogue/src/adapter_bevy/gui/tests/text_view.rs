//! 見出しの帯と統計の文字。ウィンドウも GPU も使わず、World と Schedule で動かす。
use super::fixtures::{board, config, t_at};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext, GuiStats};
use crate::adapter_bevy::gui::systems::{
    game_over_view_system, hold_view_system, locked_view_system, mino_view_system,
    next_view_system, setup_text_view_system, stats_view_system,
};
use crate::adapter_bevy::gui::view::text::format_time;
use crate::adapter_bevy::gui::view::{
    ActiveBlock, BlockImages, CELL, GhostBlock, HEADER_HEIGHT, HOLD_HEIGHT, HeaderBand,
    HeaderLabel, HoldBlock, LockedBlock, MINI_CELL, NextBlock, PANEL, ScoreLabel, ScoreValue,
    StatKind, StatLabel, StatSub, StatValue, TEXT_RASTER, header_center, hold_center,
    hold_mino_center, layer, mini_offsets, next_center, next_panel_center, next_panel_height,
    stat_main, stat_sub, view_size,
};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::FontSize;
use std::collections::HashSet;
use std::time::Duration;

// --- 表示形式 ---

#[test]
fn time_is_split_into_minutes_seconds_and_milliseconds() {
    let text = |ms: u64| format_time(Duration::from_millis(ms));
    assert_eq!(text(0), ("0:00".to_string(), ".000".to_string()));
    assert_eq!(text(1_005), ("0:01".to_string(), ".005".to_string()));
    assert_eq!(text(59_999), ("0:59".to_string(), ".999".to_string()));
    assert_eq!(text(60_000), ("1:00".to_string(), ".000".to_string()));
    assert_eq!(text(61_500), ("1:01".to_string(), ".500".to_string()));
    assert_eq!(text(4_503_999), ("75:03".to_string(), ".999".to_string()));
    // ミリ秒より細かい分は切り捨てる。
    assert_eq!(
        format_time(Duration::from_micros(1_999)),
        ("0:00".to_string(), ".001".to_string())
    );
}

#[test]
fn stat_texts_show_pieces_lines_time_and_rate() {
    let stats = GuiStats::default()
        .locked(0)
        .locked(2)
        .advanced(Duration::from_millis(4_000));
    assert_eq!(stat_main(StatKind::Pieces, &stats), "2");
    assert_eq!(stat_main(StatKind::Lines, &stats), "2");
    assert_eq!(stat_main(StatKind::Time, &stats), "0:04");
    assert_eq!(stat_sub(StatKind::Pieces, &stats).unwrap(), " 0.50/S");
    assert_eq!(stat_sub(StatKind::Lines, &stats), None);
    assert_eq!(stat_sub(StatKind::Time, &stats).unwrap(), ".000");
}

#[test]
fn rate_is_zero_at_time_zero() {
    let stats = GuiStats::default().locked(0);
    assert_eq!(stat_sub(StatKind::Pieces, &stats).unwrap(), " 0.00/S");
}

// --- 見出しの帯 ---

#[test]
fn header_bands_are_on_top_of_the_panels_and_the_board() {
    let config = config();
    let board_top = 10.0 * CELL;
    let panels = [
        (hold_center(&config), HOLD_HEIGHT),
        (next_panel_center(&config), next_panel_height(&config)),
    ];
    for (center, height) in panels {
        // 枠の上端は盤面の上端。帯の上端は枠の上端、幅は枠の幅。
        assert_eq!(center.y + height / 2.0, board_top);
        let band = header_center(center, height);
        assert_eq!(band.x, center.x);
        assert_eq!(band.y + HEADER_HEIGHT / 2.0, board_top);
        assert!(HEADER_HEIGHT < height);
    }
}

#[test]
fn minos_do_not_overlap_the_header_bands() {
    let config = config();
    let band_bottom =
        |center: Vec2, height: f32| header_center(center, height).y - HEADER_HEIGHT / 2.0;
    for kind in MinoKind::ALL {
        let offsets = mini_offsets(kind);
        let top = |center: Vec2| {
            offsets
                .iter()
                .map(|offset| center.y + offset.y * MINI_CELL + MINI_CELL / 2.0)
                .fold(f32::MIN, f32::max)
        };
        let bottom = |center: Vec2| {
            offsets
                .iter()
                .map(|offset| center.y + offset.y * MINI_CELL - MINI_CELL / 2.0)
                .fold(f32::MAX, f32::min)
        };
        let hold = hold_mino_center(&config);
        assert!(
            top(hold) <= band_bottom(hold_center(&config), HOLD_HEIGHT),
            "{kind:?}"
        );
        assert!(
            bottom(hold) >= hold_center(&config).y - HOLD_HEIGHT / 2.0,
            "{kind:?}"
        );
        let panel = next_panel_center(&config);
        let panel_height = next_panel_height(&config);
        for slot in 0..config.next_visible_count {
            let center = next_center(&config, slot);
            assert!(
                top(center) <= band_bottom(panel, panel_height),
                "{kind:?} {slot}"
            );
            assert!(
                bottom(center) >= panel.y - panel_height / 2.0,
                "{kind:?} {slot}"
            );
        }
    }
}

#[test]
fn text_is_drawn_in_front_of_everything() {
    let order = [
        layer::FRAME,
        layer::BAND,
        layer::GRID,
        layer::SHADE,
        layer::TEXT,
    ];
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
}

// --- 文字の Entity ---

fn text_world() -> World {
    let mut world = World::new();
    world.insert_resource(config());
    world.run_system_once(setup_text_view_system).unwrap();
    world
}

/// 文字(`Text2d` と、その子の `TextSpan`)をワールドの大きさに戻して、(字の数、文字の大きさ、字間)の列にする。
fn runs(world: &World, root: Entity) -> Vec<(usize, f32, f32)> {
    let fraction = |font: &TextFont, spacing: &bevy::text::LetterSpacing| {
        let FontSize::Px(px) = font.font_size else {
            panic!("文字の大きさは Px で指定する");
        };
        let bevy::text::LetterSpacing::Px(spacing) = spacing else {
            panic!("字間は Px で指定する");
        };
        (px / TEXT_RASTER, spacing / TEXT_RASTER)
    };
    let (font, spacing) = fraction(
        world.get::<TextFont>(root).unwrap(),
        world.get::<bevy::text::LetterSpacing>(root).unwrap(),
    );
    let own = (
        world.get::<Text2d>(root).unwrap().chars().count(),
        font,
        spacing,
    );
    let spans = world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|children| children.iter())
        .map(|child| {
            let (font, spacing) = fraction(
                world.get::<TextFont>(child).unwrap(),
                world.get::<bevy::text::LetterSpacing>(child).unwrap(),
            );
            (
                world.get::<TextSpan>(child).unwrap().chars().count(),
                font,
                spacing,
            )
        });
    std::iter::once(own).chain(spans).collect()
}

/// 文字の外接する四角形(中心、大きさ)の見積もり。Fira Mono の字の幅は文字の大きさの 0.6 倍、
/// 行の高さは 1.2 倍として、余裕を持って大きめに見積もる。
fn text_rect(world: &World, root: Entity) -> Rect {
    let runs = runs(world, root);
    let width: f32 = runs
        .iter()
        .map(|&(count, font, spacing)| count as f32 * (font * 0.6 + spacing))
        .sum();
    let height = runs
        .iter()
        .map(|&(_, font, _)| font * 1.2)
        .fold(0.0, f32::max);
    let size = Vec2::new(width, height);
    let position = world.get::<Transform>(root).unwrap().translation.truncate();
    let anchor = world.get::<Anchor>(root).unwrap().as_vec();
    Rect::from_center_size(position - anchor * size, size)
}

fn text_roots(world: &mut World) -> Vec<Entity> {
    world
        .query_filtered::<Entity, With<Text2d>>()
        .iter(world)
        .collect()
}

#[test]
fn setup_spawns_two_headers_and_three_stats() {
    let mut world = text_world();
    assert_eq!(world.query::<&HeaderBand>().iter(&world).count(), 2);
    let labels: HashSet<String> = world
        .query_filtered::<&Text2d, With<HeaderLabel>>()
        .iter(&world)
        .map(|text| text.0.clone())
        .collect();
    assert_eq!(
        labels,
        HashSet::from(["HOLD".to_string(), "NEXT".to_string()])
    );
    assert_eq!(world.query::<&StatLabel>().iter(&world).count(), 3);
    assert_eq!(world.query::<&StatValue>().iter(&world).count(), 3);
    // 小さい文字は、PIECES と TIME だけ。
    assert_eq!(world.query::<&StatSub>().iter(&world).count(), 2);
}

#[test]
fn header_labels_fit_inside_their_bands() {
    let mut world = text_world();
    let config = config();
    let panels = [
        (hold_center(&config), HOLD_HEIGHT),
        (next_panel_center(&config), next_panel_height(&config)),
    ];
    let labels: Vec<Entity> = world
        .query_filtered::<Entity, With<HeaderLabel>>()
        .iter(&world)
        .collect();
    assert_eq!(labels.len(), 2);
    for label in labels {
        let rect = text_rect(&world, label);
        let inside_a_band = panels.iter().any(|&(center, height)| {
            let band = Rect::from_center_size(
                header_center(center, height),
                Vec2::new(PANEL, HEADER_HEIGHT),
            );
            band.contains(rect.min) && band.contains(rect.max)
        });
        assert!(inside_a_band, "{rect:?}");
    }
}

#[test]
fn every_text_fits_in_the_view_even_with_the_largest_numbers() {
    let mut world = text_world();
    // 桁が最も多い値にして、文字を書き換える。
    world.spawn(GuiStats {
        pieces: 9999,
        lines: 9999,
        elapsed: Duration::from_millis(99 * 60_000 + 59_999),
    });
    world.run_system_once(stats_view_system).unwrap();
    let half = view_size(&config()) / 2.0;
    let view = Rect::from_center_half_size(Vec2::ZERO, half);
    let roots = text_roots(&mut world);
    // 見出し 2、統計の項目名 3 と数字 3、スコアの項目名と数字。
    assert_eq!(roots.len(), 2 + 3 + 3 + 2);
    for root in roots {
        let rect = text_rect(&world, root);
        assert!(
            view.contains(rect.min) && view.contains(rect.max),
            "{rect:?}"
        );
    }
}

#[test]
fn stats_do_not_overlap_each_other_or_the_hold_panel() {
    let mut world = text_world();
    world.spawn(GuiStats {
        pieces: 9999,
        lines: 9999,
        elapsed: Duration::from_millis(99 * 60_000 + 59_999),
    });
    world.run_system_once(stats_view_system).unwrap();
    let hold = Rect::from_center_size(hold_center(&config()), Vec2::new(PANEL, HOLD_HEIGHT));
    let values: Vec<Entity> = world
        .query_filtered::<Entity, With<StatValue>>()
        .iter(&world)
        .collect();
    let labels: Vec<Entity> = world
        .query_filtered::<Entity, With<StatLabel>>()
        .iter(&world)
        .collect();
    assert_eq!((values.len(), labels.len()), (3, 3));
    // 数字どうし、項目名どうしは重ならない。
    for group in [&values, &labels] {
        let rects: Vec<Rect> = group.iter().map(|&e| text_rect(&world, e)).collect();
        for (a, rect) in rects.iter().enumerate() {
            assert!(rect.intersect(hold).is_empty(), "{rect:?}");
            for other in &rects[a + 1..] {
                assert!(rect.intersect(*other).is_empty(), "{rect:?} {other:?}");
            }
        }
    }
    // 数字の下端は、ベースラインの下の余白の分だけ盤面の下端より下に出るが、わずかである。
    let lowest = values
        .iter()
        .map(|&e| text_rect(&world, e).min.y)
        .fold(f32::MAX, f32::min);
    assert!(lowest > -10.0 * CELL - 40.0 && lowest < -10.0 * CELL);
}

#[test]
fn stats_are_right_aligned_toward_the_board() {
    let mut world = text_world();
    let board_left = -5.0 * CELL;
    for entity in text_roots(&mut world) {
        // スコアは盤面の右にあり、左寄せ。ここでは統計だけを見る。
        if world.get::<HeaderLabel>(entity).is_some()
            || world.get::<ScoreLabel>(entity).is_some()
            || world.get::<ScoreValue>(entity).is_some()
        {
            continue;
        }
        let rect = text_rect(&world, entity);
        // 右端は、盤面の左の余白の手前でそろう。
        assert!(rect.max.x < board_left);
        assert_eq!(rect.max.x, board_left - 40.0);
    }
}

#[test]
fn text_font_sizes_are_scaled_back_by_the_transform() {
    let mut world = text_world();
    for entity in text_roots(&mut world) {
        let scale = world.get::<Transform>(entity).unwrap().scale;
        assert_eq!(scale.x * TEXT_RASTER, 1.0);
        assert_eq!(scale.y, scale.x);
    }
}

// --- 時間だけが変わったとき ---

#[derive(Resource, Default)]
struct TextChanges(usize);

fn count_text_changes(
    changed: Query<(), Or<(Changed<Text2d>, Changed<TextSpan>)>>,
    mut log: ResMut<TextChanges>,
) {
    log.0 = changed.iter().count();
}

fn view_world() -> (World, Schedule, Entity) {
    let mut world = World::new();
    world.insert_resource(config());
    world.init_resource::<BlockImages>();
    world.init_resource::<TextChanges>();
    let game = world
        .spawn((
            GuiBoard(board()),
            GuiMino(t_at(5, 3)),
            GuiNext(Next(vec![MinoKind::I, MinoKind::O, MinoKind::S])),
            GuiHold(Hold::default()),
        ))
        .id();
    world.run_system_once(setup_text_view_system).unwrap();
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            locked_view_system,
            mino_view_system,
            hold_view_system,
            next_view_system,
            game_over_view_system,
            stats_view_system,
            count_text_changes,
        )
            .chain(),
    );
    schedule.run(&mut world);
    // 最初の実行で作った文字の変更は、数えない。
    schedule.run(&mut world);
    (world, schedule, game)
}

fn block_entities(world: &mut World) -> HashSet<Entity> {
    world
        .query_filtered::<Entity, Or<(
            With<LockedBlock>,
            With<GhostBlock>,
            With<ActiveBlock>,
            With<HoldBlock>,
            With<NextBlock>,
        )>>()
        .iter(world)
        .collect()
}

fn set_elapsed(world: &mut World, game: Entity, elapsed: Duration) {
    world.get_mut::<GuiStats>(game).unwrap().elapsed = elapsed;
}

#[test]
fn changing_only_the_time_does_not_rebuild_blocks() {
    let (mut world, mut schedule, game) = view_world();
    let before = block_entities(&mut world);
    assert!(!before.is_empty());
    set_elapsed(&mut world, game, Duration::from_millis(1_500));
    schedule.run(&mut world);
    assert_eq!(block_entities(&mut world), before);
    // 書き換わったのは、TIME の「分:秒」と「.ミリ秒」だけ。
    assert_eq!(world.resource::<TextChanges>().0, 2);
    let time = world
        .query::<(&StatValue, &Text2d)>()
        .iter(&world)
        .find(|(value, _)| value.0 == StatKind::Time)
        .map(|(_, text)| text.0.clone())
        .unwrap();
    assert_eq!(time, "0:01");
}

#[test]
fn text_is_not_written_when_the_strings_are_the_same() {
    let (mut world, mut schedule, game) = view_world();
    set_elapsed(&mut world, game, Duration::from_micros(1_500_100));
    schedule.run(&mut world);
    // ミリ秒の下の桁だけが変わるときは、文字を触らない。
    set_elapsed(&mut world, game, Duration::from_micros(1_500_900));
    schedule.run(&mut world);
    assert_eq!(world.resource::<TextChanges>().0, 0);
    // 何も変わらない更新でも、触らない。
    schedule.run(&mut world);
    assert_eq!(world.resource::<TextChanges>().0, 0);
}

#[test]
fn locking_updates_pieces_lines_and_the_rate_text() {
    let (mut world, mut schedule, game) = view_world();
    {
        let mut stats = world.get_mut::<GuiStats>(game).unwrap();
        *stats = stats.locked(1).advanced(Duration::from_secs(2));
    }
    schedule.run(&mut world);
    let texts: Vec<(StatKind, String)> = world
        .query::<(&StatValue, &Text2d)>()
        .iter(&world)
        .map(|(value, text)| (value.0, text.0.clone()))
        .collect();
    assert!(texts.contains(&(StatKind::Pieces, "1".to_string())));
    assert!(texts.contains(&(StatKind::Lines, "1".to_string())));
    let rate = world
        .query::<(&StatSub, &TextSpan)>()
        .iter(&world)
        .find(|(sub, _)| sub.0 == StatKind::Pieces)
        .map(|(_, span)| span.0.clone())
        .unwrap();
    assert_eq!(rate, " 0.50/S");
}
