use super::system::shop_system;
use super::view::{shop_setup_system, shop_view_system};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::system::menu_input_system;
use crate::game::shared::ui::view::menu_view_system;
use bevy::prelude::*;

/// ショップ画面の作成(`OnEnter(Shop)`)と、ショップの間の system。メニューの選択と描画は `shared/ui`。
/// 決定(`shop_system`)は選択のあと、画面の文字の書き換え(`shop_view_system`)は決定のあとで、メニューの描画の前に動く(買った同じ更新で、項目が描き直される)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Shop), shop_setup_system)
            .add_systems(
                Update,
                (
                    shop_system.after(menu_input_system),
                    shop_view_system.after(shop_system).before(menu_view_system),
                )
                    .run_if(in_state(AppState::Shop)),
            );
    }
}
