use super::board::component::Player;
use super::shared::config::{
    BattleConfig, BoardConfig, ControlConfig, EnemyConfig, HandlingConfig,
};
use super::shared::layout::{camera_setup_system, install_font, ui_scale_system};
use super::shared::message::{Attacked, Locked};
use super::shared::schedule::{AppState, EnterSet, HoldConsumed, InRun, Set};
use super::{battle, board, enemy, hold, mino, next, run, save, score, title};
use bevy::prelude::*;

/// ゲーム全体。設定の読み込み、メッセージ(`Locked`、`Attacked`)の登録、画面の State(`AppState`)と system の実行順の設定を行い、関心事ごとの Plugin を束ねる。
/// 戦闘中の system(`Set` の各セット)は、`AppState::Battle` の間だけ動く。
/// 前提: `StatesPlugin`、`AssetServer`、`Assets<Font>`、`Assets<Image>` が先にあること(`DefaultPlugins` なら全部ある。`MinimalPlugins` のテストは、`StatesPlugin`・`AssetPlugin` と `init_asset::<Image>()`・`init_asset::<Font>()` を足す)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        // フォントは build で差し替える(初期 State の `OnEnter` は `Startup` より先に動く)。
        install_font(&mut app.world_mut().resource_mut::<Assets<Font>>());
        app.init_state::<AppState>()
            .add_computed_state::<InRun>()
            .add_message::<Locked>()
            .add_message::<Attacked>()
            .init_resource::<UiScale>()
            .init_resource::<HoldConsumed>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, camera_setup_system)
            .add_systems(Update, ui_scale_system)
            .insert_resource(BoardConfig::load())
            .insert_resource(ControlConfig::load())
            .insert_resource(HandlingConfig::load())
            .insert_resource(EnemyConfig::load())
            .insert_resource(BattleConfig::load())
            .configure_sets(
                OnEnter(AppState::Battle),
                EnterSet::Run.run_if(not(any_with_component::<Player>)),
            )
            .configure_sets(
                OnEnter(AppState::Battle),
                (
                    EnterSet::Run,
                    EnterSet::Player,
                    EnterSet::Rule,
                    EnterSet::View,
                )
                    .chain(),
            )
            .configure_sets(
                Update,
                (
                    Set::SpawnCheck,
                    Set::Hold,
                    Set::HoldCheck,
                    Set::Operate,
                    Set::OperateCheck,
                    Set::Fall,
                    Set::Lock,
                    Set::Battle,
                    Set::Next,
                    Set::FallCheck,
                    Set::Judge,
                    Set::Render,
                )
                    .chain()
                    .run_if(in_state(AppState::Battle)),
            )
            .configure_sets(
                Update,
                Set::Operate.run_if(|consumed: Res<HoldConsumed>| !consumed.is_consumed()),
            )
            .add_plugins((
                board::Plugin,
                mino::Plugin,
                next::Plugin,
                hold::Plugin,
                score::Plugin,
                save::Plugin,
                run::Plugin,
                title::Plugin,
                enemy::Plugin,
                battle::Plugin,
            ));
    }
}
