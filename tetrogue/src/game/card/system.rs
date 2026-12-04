use crate::game::card::component::Pick;
use crate::game::shared::component::Player;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::AppState;
use crate::game::shared::system::Grant;
use bevy::prelude::*;

/// 項目が決定されたら(`MessageReader<MenuChosen>`)、選んだカードの定義に `Grant` を積んで、戦闘(次の階)へ進む。選択と決定を見るのは `menu_input_system`。
/// 動くのは、`Pick` を持つ項目だけ(レリックの段の項目の、古い `MenuChosen` は無視する)。取らない選択はない。
pub fn card_system(
    mut commands: Commands,
    mut chosen: MessageReader<MenuChosen>,
    picks: Query<&Pick>,
    player: Single<Entity, With<Player>>,
    mut next: ResMut<NextState<AppState>>,
) {
    for MenuChosen(item) in chosen.read() {
        let Ok(pick) = picks.get(*item) else {
            continue;
        };
        commands
            .entity(pick.definition())
            .queue(Grant::new(*player));
        next.set(AppState::Battle);
        return;
    }
}
