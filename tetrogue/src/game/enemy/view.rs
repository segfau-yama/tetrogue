//! 敵の Entity(`Enemy`)の作成と、敵の領域(右半分)の描画。上から、攻撃バー(次の攻撃のライン数と残り時間)、敵の見た目(いまはプレースホルダー。名前と階、ボスの表示)、HP バー(現在値 / 最大値)。
//! 戦闘の開始時(`OnEnter(Battle)`)に Entity を作って、戦闘が終わると消し、バーと文字は、値が変わったときだけ更新する。
use crate::game::enemy::component::{
    AttackBar, AttackFill, AttackText, Bounty, Enemy, EnemyStats, Health, HealthFill, HealthText,
};
use crate::game::run::component::Run;
use crate::game::shared::component::Player;
use crate::game::shared::config::EnemyConfig;
use crate::game::shared::layout::{
    ENEMY_PANEL, FRAME_COLOR, PANEL_COLOR, Z_GRID, Z_PANEL, frame_bars, text_font,
};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// バーの大きさと、その地の色。
pub const BAR_SIZE: Vec2 = Vec2::new(760.0, 36.0);
pub const BAR_BACK_COLOR: Color = Color::srgb(0.12, 0.13, 0.18);
/// 攻撃バーと HP バーの色。
pub const ATTACK_COLOR: Color = Color::srgb(0.95, 0.55, 0.2);
pub const HEALTH_COLOR: Color = Color::srgb(0.35, 0.8, 0.4);
/// 敵の見た目(プレースホルダー)の大きさと、通常の敵・ボスの色。
pub const FIGURE_SIZE: Vec2 = Vec2::new(360.0, 360.0);
pub const FIGURE_COLOR: Color = Color::srgb(0.3, 0.45, 0.8);
pub const BOSS_FIGURE_COLOR: Color = Color::srgb(0.8, 0.25, 0.25);
/// 領域の中心からの、各部の中心の位置(y)。
pub const ATTACK_TEXT_Y: f32 = 395.0;
pub const ATTACK_BAR_Y: f32 = 345.0;
pub const FIGURE_Y: f32 = 30.0;
pub const NAME_Y: f32 = -230.0;
pub const HEALTH_TEXT_Y: f32 = -305.0;
pub const HEALTH_BAR_Y: f32 = -355.0;
/// 文字の大きさと、領域の枠からの高さ(手前に出すため)。
pub const FONT: f32 = 32.0;
pub const NAME_FONT: f32 = 40.0;
const Z_TEXT: f32 = 3.0;

/// 敵の領域の見出しの名前。ボスは階も出す。
fn name(enemy: &Enemy) -> String {
    if enemy.is_boss() {
        format!("ボス  {}階", enemy.floor())
    } else {
        format!("敵  {}階", enemy.floor())
    }
}

/// 割合 `fraction`(0〜1)だけ、左から満ちるバーの、(中心の x、大きさ)。
fn fill(fraction: f32) -> (f32, Vec2) {
    let width = BAR_SIZE.x * fraction.clamp(0.0, 1.0);
    ((width - BAR_SIZE.x) / 2.0, Vec2::new(width, BAR_SIZE.y))
}

/// 敵の Entity(`Enemy`)を作る。いまの階の能力値(`EnemyStats::of`)から、`Health`・`AttackBar`・`Bounty` を付け、
/// 敵の領域(地、外枠、攻撃バー、敵の見た目、名前、HP バー)の見た目を、子に持つ。バーの中身と文字は、`attack_bar_system`・`health_system` が決める。
/// 戦闘の開始時(`EnterSet::Spawn`)に作り、戦闘が終わると消える。
pub fn enemy_spawn_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    config: Res<EnemyConfig>,
) {
    let stats = EnemyStats::of(&config, run.floor(), run.is_boss());
    let enemy = Enemy::new(run.floor(), run.is_boss());
    let (center, size) = ENEMY_PANEL;
    let text = |text: String, font: f32, y: f32| {
        (
            Text2d::new(text),
            text_font(font),
            Transform::from_xyz(0.0, y, Z_TEXT),
        )
    };
    commands
        .spawn((
            enemy,
            Health::new(stats.hp),
            AttackBar::new(stats.interval, stats.lines, stats.delay),
            Bounty::new(stats.gold),
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(center.extend(Z_PANEL)),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|panel| {
            for (offset, bar) in frame_bars(size) {
                panel.spawn((
                    Sprite::from_color(FRAME_COLOR, bar),
                    Transform::from_translation(offset.extend(Z_GRID - Z_PANEL)),
                ));
            }
            for (y, color, marker) in [
                (ATTACK_BAR_Y, ATTACK_COLOR, true),
                (HEALTH_BAR_Y, HEALTH_COLOR, false),
            ] {
                panel.spawn((
                    Sprite::from_color(BAR_BACK_COLOR, BAR_SIZE),
                    Transform::from_xyz(0.0, y, Z_GRID - Z_PANEL),
                ));
                let bar = (
                    Sprite::from_color(color, Vec2::new(0.0, BAR_SIZE.y)),
                    Transform::from_xyz(0.0, y, Z_GRID - Z_PANEL + 1.0),
                );
                if marker {
                    panel.spawn((AttackFill, bar));
                } else {
                    panel.spawn((HealthFill, bar));
                }
            }
            panel.spawn((
                Sprite::from_color(
                    if enemy.is_boss() {
                        BOSS_FIGURE_COLOR
                    } else {
                        FIGURE_COLOR
                    },
                    FIGURE_SIZE,
                ),
                Transform::from_xyz(0.0, FIGURE_Y, Z_GRID - Z_PANEL),
            ));
            panel.spawn((AttackText, text(String::new(), FONT, ATTACK_TEXT_Y)));
            panel.spawn(text(name(&enemy), NAME_FONT, NAME_Y));
            panel.spawn((HealthText, text(String::new(), FONT, HEALTH_TEXT_Y)));
        });
}

/// 攻撃バーが変わったとき、満ち具合と、文字(次の攻撃のライン数と残り秒数)を更新する。
pub fn attack_bar_system(
    bar: Single<&AttackBar, (With<Enemy>, Changed<AttackBar>)>,
    mut fills: Query<(&mut Sprite, &mut Transform), With<AttackFill>>,
    mut texts: Query<&mut Text2d, With<AttackText>>,
) {
    let (x, size) = fill(bar.fraction());
    for (mut sprite, mut transform) in &mut fills {
        sprite.custom_size = Some(size);
        transform.translation.x = x;
    }
    let shown = format!(
        "次の攻撃  {}ライン  {:.1}秒",
        bar.lines(),
        bar.remaining().as_secs_f32()
    );
    for mut text in &mut texts {
        if text.0 != shown {
            text.0 = shown.clone();
        }
    }
}

/// HP が変わったとき、HP バーと文字(現在値 / 最大値)を更新する。
pub fn health_system(
    health: Single<&Health, (With<Enemy>, Changed<Health>)>,
    mut fills: Query<(&mut Sprite, &mut Transform), With<HealthFill>>,
    mut texts: Query<&mut Text2d, With<HealthText>>,
) {
    let (x, size) = fill(health.fraction());
    for (mut sprite, mut transform) in &mut fills {
        sprite.custom_size = Some(size);
        transform.translation.x = x;
    }
    let shown = format!("HP  {} / {}", health.current(), health.max());
    for mut text in &mut texts {
        if text.0 != shown {
            text.0 = shown.clone();
        }
    }
}
