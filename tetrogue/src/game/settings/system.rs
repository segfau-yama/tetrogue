use crate::game::settings::component::Leave;
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// 項目が決定されたら(`MenuChosen`)、`Leave` を持つ項目だけを実行してタイトルへ戻る(ほかの画面の古い `MenuChosen` は無視する)。
pub fn settings_system(
    mut chosen: MessageReader<MenuChosen>,
    leaves: Query<(), With<Leave>>,
    mut next: ResMut<NextState<AppState>>,
) {
    for MenuChosen(item) in chosen.read() {
        if leaves.contains(*item) {
            next.set(AppState::Title);
        }
    }
}
