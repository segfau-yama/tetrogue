use super::battle::component::BattleJudged;
use super::shared::component::Player;
use super::shared::config::{
    BattleConfig, BoardConfig, ControlConfig, EnemyConfig, HandlingConfig,
};
use super::shared::layout::{BACKGROUND_COLOR, camera_setup_system, install_font, ui_scale_system};
use super::shared::message::{Attacked, Damaged, HardDropped, LinesRisen, Locked, MenuChosen};
use super::shared::schedule::{AppState, EnterSet, InRun, Set};
use super::shared::ui;
use super::{
    battle, board, card, debuff, effect, enemy, hold, mino, next, relic, run, save, score,
    settings, shop, title,
};
use bevy::prelude::*;

/// ゲーム全体。設定の読み込み、メッセージ(`Locked`、`Attacked`、`HardDropped`、`Damaged`、`LinesRisen`、`MenuChosen`)の登録、画面の State(`AppState`)と system の実行順の設定を行い、関心事ごとの Plugin を束ねる。
/// 戦闘中の system(`Set` の各セット)は、`AppState::Battle` の間だけ動き、勝敗確定後(`BattleJudged`)は進行のセット(`SpawnCheck`〜`FallCheck`)を一括で止める。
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
            .add_message::<HardDropped>()
            .add_message::<Damaged>()
            .add_message::<LinesRisen>()
            .add_message::<MenuChosen>()
            .init_resource::<UiScale>()
            .insert_resource(ClearColor(BACKGROUND_COLOR))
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
                (EnterSet::Run, EnterSet::Build, EnterSet::Spawn).chain(),
            )
            .configure_sets(
                Update,
                (
                    Set::SpawnCheck,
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
                (
                    Set::SpawnCheck,
                    Set::Operate,
                    Set::OperateCheck,
                    Set::Fall,
                    Set::Lock,
                    Set::Battle,
                    Set::Next,
                    Set::FallCheck,
                )
                    .run_if(not(any_with_component::<BattleJudged>)),
            )
            .add_plugins((
                board::Plugin,
                mino::Plugin,
                next::Plugin,
                hold::Plugin,
                score::Plugin,
            ))
            .add_plugins((
                save::Plugin,
                run::Plugin,
                relic::Plugin,
                card::Plugin,
                shop::Plugin,
                settings::Plugin,
                title::Plugin,
            ))
            .add_plugins((
                enemy::Plugin,
                debuff::Plugin,
                battle::Plugin,
                effect::Plugin,
                ui::Plugin,
            ));
    }
}
