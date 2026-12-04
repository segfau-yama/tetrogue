use crate::fixtures::{app, count, frame, set_queue};
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::battle::component::{AttackQueue, IncomingDue, IncomingPending};
use tetrogue::game::shared::layout::{BOARD_CENTER, CELL};

const BOARD_HEIGHT: f32 = 20.0 * CELL;

fn fill_of<T: Component>(app: &mut App) -> (Vec2, f32) {
    let world = app.world_mut();
    let (sprite, transform, parent) = world
        .query_filtered::<(&Sprite, &Transform, &ChildOf), With<T>>()
        .single(world)
        .unwrap();
    let parent = world.get::<Transform>(parent.parent()).unwrap();
    (
        sprite.custom_size.unwrap(),
        parent.translation.y + transform.translation.y,
    )
}

#[test]
fn ゲージは戦闘の開始時に作られ_空のあいだは高さが_0() {
    let mut app = app();
    assert_eq!(count::<IncomingDue>(&mut app), 1);
    assert_eq!(count::<IncomingPending>(&mut app), 1);
    assert_eq!(fill_of::<IncomingDue>(&mut app).0.y, 0.0);
    assert_eq!(fill_of::<IncomingPending>(&mut app).0.y, 0.0);
}

#[test]
fn ゲージは1ラインが盤面の1マスの高さで_時間が来たラインが下に積まれる() {
    let mut app = app();
    set_queue(
        &mut app,
        AttackQueue::default()
            .push(2, Duration::ZERO)
            .push(3, Duration::from_secs(9)),
    );
    frame(&mut app, 16, &[], &[]);
    let bottom = BOARD_CENTER.y - BOARD_HEIGHT / 2.0;
    let (due, due_y) = fill_of::<IncomingDue>(&mut app);
    let (pending, pending_y) = fill_of::<IncomingPending>(&mut app);
    assert_eq!(due.y, 2.0 * CELL);
    assert_eq!(pending.y, 3.0 * CELL);
    // 時間が来たラインが最下段から、その上にまだのラインが続く。
    assert!((due_y - (bottom + CELL)).abs() < 1e-3, "{due_y}");
    assert!(
        (pending_y - (bottom + 2.0 * CELL + 1.5 * CELL)).abs() < 1e-3,
        "{pending_y}"
    );
}

#[test]
fn ゲージは盤面の左に置かれる() {
    let mut app = app();
    let world = app.world_mut();
    let x = world
        .query_filtered::<&Transform, (
            With<Sprite>,
            Without<IncomingDue>,
            Without<IncomingPending>,
            Without<ChildOf>,
        )>()
        .iter(world)
        .filter(|transform| transform.translation.x < BOARD_CENTER.x - 5.0 * CELL - 10.0)
        .map(|transform| transform.translation.x)
        .collect::<Vec<_>>();
    // 盤面の左端(外枠を含む)より外側に、ゲージの地が 1 つある。
    assert_eq!(x.len(), 1);
}

#[test]
fn ゲージの高さは盤面の高さで止まる() {
    let mut app = app();
    set_queue(&mut app, AttackQueue::default().push(30, Duration::ZERO));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(fill_of::<IncomingDue>(&mut app).0.y, BOARD_HEIGHT);
    assert_eq!(fill_of::<IncomingPending>(&mut app).0.y, 0.0);
}

#[test]
fn 打ち消されると_ゲージが低くなる() {
    let mut app = app();
    set_queue(
        &mut app,
        AttackQueue::default().push(3, Duration::from_secs(9)),
    );
    frame(&mut app, 16, &[], &[]);
    assert_eq!(fill_of::<IncomingPending>(&mut app).0.y, 3.0 * CELL);
    set_queue(
        &mut app,
        AttackQueue::default().push(1, Duration::from_secs(9)),
    );
    frame(&mut app, 16, &[], &[]);
    assert_eq!(fill_of::<IncomingPending>(&mut app).0.y, CELL);
}
