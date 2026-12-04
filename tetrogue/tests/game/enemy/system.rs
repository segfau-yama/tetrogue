use crate::fixtures::{
    app, battle_app, block_spawn, count, enemy_of, frame, health_of, queue_of, set_bar, wait,
};
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::enemy::component::{AttackBar, Enemy, EnemyStats};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn bar_of(app: &mut App) -> AttackBar {
    let world = app.world_mut();
    *world.query::<&AttackBar>().single(world).unwrap()
}

#[test]
fn 戦闘の開始時に_その階の敵が1体作られる() {
    let mut app = battle_app(3);
    assert_eq!(count::<Enemy>(&mut app), 1);
    let enemy = enemy_of(&mut app);
    assert_eq!(enemy.floor(), 3);
    assert!(!enemy.is_boss());
    let stats = stats(3, false);
    assert_eq!(health_of(&mut app).max(), stats.hp);
    assert_eq!(health_of(&mut app).current(), stats.hp);
    let bar = bar_of(&mut app);
    assert_eq!(bar.interval(), stats.interval);
    assert_eq!(bar.lines(), stats.lines);
    assert_eq!(bar.delay(), stats.delay);
}

#[test]
fn 敵は更新しても増えない() {
    let mut app = app();
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    assert_eq!(count::<Enemy>(&mut app), 1);
}

#[test]
fn 十階の敵はボスで_能力値が高い() {
    let mut app = battle_app(10);
    let enemy = enemy_of(&mut app);
    assert!(enemy.is_boss());
    assert_eq!(enemy.floor(), 10);
    let boss = stats(10, true);
    assert_eq!(health_of(&mut app).max(), boss.hp);
    assert!(boss.hp > stats(10, false).hp);
    assert_eq!(bar_of(&mut app).lines(), boss.lines);
}

#[test]
fn 九階と十一階はボスではない() {
    assert!(!enemy_of(&mut battle_app(9)).is_boss());
    assert!(!enemy_of(&mut battle_app(11)).is_boss());
    assert!(enemy_of(&mut battle_app(20)).is_boss());
}

#[test]
fn 時間とともに攻撃バーが進む() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(1000), 1, ms(6000)));
    frame(&mut app, 100, &[], &[]);
    frame(&mut app, 100, &[], &[]);
    assert_eq!(bar_of(&mut app).remaining(), ms(800));
}

#[test]
fn 攻撃バーは満ちると空に戻り_また進む() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(200), 1, ms(6000)));
    frame(&mut app, 100, &[], &[]);
    frame(&mut app, 100, &[], &[]);
    assert_eq!(bar_of(&mut app).remaining(), ms(200));
    frame(&mut app, 50, &[], &[]);
    assert_eq!(bar_of(&mut app).remaining(), ms(150));
}

fn stats(floor: u32, boss: bool) -> EnemyStats {
    EnemyStats::of(
        &tetrogue::game::shared::config::EnemyConfig::load(),
        floor,
        boss,
    )
}

#[test]
fn ミスで止まっている間は_攻撃バーが進まず_攻撃も出ない() {
    let mut app = app();
    set_bar(&mut app, AttackBar::new(ms(300), 2, ms(6000)));
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    let paused = bar_of(&mut app);
    // 止まる時間(1.5 秒)の間は、バーが満ちる時間が何度来ても、攻撃は積まれない。
    wait(&mut app, 1000);
    assert_eq!(bar_of(&mut app), paused);
    assert!(queue_of(&mut app).is_empty());
    // 止まる時間が終わって続くと、また進んで攻撃が出る。
    wait(&mut app, 1000);
    assert!(!queue_of(&mut app).is_empty());
}
