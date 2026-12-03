use crate::fixtures::{app, battle_app, count, frame, set_bar, set_health, set_score, texts};
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::enemy::component::{
    AttackBar, AttackFill, AttackText, EnemyPanel, EnemyStats, Health, HealthFill, HealthText,
};
use tetrogue::game::enemy::view::{BAR_SIZE, BOSS_FIGURE_COLOR, FIGURE_COLOR, FIGURE_SIZE};
use tetrogue::game::shared::layout::ENEMY_PANEL;

fn text_of<T: Component>(app: &mut App) -> String {
    let world = app.world_mut();
    world
        .query_filtered::<&Text, With<T>>()
        .single(world)
        .unwrap()
        .0
        .clone()
}

fn width_of<T: Component>(app: &mut App) -> f32 {
    let world = app.world_mut();
    world
        .query_filtered::<&Sprite, With<T>>()
        .single(world)
        .unwrap()
        .custom_size
        .unwrap()
        .x
}

fn figure_color(app: &mut App) -> Color {
    let world = app.world_mut();
    world
        .query::<&Sprite>()
        .iter(world)
        .find(|sprite| sprite.custom_size == Some(FIGURE_SIZE))
        .map(|sprite| sprite.color)
        .expect("敵の見た目がある")
}

#[test]
fn 敵の領域の枠が1つあり_右半分にある() {
    let mut app = app();
    assert_eq!(count::<EnemyPanel>(&mut app), 1);
    let world = app.world_mut();
    let (transform, visibility) = world
        .query_filtered::<(&Transform, &Visibility), With<EnemyPanel>>()
        .single(world)
        .unwrap();
    assert_ne!(*visibility, Visibility::Hidden);
    assert_eq!(transform.translation.truncate(), ENEMY_PANEL.0);
    assert!(transform.translation.x > 0.0);
}

#[test]
fn 攻撃バー_敵の見た目_hp_バーが上から順に並ぶ() {
    let mut app = app();
    let world = app.world_mut();
    let y_of = |world: &mut World, attack: bool| {
        if attack {
            world
                .query_filtered::<&Transform, With<AttackFill>>()
                .single(world)
                .unwrap()
                .translation
                .y
        } else {
            world
                .query_filtered::<&Transform, With<HealthFill>>()
                .single(world)
                .unwrap()
                .translation
                .y
        }
    };
    let attack_y = y_of(world, true);
    let health_y = y_of(world, false);
    let figure_y = world
        .query::<(&Sprite, &Transform)>()
        .iter(world)
        .find(|(sprite, _)| sprite.custom_size == Some(FIGURE_SIZE))
        .map(|(_, transform)| transform.translation.y)
        .unwrap();
    assert!(attack_y > figure_y && figure_y > health_y);
}

#[test]
fn 攻撃バーに次の攻撃のライン数と残り時間が出る() {
    let mut app = app();
    frame(&mut app, 16, &[], &[]);
    // 1 階: 1 ライン、12 秒ごと。
    assert_eq!(text_of::<AttackText>(&mut app), "次の攻撃  1ライン  12.0秒");
    set_bar(
        &mut app,
        AttackBar::new(Duration::from_secs(4), 3, Duration::from_secs(6)),
    );
    frame(&mut app, 100, &[], &[]);
    assert_eq!(text_of::<AttackText>(&mut app), "次の攻撃  3ライン  3.9秒");
}

#[test]
fn 攻撃バーは時間とともに満ちる() {
    let mut app = app();
    set_bar(
        &mut app,
        AttackBar::new(Duration::from_secs(4), 1, Duration::from_secs(6)),
    );
    frame(&mut app, 100, &[], &[]);
    assert_eq!(width_of::<AttackFill>(&mut app), 0.025 * BAR_SIZE.x);
    frame(&mut app, 100, &[], &[]);
    assert!((width_of::<AttackFill>(&mut app) - 0.05 * BAR_SIZE.x).abs() < 0.01);
}

#[test]
fn hp_バーに現在値と最大値が出て_満タンで幅いっぱい() {
    let mut app = app();
    frame(&mut app, 16, &[], &[]);
    let max = stats(1, false).hp;
    assert_eq!(
        text_of::<HealthText>(&mut app),
        format!("HP  {max} / {max}")
    );
    assert_eq!(width_of::<HealthFill>(&mut app), BAR_SIZE.x);
}

#[test]
fn ダメージを受けると_hp_バーと文字が減る() {
    let mut app = app();
    set_health(&mut app, Health::new(1000));
    set_score(&mut app, 250);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(text_of::<HealthText>(&mut app), "HP  750 / 1000");
    assert!((width_of::<HealthFill>(&mut app) - 0.75 * BAR_SIZE.x).abs() < 0.01);
}

#[test]
fn 敵の名前と階が出る() {
    let mut app = battle_app(3);
    assert!(texts(&mut app).contains(&"敵  3階".to_string()));
}

#[test]
fn ボスは見た目の色が違い_ボスと表示される() {
    let mut normal = battle_app(9);
    let mut boss = battle_app(10);
    assert_eq!(figure_color(&mut normal), FIGURE_COLOR);
    assert_eq!(figure_color(&mut boss), BOSS_FIGURE_COLOR);
    assert!(texts(&mut boss).contains(&"ボス  10階".to_string()));
    assert!(
        !texts(&mut normal)
            .iter()
            .any(|text| text.starts_with("ボス  "))
    );
}

fn stats(floor: u32, boss: bool) -> EnemyStats {
    EnemyStats::of(
        &tetrogue::game::shared::config::EnemyConfig::load(),
        floor,
        boss,
    )
}
