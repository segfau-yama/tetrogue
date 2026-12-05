use crate::fixtures::{
    BOTTOM, app, battle_app, block, count, edited, empty_board, field, frame, go, mino, put,
    set_bar, set_board, set_health, set_queue, set_score, tap, texts, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use std::time::Duration;
use tetrogue::game::battle::component::AttackQueue;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::effect::component::{
    AttackImpact, Callout, DamageImpact, DamageNumber, DefeatBanner, FadeOut, HealthTrail,
    HitFlash, Kick, Lifetime, Origin, Particle, Projectile, Shake,
};
use tetrogue::game::enemy::component::{AttackBar, Enemy, EnemyFigure, Health};
use tetrogue::game::enemy::view::FIGURE_COLOR;
use tetrogue::game::shared::layout::Z_EFFECT_TEXT;
use tetrogue::game::shared::schedule::AppState;

/// 最下段だけ 1 マス空けた盤面(I ミノを横に落とすと 1 行消える)。
fn one_row_ready_for_i() -> tetrogue::game::core::models::board::Board {
    edited(&empty_board(), |i, j, cell| {
        if i == BOTTOM && !(3..=6).contains(&j) {
            block()
        } else {
            cell
        }
    })
}

fn figure_state(app: &mut App) -> (Vec3, Color, Visibility) {
    let world = app.world_mut();
    let (transform, sprite, vis) = world
        .query_filtered::<(&Transform, &Sprite, &Visibility), With<EnemyFigure>>()
        .single(world)
        .unwrap();
    (transform.translation, sprite.color, *vis)
}

#[test]
fn ハードドロップで盤面バウンスとトレイルが出て_せり上がり揺れと重なっても元の位置に戻る() {
    let mut app = app();
    set_queue(&mut app, AttackQueue::default().push(2, Duration::ZERO));
    put(&mut app, mino(MinoKind::O, 20, 4, Direction::North));

    // ハードドロップすると固定(消去なし)で HardDropped と LinesRisen が同フレームに起き、Kick と Shake が同時に付く。
    tap(&mut app, KeyCode::Space);
    let field_entity = field(&mut app);
    assert!(app.world().get::<Origin>(field_entity).is_some());
    assert!(app.world().get::<Kick>(field_entity).is_some());
    assert!(app.world().get::<Shake>(field_entity).is_some());
    assert!(count::<Lifetime>(&mut app) > 0);
    assert!(count::<Particle>(&mut app) > 0);

    // 十分進めると Kick・Shake・Origin が外れ、盤面の位置が誤差なく元に戻る。
    wait(&mut app, 400);
    let translation = app
        .world()
        .get::<Transform>(field_entity)
        .unwrap()
        .translation;
    assert_eq!(translation, Vec3::ZERO);
    assert!(app.world().get::<Origin>(field_entity).is_none());
    assert!(app.world().get::<Kick>(field_entity).is_none());
    assert!(app.world().get::<Shake>(field_entity).is_none());
}

#[test]
fn ライン消去で破片と技名が出て_次の消去で前の技名が差し替わる() {
    let mut app = app();
    set_health(&mut app, Health::new(10_000));
    set_board(&mut app, one_row_ready_for_i());
    put(&mut app, mino(MinoKind::I, 20, 3, Direction::North));

    tap(&mut app, KeyCode::Space);
    assert!(count::<Particle>(&mut app) >= 10);
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t == "SINGLE"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "PERFECT CLEAR!"), "{shown:?}");
    let first_callouts: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<Callout>>()
        .iter(app.world())
        .collect();
    assert!(!first_callouts.is_empty());

    // 続けてもう1回 1 行消去(パーフェクトクリアなし)すると、前の Callout は消えて新しい Callout に差し替わる。
    set_board(
        &mut app,
        edited(&one_row_ready_for_i(), |i, j, cell| {
            if i == BOTTOM - 1 && j == 0 {
                block()
            } else {
                cell
            }
        }),
    );
    put(&mut app, mino(MinoKind::I, 20, 3, Direction::North));
    tap(&mut app, KeyCode::Space);

    for old in first_callouts {
        assert!(app.world().get_entity(old).is_err());
    }
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t == "SINGLE"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "1 REN"), "{shown:?}");
    assert!(!shown.iter().any(|t| t == "PERFECT CLEAR!"), "{shown:?}");
}

#[test]
fn 消去ダメージで弾が飛び_着弾でダメージ数値と敵の反応が出て_元の色と位置に戻る() {
    let mut app = app();
    set_health(&mut app, Health::new(10_000));
    let (initial_pos, initial_color, _) = figure_state(&mut app);
    assert_eq!(initial_color, FIGURE_COLOR);

    set_board(&mut app, one_row_ready_for_i());
    put(&mut app, mino(MinoKind::I, 20, 3, Direction::North));
    tap(&mut app, KeyCode::Space);

    // 発射直後は弾が飛んでおり、まだ着弾ダメージ数値は出ていない。
    assert_eq!(count::<DamageImpact>(&mut app), 1);
    assert!(count::<Projectile>(&mut app) >= 1);
    assert_eq!(count::<DamageNumber>(&mut app), 0);

    // 飛行時間を越えると主弾・装飾弾とも消えて着弾し、ダメージ数値と敵の揺れ・ヒットフラッシュが付く。
    wait(&mut app, 250);
    assert_eq!(count::<DamageImpact>(&mut app), 0);
    assert_eq!(count::<Projectile>(&mut app), 0);
    assert_eq!(count::<DamageNumber>(&mut app), 1);
    let figure_entity = app
        .world_mut()
        .query_filtered::<Entity, With<EnemyFigure>>()
        .single(app.world())
        .unwrap();
    assert!(app.world().get::<HitFlash>(figure_entity).is_some());
    assert!(app.world().get::<Shake>(figure_entity).is_some());

    // 演出が終わると元の色と位置へ完全に戻る。
    wait(&mut app, 400);
    let (after_pos, after_color, after_vis) = figure_state(&mut app);
    assert_eq!(after_pos, initial_pos);
    assert_eq!(after_color, initial_color);
    assert_eq!(after_vis, Visibility::Inherited);
}

#[test]
fn ドロップ点だけの非致死ダメージでは弾も数値も出ず_白残像バーだけが遅れて追う() {
    let mut app = app();
    set_health(&mut app, Health::new(1_000));
    put(&mut app, mino(MinoKind::O, 20, 4, Direction::North));

    tap(&mut app, KeyCode::Space);
    assert_eq!(count::<DamageImpact>(&mut app), 0);
    assert_eq!(count::<DamageNumber>(&mut app), 0);

    let hp_frac = app
        .world_mut()
        .query::<&Health>()
        .single(app.world())
        .unwrap()
        .fraction();
    assert!(hp_frac < 1.0);

    // ダメージ直後の白残像バーはまだ 1.0 に留まっている。
    let trail_now = app
        .world_mut()
        .query::<&HealthTrail>()
        .single(app.world())
        .unwrap()
        .fraction();
    assert_eq!(trail_now, 1.0);

    // 時間を進めると白残像バーが現在 HP 割合へ追いつく。
    wait(&mut app, 800);
    let trail_later = app
        .world_mut()
        .query::<&HealthTrail>()
        .single(app.world())
        .unwrap()
        .fraction();
    assert!((trail_later - hp_frac).abs() < 1e-3);
}

#[test]
fn 相殺すると相殺ポップアップと火花が出る() {
    let mut app = app();
    set_health(&mut app, Health::new(10_000));
    set_queue(
        &mut app,
        AttackQueue::default().push(3, Duration::from_secs(9)),
    );
    set_board(&mut app, one_row_ready_for_i());
    put(&mut app, mino(MinoKind::I, 20, 3, Direction::North));

    tap(&mut app, KeyCode::Space);
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t.starts_with("相殺 -")), "{shown:?}");
    assert!(count::<Particle>(&mut app) > 0);
}

#[test]
fn 敵の攻撃で敵が踏み込んで光り_赤い弾が着弾して火花を散らす() {
    let mut app = app();
    let (initial_pos, initial_color, _) = figure_state(&mut app);
    set_bar(
        &mut app,
        AttackBar::new(Duration::from_millis(50), 2, Duration::from_secs(5)),
    );

    frame(&mut app, 60, &[], &[]);
    assert_eq!(count::<AttackImpact>(&mut app), 1);
    let figure_entity = app
        .world_mut()
        .query_filtered::<Entity, With<EnemyFigure>>()
        .single(app.world())
        .unwrap();
    assert!(app.world().get::<Kick>(figure_entity).is_some());
    assert!(app.world().get::<HitFlash>(figure_entity).is_some());

    // 追加の攻撃が重ならないよう間隔を広げてから、最初の弾の着弾と復帰を待つ。
    set_bar(
        &mut app,
        AttackBar::new(Duration::from_secs(60), 2, Duration::from_secs(5)),
    );
    wait(&mut app, 250);
    assert_eq!(count::<AttackImpact>(&mut app), 0);
    assert!(count::<Particle>(&mut app) >= 10);

    // さらに進めると敵は元の色と位置へ戻る。
    wait(&mut app, 200);
    let (after_pos, after_color, _) = figure_state(&mut app);
    assert_eq!(after_pos, initial_pos);
    assert_eq!(after_color, initial_color);
}

#[test]
fn 敵を倒すと敵シルエットが隠れて破片と撃破バナーが出て_ボス戦ではボス撃破になる() {
    // 非消去トドメ(通常戦): 即着弾弾として撃破演出(敵パネル強シェイク・シルエット非表示・破片・撃破バナー)が出る。
    let mut app = app();
    let (enemy_entity, enemy_origin) = {
        let world = app.world_mut();
        let (e, t) = world
            .query_filtered::<(Entity, &Transform), With<Enemy>>()
            .single(world)
            .unwrap();
        (e, t.translation)
    };
    set_health(&mut app, Health::new(1));
    set_score(&mut app, 100);
    frame(&mut app, 16, &[], &[]);

    let (_, _, vis) = figure_state(&mut app);
    assert_eq!(vis, Visibility::Hidden);
    assert!(app.world().get::<Shake>(enemy_entity).is_some());
    assert!(app.world().get::<Origin>(enemy_entity).is_some());
    assert_eq!(count::<DefeatBanner>(&mut app), 2);
    assert!(count::<Particle>(&mut app) >= 16);
    let shown = texts(&mut app);
    assert!(shown.iter().any(|t| t == "撃破！"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "Enter でスキップ"), "{shown:?}");

    // 強シェイク満了後は敵パネルの位置が元に戻る。
    wait(&mut app, 350);
    assert_eq!(
        app.world()
            .get::<Transform>(enemy_entity)
            .unwrap()
            .translation,
        enemy_origin
    );
    assert!(app.world().get::<Shake>(enemy_entity).is_none());
    assert!(app.world().get::<Origin>(enemy_entity).is_none());

    // ボス戦(10階): 消去トドメで弾が着弾すると「ボス撃破！」になる。
    let mut boss_app = battle_app(10);
    set_health(&mut boss_app, Health::new(1));
    set_board(&mut boss_app, one_row_ready_for_i());
    put(&mut boss_app, mino(MinoKind::I, 20, 3, Direction::North));
    tap(&mut boss_app, KeyCode::Space);
    wait(&mut boss_app, 150);

    let (_, _, boss_vis) = figure_state(&mut boss_app);
    assert_eq!(boss_vis, Visibility::Hidden);
    let shown = texts(&mut boss_app);
    assert!(shown.iter().any(|t| t == "ボス撃破！"), "{shown:?}");
}

#[test]
fn 文字のフェードアウトで影の不透明度も一緒に下がる() {
    let mut app = app();
    let entity = app
        .world_mut()
        .spawn((
            Text2d::new("TEST"),
            TextColor(Color::WHITE),
            Transform::from_xyz(0.0, 0.0, Z_EFFECT_TEXT),
            Lifetime::new(Duration::from_millis(200)),
            FadeOut::new(1.0, 0.0),
            DespawnOnExit(AppState::Battle),
        ))
        .id();

    frame(&mut app, 100, &[], &[]);
    let color = app.world().get::<TextColor>(entity).unwrap().0;
    let shadow = app.world().get::<Text2dShadow>(entity).unwrap().color;
    assert!(color.alpha() < 0.7, "alpha={}", color.alpha());
    assert!(shadow.alpha() < 0.7, "shadow alpha={}", shadow.alpha());
}

#[test]
fn 戦闘を出ると演出のentityがすべて消える() {
    let mut app = app();
    set_health(&mut app, Health::new(10_000));
    set_board(&mut app, one_row_ready_for_i());
    put(&mut app, mino(MinoKind::I, 20, 3, Direction::North));
    tap(&mut app, KeyCode::Space);
    assert!(count::<Particle>(&mut app) > 0);
    assert!(count::<Callout>(&mut app) > 0);
    assert!(count::<Projectile>(&mut app) > 0);

    go(&mut app, AppState::Reward);
    assert_eq!(count::<Particle>(&mut app), 0);
    assert_eq!(count::<Callout>(&mut app), 0);
    assert_eq!(count::<Projectile>(&mut app), 0);
    assert_eq!(count::<DamageNumber>(&mut app), 0);
    assert_eq!(count::<DefeatBanner>(&mut app), 0);
    assert_eq!(count::<HealthTrail>(&mut app), 0);
}
