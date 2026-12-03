//! 動きと演出。ウィンドウも GPU も使わず、時間は手で進める。
use super::fixtures::{board, board_with_bottom_six, bottom_i, config, held, next as queue, t_at};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::gui::GuiPlugin;
use crate::adapter_bevy::gui::config::ControlConfig;
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiHold, GuiLocked, GuiMino, GuiNext, GuiStats, LockResult,
};
use crate::adapter_bevy::gui::plugin::GuiSet;
use crate::adapter_bevy::gui::services::lock_result;
use crate::adapter_bevy::gui::systems::{
    board_shake_system, clear_text_animate_system, effect_animate_system, game_over_view_system,
    hold_view_system, lock_effect_system, locked_view_system, mino_view_system, next_view_system,
    perfect_clear_animate_system, ren_view_system, result_text_animate_system, slide_view_system,
};
use crate::adapter_bevy::gui::view::*;
use crate::tetris_core::models::mino::MinoModel;
use bevy::ecs::message::MessageCursor;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

// --- 純粋な計算 ---

#[test]
fn slide_offset_decreases_monotonically_and_ends_exactly_at_zero() {
    let start = Vec2::new(-80.0, 40.0);
    assert_eq!(slide_offset(start, 0.0), start);
    let samples: Vec<f32> = (0..=20)
        .map(|n| slide_offset(start, SLIDE_SECONDS * n as f32 / 20.0).length())
        .collect();
    assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
    assert_eq!(slide_offset(start, SLIDE_SECONDS), Vec2::ZERO);
    assert_eq!(slide_offset(start, 100.0), Vec2::ZERO);
}

#[test]
fn retarget_is_continuous_and_limited() {
    // 表示位置 = 本来の位置 + ずれ。動いても、表示位置は変わらない。
    let delta = Vec2::new(20.0, 0.0);
    let current = Vec2::new(-30.0, 0.0);
    assert_eq!(retarget_slide(current, delta) + delta, current);
    let far = retarget_slide(Vec2::ZERO, Vec2::new(720.0, 0.0));
    assert!(far.length() <= SLIDE_MAX_LAG_CELLS * CELL + 1e-3);
}

#[test]
fn only_position_changes_slide() {
    let a = t_at(5, 3);
    assert!(is_slide(&a, &t_at(5, 4)));
    assert!(!is_slide(&a, &a));
    assert!(!is_slide(&a, &Mino::new(MinoKind::I, a.index)));
    assert!(!is_slide(
        &a,
        &Mino {
            direction: Direction::East,
            ..t_at(5, 4)
        }
    ));
}

#[test]
fn shake_goes_down_then_returns_exactly() {
    assert!(shake_offset(0.0).y < 0.0 && shake_offset(0.0).y >= -SHAKE_DISTANCE);
    assert!(shake_offset(SHAKE_SECONDS / 2.0).y > shake_offset(0.0).y);
    assert_eq!(shake_offset(SHAKE_SECONDS), Vec2::ZERO);
    assert_eq!(shake_offset(10.0), Vec2::ZERO);
    assert_eq!(shake_offset(0.0).x, 0.0);
}

#[test]
fn lock_flash_skips_cleared_rows_and_follows_the_drop_of_rows_above() {
    let cells = [
        Index { i: 19, j: 3 },
        Index { i: 20, j: 4 },
        Index { i: 21, j: 5 },
    ];
    // 行 21 が消える。行 19, 20 は 1 行下がり、行 21 のマスは光らせない。
    assert_eq!(
        lock_flash_cells(&cells, &[21]),
        [Index { i: 20, j: 3 }, Index { i: 21, j: 4 }]
    );
    assert_eq!(lock_flash_cells(&cells, &[]).len(), 3);
    assert!(lock_flash_cells(&cells[1..2], &[20]).is_empty());
}

#[test]
fn effects_are_dim_never_blink_and_end() {
    let kinds = [
        EffectKind::LockFlash,
        EffectKind::Streak,
        EffectKind::ClearBar,
        EffectKind::Particle {
            velocity: Vec2::new(100.0, 200.0),
        },
    ];
    for kind in kinds {
        let seconds = effect_seconds(kind);
        let alphas: Vec<f32> = (0..=10)
            .map(|n| effect_look(kind, seconds * n as f32 / 10.0).alpha)
            .collect();
        assert!(alphas.iter().all(|&alpha| (0.0..=0.7).contains(&alpha)));
        assert!(alphas.windows(2).all(|pair| pair[1] <= pair[0]));
        assert!(alphas.last().unwrap().abs() < 1e-6);
        // 長いフレームでも、最後の見え方を超えない。
        assert_eq!(effect_look(kind, 100.0), effect_look(kind, seconds));
    }
    let bar = |t: f32| effect_look(EffectKind::ClearBar, CLEAR_BAR_SECONDS * t);
    assert_eq!(bar(0.0).scale.x, 1.0);
    assert!(bar(0.5).scale.x < 1.0 && bar(1.0).scale.x == 0.0);
    assert!(CLEAR_BAR_SECONDS >= 0.15 && CLEAR_BAR_SECONDS <= 0.3);
}

#[test]
fn particle_counts_are_capped_and_launch_is_deterministic() {
    for rows in 0..=4 {
        assert!(particles_per_row(rows) * rows <= CLEAR_PARTICLES_MAX);
    }
    assert!(particles_per_row(1) <= CLEAR_PARTICLES_PER_ROW);
    assert_eq!(particles_per_row(0), 0);
    assert_eq!(particle_launch(20, 3, 800.0), particle_launch(20, 3, 800.0));
    for n in 0..50 {
        let (x, velocity) = particle_launch(21, n, 800.0);
        assert!(x.abs() <= 400.0 && velocity.x.abs() <= PARTICLE_SPEED && velocity.y > 0.0);
    }
}

#[test]
fn clear_labels_match_the_number_of_lines() {
    assert_eq!(clear_label(0), None);
    assert_eq!(
        [1, 2, 3, 4].map(clear_label),
        [Some("SINGLE"), Some("DOUBLE"), Some("TRIPLE"), Some("QUAD")]
    );
    assert_eq!(clear_label(5), None);
    assert!(clear_label_font(4) > clear_label_font(3));
    assert_eq!(clear_label_font(1), clear_label_font(3));
}

#[test]
fn clear_text_pops_fast_and_fades_smoothly_then_ends() {
    let (scale0, alpha0) = clear_text_style(0.0).unwrap();
    assert!(scale0 > 1.0 && alpha0 < 0.5);
    let (scale, alpha) = clear_text_style(CLEAR_TEXT_POP_SECONDS).unwrap();
    assert_eq!((scale, alpha), (1.0, 1.0));
    let fade_start = CLEAR_TEXT_POP_SECONDS + CLEAR_TEXT_HOLD_SECONDS;
    let fading: Vec<f32> = (0..10)
        .map(|n| {
            clear_text_style(fade_start + CLEAR_TEXT_FADE_SECONDS * n as f32 / 10.0)
                .unwrap()
                .1
        })
        .collect();
    assert!(fading.windows(2).all(|pair| pair[1] < pair[0]));
    assert!(clear_text_style(fade_start + CLEAR_TEXT_FADE_SECONDS).is_none());
    assert!(clear_text_style(100.0).is_none());
}

#[test]
fn clear_text_fits_between_hold_and_stats_and_inside_the_view() {
    let config = config();
    let point = clear_label_point(&config);
    let half = view_size(&config) / 2.0;
    let hold_bottom = hold_center(&config).y - HOLD_HEIGHT / 2.0;
    let stats_top = stat_label_point(&config, 2).y + STAT_LABEL_FONT * TEXT_LINE_HEIGHT;
    for lines in 1..=4 {
        let text = clear_label(lines).unwrap();
        let font = clear_label_font(lines);
        // 等幅フォントの幅は、文字の大きさの 0.6 倍。出始めの最も大きい状態で調べる。
        let size = Vec2::new(
            text.len() as f32 * (font * 0.6 + CLEAR_TEXT_SPACING),
            font * TEXT_LINE_HEIGHT,
        ) * CLEAR_TEXT_POP_SCALE;
        let (left, right) = (point.x - size.x, point.x);
        let (bottom, top) = (point.y - size.y / 2.0, point.y + size.y / 2.0);
        assert!(left >= -half.x && right <= half.x);
        assert!(bottom >= -half.y && top <= half.y);
        assert!(top <= hold_bottom, "{text} overlaps HOLD");
        assert!(bottom >= stats_top, "{text} overlaps the stats");
        // 盤面の左端より外にある。
        assert!(right <= -(5.0 * CELL));
    }
}

#[test]
fn row_bars_and_streaks_skip_hidden_rows() {
    let config = config();
    assert!(row_bar(&config, 0).is_none() && row_bar(&config, 1).is_none());
    let (center, size) = row_bar(&config, 21).unwrap();
    assert_eq!(
        (center.y, size),
        (-9.5 * CELL, Vec2::new(10.0 * CELL, CELL))
    );
    // 隠し行から落ちても、筋は表示される行から始まる。
    let from = t_at(0, 3);
    let landed = t_at(19, 3);
    let top = 10.0 * CELL;
    for (center, size) in streak_rects(&config, &from, &landed) {
        assert!(center.y + size.y / 2.0 <= top + 1e-3);
        assert!(size.y > 0.0 && size.x < CELL);
    }
    assert!(streak_rects(&config, &landed, &landed).is_empty());
}

// --- 通知 ---

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GuiPlugin))
        .init_resource::<ButtonInput<KeyCode>>();
    app.update();
    app
}

fn frame(app: &mut App, ms: u64, pressed: &[KeyCode]) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        ms,
    )));
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    pressed.iter().for_each(|&key| input.press(key));
    app.update();
}

fn set_mino(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    world.query::<&mut GuiMino>().single_mut(world).unwrap().0 = mino;
}

fn set_board(app: &mut App, board: Board) {
    let world = app.world_mut();
    world.query::<&mut GuiBoard>().single_mut(world).unwrap().0 = board;
}

fn locks(app: &mut App, cursor: &mut MessageCursor<GuiLocked>) -> Vec<GuiLocked> {
    cursor
        .read(app.world().resource::<Messages<GuiLocked>>())
        .cloned()
        .collect()
}

#[test]
fn hard_drop_sends_one_message_with_cells_and_cleared_rows() {
    let mut app = app();
    let mut cursor = MessageCursor::default();
    let hard_drop = ControlConfig::load().hard_drop[0];
    set_board(&mut app, board_with_bottom_six());
    set_mino(&mut app, bottom_i());
    frame(&mut app, 16, &[hard_drop]);
    let sent = locks(&mut app, &mut cursor);
    assert_eq!(sent.len(), 1);
    let lock = &sent[0];
    assert!(lock.hard_drop);
    assert_eq!(lock.landed.0, locked(bottom_i()));
    assert_eq!(lock.cells, bottom_i().cells());
    assert_eq!(lock.rows, [21]);
    assert_eq!(lock.from.0, bottom_i());
    // 次の更新では出ない。
    frame(&mut app, 16, &[]);
    assert!(locks(&mut app, &mut cursor).is_empty());
}

#[test]
fn hard_drop_message_keeps_the_position_before_the_drop() {
    let mut app = app();
    let mut cursor = MessageCursor::default();
    let hard_drop = ControlConfig::load().hard_drop[0];
    set_mino(&mut app, t_at(2, 3));
    frame(&mut app, 16, &[hard_drop]);
    let lock = locks(&mut app, &mut cursor).remove(0);
    assert_eq!(lock.from.0, t_at(2, 3));
    assert_eq!(lock.landed.0, locked(t_at(20, 3)));
    assert!(lock.rows.is_empty());
}

#[test]
fn locking_after_landing_sends_one_message_without_hard_drop() {
    let mut app = app();
    let mut cursor = MessageCursor::default();
    set_mino(&mut app, t_at(20, 3));
    for ms in [16, 240, 240] {
        frame(&mut app, ms, &[]);
        assert!(locks(&mut app, &mut cursor).is_empty());
    }
    frame(&mut app, 20, &[]);
    let sent = locks(&mut app, &mut cursor);
    assert_eq!(sent.len(), 1);
    assert!(!sent[0].hard_drop);
    assert_eq!(sent[0].landed.0, locked(t_at(20, 3)));
    frame(&mut app, 16, &[]);
    assert!(locks(&mut app, &mut cursor).is_empty());
}

#[test]
fn hold_sends_no_message() {
    let mut app = app();
    let mut cursor = MessageCursor::default();
    frame(&mut app, 16, &[ControlConfig::load().hold[0]]);
    assert!(locks(&mut app, &mut cursor).is_empty());
}

#[test]
fn message_matches_lock_result() {
    let mut app = app();
    let mut cursor = MessageCursor::default();
    let hard_drop = ControlConfig::load().hard_drop[0];
    set_board(&mut app, board_with_bottom_six());
    set_mino(&mut app, bottom_i());
    let expected = lock_result(&GuiBoard(board_with_bottom_six()), &GuiMino(bottom_i()));
    frame(&mut app, 16, &[hard_drop]);
    let lock = locks(&mut app, &mut cursor).remove(0);
    assert_eq!((lock.cells, lock.rows), expected);
}

/// ロックダウンが確定した(固定された)ミノ。
fn locked(mino: Mino) -> Mino {
    <Mino as MinoModel>::lock_down(mino)
}

// --- 滑り ---

struct Rig {
    world: World,
    schedule: Schedule,
    game: Entity,
}

impl Rig {
    fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<Messages<GuiLocked>>();
        let root = world.spawn(BoardRoot).id();
        world.spawn((ActiveRoot, ChildOf(root)));
        world.init_resource::<BlockImages>();
        world.insert_resource(config());
        let game = world
            .spawn((
                GuiBoard(board()),
                GuiMino(t_at(5, 3)),
                GuiNext(queue(&[MinoKind::I, MinoKind::O, MinoKind::S])),
                GuiHold(None),
            ))
            .id();
        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                locked_view_system,
                mino_view_system,
                slide_view_system,
                lock_effect_system,
                board_shake_system,
                effect_animate_system,
                clear_text_animate_system,
            )
                .chain(),
        );
        let mut rig = Self {
            world,
            schedule,
            game,
        };
        rig.step(0);
        rig
    }

    fn step(&mut self, ms: u64) {
        self.world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
    }

    fn set_mino(&mut self, mino: Mino) {
        self.world.get_mut::<GuiMino>(self.game).unwrap().0 = mino;
    }

    fn offset(&mut self) -> Vec2 {
        self.world
            .query_filtered::<&Transform, With<ActiveRoot>>()
            .single(&self.world)
            .unwrap()
            .translation
            .truncate()
    }

    fn send(&mut self, lock: GuiLocked) {
        self.world.resource_mut::<Messages<GuiLocked>>().write(lock);
    }

    fn count<T: Component>(&mut self) -> usize {
        self.world
            .query_filtered::<(), With<T>>()
            .iter(&self.world)
            .count()
    }

    fn effects(&mut self) -> usize {
        self.world.query::<&Effect>().iter(&self.world).count()
    }

    fn particles(&mut self) -> usize {
        self.world
            .query::<&Effect>()
            .iter(&self.world)
            .filter(|effect| matches!(effect.kind, EffectKind::Particle { .. }))
            .count()
    }
}

fn lock_of(from: Mino, landed: Mino, hard_drop: bool, rows: Vec<usize>) -> GuiLocked {
    GuiLocked {
        from: GuiMino(from),
        landed: GuiMino(landed),
        hard_drop,
        cells: landed.cells(),
        result: LockResult {
            lines: rows.len(),
            ..LockResult::default()
        },
        rows,
    }
}

#[test]
fn shifting_passes_through_the_middle_and_arrives_in_time() {
    let mut rig = Rig::new();
    assert_eq!(rig.offset(), Vec2::ZERO);
    rig.set_mino(t_at(5, 4));
    rig.step(16);
    // 動いた直後は、前の位置から表示が続く。
    assert_eq!(rig.offset(), Vec2::new(-CELL, 0.0));
    rig.step(16);
    let middle = rig.offset();
    assert!(middle.x < 0.0 && middle.x > -CELL && middle.y == 0.0);
    rig.step(16);
    assert!(rig.offset().x > middle.x);
    rig.step((SLIDE_SECONDS * 1000.0) as u64);
    assert_eq!(rig.offset(), Vec2::ZERO);
}

#[test]
fn falling_slides_vertically_from_above() {
    let mut rig = Rig::new();
    rig.set_mino(t_at(6, 3));
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::new(0.0, CELL));
    rig.step(1000);
    assert_eq!(rig.offset(), Vec2::ZERO);
}

#[test]
fn moving_midway_continues_from_the_displayed_position() {
    let mut rig = Rig::new();
    rig.set_mino(t_at(5, 4));
    rig.step(16);
    rig.step(30);
    let displayed = |rig: &mut Rig, j: i32| rig.offset().x + j as f32 * CELL;
    let before = displayed(&mut rig, 4);
    // 逆向きに戻る。切り詰めの上限に当たらない範囲では、表示位置が飛ばない。
    rig.set_mino(t_at(5, 3));
    rig.step(0);
    assert!((displayed(&mut rig, 3) - before).abs() < 1e-3);
    rig.step(1000);
    assert_eq!(rig.offset(), Vec2::ZERO);
}

#[test]
fn fast_moves_never_lag_more_than_the_limit() {
    let mut rig = Rig::new();
    rig.set_mino(t_at(5, 8));
    rig.step(16);
    assert!(rig.offset().length() <= SLIDE_MAX_LAG_CELLS * CELL + 1e-3);
    for j in (0..8).rev() {
        rig.set_mino(t_at(5 + (j % 2), j));
        rig.step(16);
        assert!(rig.offset().length() <= SLIDE_MAX_LAG_CELLS * CELL + 1e-3);
    }
}

#[test]
fn spawn_hold_rotation_and_same_kind_after_lock_do_not_slide() {
    // 別の種類が出る。
    let mut rig = Rig::new();
    rig.set_mino(Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::ZERO);
    // 回転(壁蹴りで位置も変わる)。
    rig.set_mino(Mino {
        direction: Direction::East,
        index: Index { i: 2, j: 4 },
        ..rig_mino(&rig)
    });
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::ZERO);
    // 同じ種類が続けて出る。固定の通知と同じ更新なので、滑らせない。
    let mut rig = Rig::new();
    rig.send(lock_of(t_at(5, 3), t_at(20, 3), true, vec![]));
    rig.set_mino(t_at(1, 3));
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::ZERO);
    // ホールドで同じ種類と入れ替わる。ホールドの変化と同じ更新なので、滑らせない。
    let mut rig = Rig::new();
    rig.world.get_mut::<GuiHold>(rig.game).unwrap().0 = held(MinoKind::T, true);
    rig.set_mino(t_at(1, 3));
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::ZERO);
}

fn rig_mino(rig: &Rig) -> Mino {
    rig.world.get::<GuiMino>(rig.game).unwrap().0
}

#[test]
fn hard_drop_moves_to_the_landing_position_at_once() {
    let mut rig = Rig::new();
    rig.set_mino(t_at(5, 4));
    rig.step(16);
    rig.send(lock_of(t_at(5, 4), t_at(20, 4), true, vec![]));
    rig.set_mino(Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
    rig.step(16);
    assert_eq!(rig.offset(), Vec2::ZERO);
}

#[test]
fn ghost_is_not_a_child_of_the_sliding_root() {
    let mut rig = Rig::new();
    rig.set_mino(t_at(5, 4));
    rig.step(16);
    let active_root = rig
        .world
        .query_filtered::<Entity, With<ActiveRoot>>()
        .single(&rig.world)
        .unwrap();
    let ghosts: Vec<Entity> = rig
        .world
        .query_filtered::<Entity, With<GhostBlock>>()
        .iter(&rig.world)
        .collect();
    assert_eq!(ghosts.len(), 4);
    assert!(
        ghosts
            .iter()
            .all(|&ghost| rig.world.get::<ChildOf>(ghost).unwrap().parent() != active_root)
    );
    let actives: Vec<Entity> = rig
        .world
        .query_filtered::<Entity, With<ActiveBlock>>()
        .iter(&rig.world)
        .collect();
    assert!(
        actives
            .iter()
            .all(|&block| rig.world.get::<ChildOf>(block).unwrap().parent() == active_root)
    );
}

// --- 演出 ---

#[test]
fn hard_drop_makes_streaks_and_shakes_the_board_then_restores_it() {
    let mut rig = Rig::new();
    rig.send(lock_of(t_at(2, 3), t_at(20, 3), true, vec![]));
    rig.step(16);
    let streaks = rig
        .world
        .query::<&Effect>()
        .iter(&rig.world)
        .filter(|effect| effect.kind == EffectKind::Streak)
        .count();
    assert_eq!(streaks, 3);
    let shaken = rig
        .world
        .query_filtered::<&Transform, With<BoardRoot>>()
        .single(&rig.world)
        .unwrap()
        .translation;
    assert!(shaken.y < 0.0 && shaken.y >= -SHAKE_DISTANCE && shaken.x == 0.0);
    rig.step(1000);
    let rest = rig
        .world
        .query_filtered::<&Transform, With<BoardRoot>>()
        .single(&rig.world)
        .unwrap()
        .translation;
    assert_eq!(rest, Vec3::ZERO);
    assert_eq!(rig.effects(), 0);
}

#[test]
fn auto_lock_flashes_the_cells_without_streak_or_shake() {
    let mut rig = Rig::new();
    rig.send(lock_of(t_at(20, 3), t_at(20, 3), false, vec![]));
    rig.step(16);
    let kinds: Vec<EffectKind> = rig
        .world
        .query::<&Effect>()
        .iter(&rig.world)
        .map(|e| e.kind)
        .collect();
    assert_eq!(kinds, [EffectKind::LockFlash; 4]);
    let shake = rig
        .world
        .query::<&BoardShake>()
        .single(&rig.world)
        .unwrap()
        .age;
    assert!(shake >= SHAKE_SECONDS);
}

#[test]
fn cleared_rows_get_bars_and_no_lock_flash_and_hidden_rows_draw_nothing() {
    let mut rig = Rig::new();
    // 最下段のマスが消える。ほかの3マスは光る。
    rig.send(lock_of(t_at(20, 3), t_at(20, 3), false, vec![21]));
    rig.step(16);
    let kinds: Vec<EffectKind> = rig
        .world
        .query::<&Effect>()
        .iter(&rig.world)
        .map(|e| e.kind)
        .collect();
    assert_eq!(
        kinds
            .iter()
            .filter(|&&k| k == EffectKind::LockFlash)
            .count(),
        1
    );
    assert_eq!(
        kinds.iter().filter(|&&k| k == EffectKind::ClearBar).count(),
        1
    );
    assert!(rig.particles() > 0);
    // 隠し行には何も描かない。
    let mut rig = Rig::new();
    rig.send(GuiLocked {
        cells: vec![],
        ..lock_of(t_at(0, 3), t_at(0, 3), false, vec![0, 1])
    });
    rig.step(16);
    assert_eq!(rig.effects(), 0);
    assert_eq!(rig.count::<ClearText>(), 1);
}

#[test]
fn everything_ends_and_particles_stay_within_the_limits() {
    let mut rig = Rig::new();
    rig.send(lock_of(
        t_at(18, 3),
        t_at(18, 3),
        true,
        vec![18, 19, 20, 21],
    ));
    rig.step(16);
    assert!(rig.particles() <= CLEAR_PARTICLES_MAX);
    rig.step(1000);
    assert_eq!(rig.effects(), 0);
    assert_eq!(rig.count::<ClearText>(), 0);
    assert_eq!(rig.particles(), 0);
}

#[test]
fn repeated_clears_do_not_pile_up() {
    let mut rig = Rig::new();
    let mut most = 0;
    for _ in 0..200 {
        rig.send(lock_of(
            t_at(18, 3),
            t_at(18, 3),
            true,
            vec![18, 19, 20, 21],
        ));
        rig.step(16);
        assert!(rig.particles() <= PARTICLES_ALIVE_MAX);
        assert_eq!(rig.count::<ClearText>(), 1);
        most = most.max(rig.effects());
    }
    // 時間が過ぎれば消えるので、増え続けない。
    let bound = (PARTICLE_SECONDS / 0.016).ceil() as usize + 1;
    assert!(most <= bound * (PARTICLES_ALIVE_MAX.min(CLEAR_PARTICLES_MAX) + 4 + 4 + 4 + 3));
    rig.step(2000);
    assert_eq!(rig.effects(), 0);
    assert_eq!(rig.count::<ClearText>(), 0);
}

#[test]
fn two_locks_in_one_update_show_both_effects() {
    let mut rig = Rig::new();
    rig.send(lock_of(t_at(20, 3), t_at(20, 3), false, vec![]));
    rig.send(lock_of(t_at(10, 5), t_at(20, 5), true, vec![]));
    rig.step(16);
    let flashes = rig
        .world
        .query::<&Effect>()
        .iter(&rig.world)
        .filter(|effect| effect.kind == EffectKind::LockFlash)
        .count();
    assert_eq!(flashes, 8);
}

fn label(rig: &mut Rig) -> Vec<(String, usize)> {
    rig.world
        .query::<(&ClearText, &Text2d)>()
        .iter(&rig.world)
        .map(|(text, label)| (label.0.clone(), text.lines))
        .collect()
}

#[test]
fn text_matches_lines_is_absent_for_zero_and_is_replaced() {
    let mut rig = Rig::new();
    rig.send(lock_of(t_at(20, 3), t_at(20, 3), false, vec![]));
    rig.step(16);
    assert!(label(&mut rig).is_empty());
    for (lines, text) in [(1, "SINGLE"), (2, "DOUBLE"), (3, "TRIPLE"), (4, "QUAD")] {
        let rows = (22 - lines..22).collect();
        rig.send(lock_of(t_at(18, 3), t_at(18, 3), false, rows));
        rig.step(16);
        assert_eq!(label(&mut rig), [(text.to_string(), lines)]);
    }
    // 0 ラインの固定では、出ている文字を消さない。
    rig.send(lock_of(t_at(20, 3), t_at(20, 3), false, vec![]));
    rig.step(16);
    assert_eq!(label(&mut rig).len(), 1);
    rig.step(2000);
    assert!(label(&mut rig).is_empty());
}

#[test]
fn quad_is_larger_than_the_others() {
    let mut rig = Rig::new();
    rig.send(lock_of(
        t_at(18, 3),
        t_at(18, 3),
        false,
        vec![18, 19, 20, 21],
    ));
    rig.step(CLEAR_TEXT_POP_SECONDS as u64 * 1000 + 100);
    let quad = rig
        .world
        .query::<&TextFont>()
        .single(&rig.world)
        .unwrap()
        .font_size
        .clone();
    let mut other = Rig::new();
    other.send(lock_of(t_at(18, 3), t_at(18, 3), false, vec![21]));
    other.step(100);
    let single = other
        .world
        .query::<&TextFont>()
        .single(&other.world)
        .unwrap()
        .font_size
        .clone();
    assert_ne!(format!("{quad:?}"), format!("{single:?}"));
}

// --- ゲームの状態に影響しない ---

fn view_app() -> App {
    let mut app = app();
    let root = app.world_mut().spawn(BoardRoot).id();
    app.world_mut().spawn((ActiveRoot, ChildOf(root)));
    app.init_resource::<BlockImages>().add_systems(
        Update,
        (
            (
                locked_view_system,
                mino_view_system,
                slide_view_system,
                lock_effect_system,
                board_shake_system,
                effect_animate_system,
                clear_text_animate_system,
                result_text_animate_system,
                perfect_clear_animate_system,
                ren_view_system,
            )
                .chain(),
            hold_view_system,
            next_view_system,
            game_over_view_system,
        )
            .in_set(GuiSet::Output),
    );
    app
}

type Snapshot = (GuiBoard, GuiMino, GuiNext, GuiHold, GuiStats);

fn snapshot(app: &mut App) -> Snapshot {
    let world = app.world_mut();
    let (board, mino, next, hold, stats) = world
        .query::<(&GuiBoard, &GuiMino, &GuiNext, &GuiHold, &GuiStats)>()
        .single(world)
        .unwrap();
    (board.clone(), *mino, next.clone(), *hold, *stats)
}

/// 乱数を使う Next を同じにそろえて、同じ操作をする。
fn play(app: &mut App) -> Vec<Snapshot> {
    let control = ControlConfig::load();
    let kinds = [
        MinoKind::I,
        MinoKind::O,
        MinoKind::T,
        MinoKind::S,
        MinoKind::Z,
        MinoKind::J,
        MinoKind::L,
    ];
    let world = app.world_mut();
    world.query::<&mut GuiNext>().single_mut(world).unwrap().0 =
        queue(&kinds.iter().cycle().take(21).copied().collect::<Vec<_>>());
    set_board(app, board_with_bottom_six());
    set_mino(app, bottom_i());
    let script: [(u64, Vec<KeyCode>); 8] = [
        (16, vec![control.hard_drop[0]]),
        (16, vec![control.shift_left[0]]),
        (16, vec![control.hard_drop[0]]),
        (50, vec![control.hold[0]]),
        (16, vec![control.rotate_cw[0]]),
        (16, vec![control.hard_drop[0]]),
        (700, vec![]),
        (16, vec![control.hard_drop[0]]),
    ];
    script
        .iter()
        .map(|(ms, keys)| {
            frame(app, *ms, keys);
            snapshot(app)
        })
        .collect()
}

#[test]
fn drawing_effects_does_not_change_the_game() {
    let mut plain = app();
    let mut drawn = view_app();
    assert_eq!(play(&mut plain), play(&mut drawn));
}
