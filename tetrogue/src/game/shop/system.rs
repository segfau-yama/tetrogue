use crate::game::save::component::Profile;
use crate::game::save::store::SaveStore;
use crate::game::shared::component::{Limit, Price, Relic};
use crate::game::shared::message::MenuChosen;
use crate::game::shared::schedule::AppState;
use crate::game::shop::component::{Buy, Leave};
use bevy::prelude::*;

/// 項目が決定されたら(`MessageReader<MenuChosen>`)、その項目を実行する。選択と決定を見るのは `menu_input_system`。
/// 動くのは、`Buy` か `Leave` を持つ項目だけ(タイトルなど、ほかの画面の項目の古い `MenuChosen` は無視する)。
/// 「買う」(`Buy`)は、`Profile::buy` で買えたときだけ `Profile` を書き換えて保存する(ゴールドが足りない、売り切れのときは何もしない)。
/// 項目の文字と、ゴールドの表示は、`Profile` が変わったあとに `shop_view_system` が書き換える。「もどる」(`Leave`)は、タイトルへ戻る。
pub fn shop_system(
    mut chosen: MessageReader<MenuChosen>,
    buys: Query<&Buy>,
    leaves: Query<(), With<Leave>>,
    definitions: Query<(&Name, &Price, &Limit), With<Relic>>,
    mut profile: ResMut<Profile>,
    store: Res<SaveStore>,
    mut next: ResMut<NextState<AppState>>,
) {
    for MenuChosen(item) in chosen.read() {
        if leaves.contains(*item) {
            next.set(AppState::Title);
        }
        let Ok(buy) = buys.get(*item) else {
            continue;
        };
        let Ok((name, price, limit)) = definitions.get(buy.definition()) else {
            continue;
        };
        let owned = profile.relic(name);
        // 読むだけでは `Profile` を変えたことにならないので、買えたときだけ書き込む。
        if let Some(bought) = profile
            .clone()
            .buy(name, price.for_next(owned), limit.get())
        {
            *profile = bought;
            store.save(&profile);
        }
    }
}
