use crate::game::run::component::{Life, Run, START_LIFE, ToShop, ToTitle};
use crate::game::shared::component::Player;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::{AppState, InRun};
use bevy::prelude::*;

/// プレイヤーの Entity を作る(`OnEnter(Battle)`)。ランの最初の戦闘でだけ作り、あとの戦闘では、あるものを使う。持つのは `Player` と、新しい `Run`、ラン開始時の `Life`(`START_LIFE`)。
/// ランが終わる(`InRun` を出る)と消える。ルールの値の基準値と永続のレリックは、`Player` の追加を見て、各関心事が付ける。
pub fn player_spawn_system(mut commands: Commands) {
    commands.spawn((
        Player,
        Run::default(),
        Life::new(START_LIFE),
        DespawnOnExit(InRun),
    ));
}

/// ラン終了画面で項目が決定されたら(`MessageReader<MenuChosen>`)、「ショップへ」(`ToShop`)ならショップへ、「タイトルへ」(`ToTitle`)ならタイトルへ進む(どちらも、ラン中でなくなるので、`Player` が消える)。
/// 動くのは、この2つの印を持つ項目だけ(古い `MenuChosen` は無視する)。
pub fn run_end_system(
    mut chosen: MessageReader<MenuChosen>,
    to_shop: Query<(), With<ToShop>>,
    to_title: Query<(), With<ToTitle>>,
    mut next: ResMut<NextState<AppState>>,
) {
    for MenuChosen(item) in chosen.read() {
        if to_shop.contains(*item) {
            next.set(AppState::Shop);
            return;
        }
        if to_title.contains(*item) {
            next.set(AppState::Title);
            return;
        }
    }
}
