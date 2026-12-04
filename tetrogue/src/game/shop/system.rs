use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::AppState;
use crate::game::shop::component::Leave;
use bevy::prelude::*;

/// 項目が決定されたら(`MessageReader<MenuChosen>`)、その項目を実行する。選択と決定を見るのは `menu_input_system`。
/// 動くのは、`Leave` を持つ項目だけ(ほかの画面の項目の古い `MenuChosen` は無視する)。「もどる」は、タイトルへ戻る。
pub fn shop_system(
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
