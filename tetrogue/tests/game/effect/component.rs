use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::effect::component::{
    Callout, DamageImpact, Drift, FadeOut, HealthTrail, HitFlash, Kick, Lifetime, PopScale,
    Projectile, Shake,
};
use tetrogue::game::shared::message::LockResult;

#[test]
fn 寿命は割合が0から1へ進み_寿命0なら最初から1() {
    let mut zero = Lifetime::new(Duration::ZERO);
    assert_eq!(zero.fraction(), 1.0);
    zero.tick(Duration::from_millis(16));
    assert!(zero.finished());

    let mut life = Lifetime::new(Duration::from_millis(200));
    assert_eq!(life.fraction(), 0.0);
    assert!(!life.finished());
    life.tick(Duration::from_millis(100));
    assert!((life.fraction() - 0.5).abs() < 1e-4);
    assert!(!life.finished());
    life.tick(Duration::from_millis(100));
    assert_eq!(life.fraction(), 1.0);
    assert!(life.finished());
}

#[test]
fn 移動部品は重力で縦速度を落としながら位置と角度を進める() {
    let mut drift = Drift::new(Vec2::new(100.0, 200.0), 400.0, 4.0);
    let (delta, rot) = drift.step(0.25);
    assert!((drift.velocity().y - 100.0).abs() < 1e-4);
    assert!((delta.x - 25.0).abs() < 1e-4);
    assert!((delta.y - 25.0).abs() < 1e-4);
    assert!((rot - 1.0).abs() < 1e-4);
}

#[test]
fn フェードは開始割合まで不透明度を保ち_その後0まで下がる() {
    let fade = FadeOut::new(0.8, 0.5);
    assert!((fade.alpha_at(0.0) - 0.8).abs() < 1e-4);
    assert!((fade.alpha_at(0.5) - 0.8).abs() < 1e-4);
    assert!((fade.alpha_at(0.75) - 0.4).abs() < 1e-4);
    assert!((fade.alpha_at(1.0) - 0.0).abs() < 1e-4);
}

#[test]
fn ポップ拡大は頂点まで膨らんでから落ち着く() {
    let pop = PopScale::new(0.5, 1.4, 1.0, 0.2);
    assert!((pop.scale_at(0.0) - 0.5).abs() < 1e-4);
    assert!((pop.scale_at(0.2) - 1.4).abs() < 1e-4);
    assert!((pop.scale_at(1.0) - 1.0).abs() < 1e-4);
}

#[test]
fn 揺れと押し込みは途中でズレを作り_満了時に0へ戻る() {
    let mut shake = Shake::new(Vec2::new(12.0, 8.0), 30.0, Duration::from_millis(200));
    shake.tick(Duration::from_millis(10));
    assert!(shake.offset().length() > 0.0);
    shake.tick(Duration::from_millis(200));
    assert!(shake.finished());
    assert_eq!(shake.offset(), Vec2::ZERO);

    let mut kick = Kick::new(Vec2::new(-20.0, 0.0), Duration::from_millis(100));
    assert_eq!(kick.offset(), Vec2::new(-20.0, 0.0));
    kick.tick(Duration::from_millis(50));
    assert!((kick.offset().x - (-5.0)).abs() < 1e-4);
    kick.tick(Duration::from_millis(50));
    assert!(kick.finished());
    assert_eq!(kick.offset(), Vec2::ZERO);
}

#[test]
fn ヒットフラッシュは光る色から元の色へ戻る() {
    let base = Color::srgb(0.2, 0.3, 0.4);
    let flash_color = Color::WHITE;
    let mut flash = HitFlash::new(base, flash_color, Duration::from_millis(100));
    assert_eq!(flash.base(), base);
    assert_eq!(flash.color(), flash_color);
    flash.tick(Duration::from_millis(100));
    assert!(flash.finished());
    assert_eq!(flash.color(), base);
}

#[test]
fn 弾は弧を描いて終点へ届き_寿命0でもnanにならず即到着する() {
    let start = Vec2::new(0.0, 0.0);
    let end = Vec2::new(200.0, 0.0);
    let mut bolt = Projectile::new(start, end, 60.0, 7.0, Duration::from_millis(200));
    assert!(!bolt.finished());
    assert_eq!(bolt.position(), Vec3::new(0.0, 0.0, 7.0));
    bolt.tick(Duration::from_millis(100));
    let mid = bolt.position();
    assert!((mid.x - 100.0).abs() < 1e-3);
    assert!((mid.y - 60.0).abs() < 1e-3);
    assert!(bolt.angle().is_finite());
    bolt.tick(Duration::from_millis(100));
    assert!(bolt.finished());
    assert_eq!(bolt.position(), Vec3::new(200.0, 0.0, 7.0));

    let instant = Projectile::new(end, end, 0.0, 7.0, Duration::ZERO);
    assert!(instant.finished());
    assert_eq!(instant.progress(), 1.0);
    assert_eq!(instant.position(), Vec3::new(200.0, 0.0, 7.0));
    assert_eq!(instant.angle(), 0.0);
}

#[test]
fn ダメージ段階に応じて文字サイズと表記と火花と弾数が増える() {
    let small = DamageImpact::new(100, false);
    let mid = DamageImpact::new(500, false);
    let big = DamageImpact::new(1000, false);
    let huge = DamageImpact::new(2000, true);

    assert_eq!(small.tier(), 0);
    assert_eq!(mid.tier(), 1);
    assert_eq!(big.tier(), 2);
    assert_eq!(huge.tier(), 3);
    assert!(huge.is_lethal());
    assert_eq!(small.label(), "-100");
    assert_eq!(mid.label(), "-500");
    assert_eq!(big.label(), "-1000!");
    assert_eq!(huge.label(), "-2000!!");

    assert!(small.font_size() < mid.font_size());
    assert!(mid.font_size() < big.font_size());
    assert!(big.font_size() < huge.font_size());
    assert!(small.spark_count() < huge.spark_count());
    assert!(small.shake_amplitude().x < huge.shake_amplitude().x);

    assert_eq!(DamageImpact::bolt_count(100), 1);
    assert_eq!(DamageImpact::bolt_count(400), 2);
    assert_eq!(DamageImpact::bolt_count(800), 3);
    assert_eq!(DamageImpact::bolt_count(1500), 4);
    assert_eq!(DamageImpact::bolt_count(2500), 5);
}

#[test]
fn 白残像バーはダメージ直後に一瞬留まり_そのあと追いつく() {
    let mut trail = HealthTrail::new();
    assert_eq!(trail.fraction(), 1.0);

    // ダメージが入った直後は HOLD の間だけ元の割合を保つ。
    let held = trail.sync(0.4, Duration::from_millis(100));
    assert_eq!(held, 1.0);

    // HOLD を終えたフレームはまだ留まり、次の更新から減り始める。
    let edge = trail.sync(0.4, Duration::from_millis(100));
    assert_eq!(edge, 1.0);

    let drained = trail.sync(0.4, Duration::from_millis(250));
    assert!(drained < 1.0 && drained > 0.4, "drained={drained}");

    // 十分進めば目標割合で止まる。
    let settled = trail.sync(0.4, Duration::from_secs(2));
    assert!((settled - 0.4).abs() < 1e-4);

    // 回復(増加)なら即座に追従する。
    let healed = trail.sync(0.9, Duration::from_millis(16));
    assert!((healed - 0.9).abs() < 1e-4);
}

#[test]
fn 技名ラベルは通常消去と全7種のスピンを正しく表記する() {
    let empty = LockResult::default();
    assert_eq!(Callout::move_label(MinoKind::T, empty), None);

    let single = LockResult {
        lines: 1,
        ..default()
    };
    let quad = LockResult {
        lines: 4,
        ..default()
    };
    assert_eq!(
        Callout::move_label(MinoKind::I, single).as_deref(),
        Some("SINGLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::I, quad).as_deref(),
        Some("QUAD")
    );

    let spin_zero = LockResult {
        spin: true,
        ..default()
    };
    let spin_double = LockResult {
        lines: 2,
        spin: true,
        ..default()
    };
    assert_eq!(
        Callout::move_label(MinoKind::T, spin_zero).as_deref(),
        Some("T-SPIN")
    );
    assert_eq!(
        Callout::move_label(MinoKind::T, spin_double).as_deref(),
        Some("T-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::S, spin_double).as_deref(),
        Some("S-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::Z, spin_double).as_deref(),
        Some("Z-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::J, spin_double).as_deref(),
        Some("J-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::L, spin_double).as_deref(),
        Some("L-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::I, spin_double).as_deref(),
        Some("I-SPIN DOUBLE")
    );
    assert_eq!(
        Callout::move_label(MinoKind::O, spin_double).as_deref(),
        Some("O-SPIN DOUBLE")
    );
}
