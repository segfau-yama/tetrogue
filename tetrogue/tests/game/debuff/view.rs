use crate::fixtures::{clear_debuffs, count, go, set_run, texts, title_app};
use bevy::prelude::*;
use bevy::text::FontSize;
use tetrogue::game::debuff::component::DebuffBanner;
use tetrogue::game::debuff::view::{DEBUFF_COLOR, DEBUFF_FONT, DEBUFF_Y};
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::component::{ActiveDebuff, Caption, Debuff};
use tetrogue::game::shared::layout::{ENEMY_PANEL, Z_PANEL, Z_TEXT};
use tetrogue::game::shared::schedule::AppState;

/// テスト用のダミー効果 Component。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct DummyEffect;

fn spawn_dummy_debuff(app: &mut App, key: &'static str, name: &'static str, text: &'static str) {
    app.world_mut().spawn((
        Debuff,
        DummyEffect,
        Caption::new(name, "", text),
        Name::new(key),
    ));
}

fn battle_at_floor(app: &mut App, floor: u32) {
    go(app, AppState::Battle);
    if floor > 1 {
        set_run(app, (1..floor).fold(Run::default(), |run, _| run.won(0, 0)));
        go(app, AppState::Battle);
    }
}

#[test]
fn ボス戦で_active_debuff_自身にバナーと文字が付き_二重生成されない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    spawn_dummy_debuff(&mut app, "heavy", "重力2倍", "落下速度が2倍になる");

    battle_at_floor(&mut app, 10);

    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    assert_eq!(count::<DebuffBanner>(&mut app), 1);

    let world = app.world_mut();
    let active_entity = world
        .query_filtered::<Entity, With<ActiveDebuff>>()
        .single(world)
        .expect("ActiveDebuff が1つある");
    let (banner_entity, text, font, color, transform) = world
        .query_filtered::<(Entity, &Text2d, &TextFont, &TextColor, &Transform), With<DebuffBanner>>(
        )
        .single(world)
        .expect("DebuffBanner が1つある");

    // データ用と表示用の Entity が同一で、二重生成されない。
    assert_eq!(banner_entity, active_entity);
    assert_eq!(text.0, "デバフ: 重力2倍  落下速度が2倍になる");
    assert_eq!(font.font_size, FontSize::Px(DEBUFF_FONT));
    assert_eq!(color.0, DEBUFF_COLOR);
    assert_eq!(
        transform.translation,
        (ENEMY_PANEL.0 + Vec2::new(0.0, DEBUFF_Y)).extend(Z_PANEL + Z_TEXT)
    );
}

#[test]
fn 通常階ではデバフ表示が出ない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    spawn_dummy_debuff(&mut app, "heavy", "重力2倍", "落下速度が2倍になる");

    battle_at_floor(&mut app, 1);

    assert_eq!(count::<DebuffBanner>(&mut app), 0);
    assert!(
        !texts(&mut app)
            .iter()
            .any(|text| text.starts_with("デバフ:"))
    );
}

#[test]
fn 定義が0個のボス階ではデバフ表示が出ない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    battle_at_floor(&mut app, 10);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
    assert!(
        !texts(&mut app)
            .iter()
            .any(|text| text.starts_with("デバフ:"))
    );
}
