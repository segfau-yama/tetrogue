//! 戦闘中に発動しているデバフの画面表示。敵の領域の下部(HP バーの下の空き)に、デバフの名前と説明を出す。
//! データ用と表示用の Entity を二重に作らず、既存の `ActiveDebuff` Entity に表示の部品(`DebuffBanner`・`Text2d` など)を付ける。
use crate::game::debuff::component::DebuffBanner;
use crate::game::shared::component::{ActiveDebuff, Caption, Debuff, InstanceOf};
use crate::game::shared::layout::{ENEMY_PANEL, Z_PANEL, Z_TEXT, text_font};
use bevy::prelude::*;

/// 敵の領域の中心からの、デバフ表示の位置(y)。HP バー(`-355±18`)と下端(`-440`)の間の空き中央。
pub const DEBUFF_Y: f32 = -406.0;
/// デバフ表示の文字の大きさ。
pub const DEBUFF_FONT: f32 = 24.0;
/// デバフ表示の文字の色。
pub const DEBUFF_COLOR: Color = Color::srgb(0.95, 0.45, 0.45);

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に、発動中のデバフ(`ActiveDebuff`)へ表示の部品を付ける。
/// 発動中のデバフがない(通常階や定義が0個のとき)と、`Single` が合わず何もしない。
/// `DespawnOnExit(AppState::Battle)` は `ApplyDebuff` がすでに付けているので、戦闘を出るときに一緒に消える。
pub fn debuff_view_system(
    mut commands: Commands,
    active: Single<(Entity, &InstanceOf), With<ActiveDebuff>>,
    definitions: Query<&Caption, (With<Debuff>, Without<ActiveDebuff>)>,
) {
    let (entity, instance_of) = *active;
    let Ok(caption) = definitions.get(instance_of.definition()) else {
        return;
    };
    commands.entity(entity).insert((
        DebuffBanner,
        Text2d::new(format!("デバフ: {}  {}", caption.name(), caption.text())),
        text_font(DEBUFF_FONT),
        TextColor(DEBUFF_COLOR),
        Transform::from_translation(
            (ENEMY_PANEL.0 + Vec2::new(0.0, DEBUFF_Y)).extend(Z_PANEL + Z_TEXT),
        ),
    ));
}
