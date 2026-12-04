use crate::game::board::component::{Defeated, Field};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::mino::component::LockDownRule;
use crate::game::next::component::NextCount;
use crate::game::shared::component::Player;
use crate::game::shared::schedule::AppState;
use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use tetris_core::services::spawn::SpawnService;

/// next 状態のミノが `NEXT_LEN` 個未満なら、`fill_next` で補充する(足りない分の Entity を作る。戦闘が終わると消える)。
/// 補充の仕方は、`S`(供給の規則)で選ぶ。`SevenBag` の有無で、`S` と `Rule`(`Player` の絞り込み)を変えて2回登録し、合うほうだけが動く。
/// 画面に出す数(`NextCount`)とは関係なく、内部の待ち行列を保つ。
/// 敗北したら止まる。
pub fn refill_system<S: SpawnService<Minos = Vec<Mino>, Board = Board>, Rule: QueryFilter>(
    mut commands: Commands,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    _rule: Single<(), (With<Player>, Rule)>,
    minos: Query<&Mino>,
) {
    let waiting = minos.iter().copied().collect::<Vec<_>>();
    let filled = S::fill_next(waiting.clone());
    for new in filled.iter().skip(waiting.len()) {
        commands.spawn((*new, DespawnOnExit(AppState::Battle)));
    }
}

/// 操作中のミノがなければ、`next` で次のミノを出す。出現位置は盤面から決まる。供給の規則の選び方は `refill_system` と同じ(`S` と `Rule`)。
/// 出たミノのロックダウンは、プレイヤーの `LockDownRule` の値で始める(`LockDownRule::apply`)。
/// 古典ルールの `LockDownRule` は回数 0・猶予 0 なので、接地した瞬間に固定される。
pub fn spawn_system<S: SpawnService<Minos = Vec<Mino>, Board = Board>, Rule: QueryFilter>(
    board: Single<&Board, Without<Defeated>>,
    lock_down: Single<&LockDownRule, (With<Player>, Rule)>,
    mut minos: Query<&mut Mino>,
) {
    let before = minos.iter().copied().collect::<Vec<_>>();
    let after = S::next(before.clone(), &board);
    for ((mut mino, old), new) in minos.iter_mut().zip(before).zip(after) {
        let spawned = match (old.state(), new.state()) {
            (MinoState::Next { .. }, MinoState::Move { .. }) => lock_down.apply(new),
            _ => new,
        };
        mino.set_if_neq(spawned);
    }
}

/// プレイヤーに、Next の表示数(`NextCount`)の基準値(0。表示しない)を付ける。`Player` が追加されたときに動く。
/// 順番の規則(`SevenBag`)の印は付けない(ないのが古典ルールの完全ランダム)。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands) {
    commands.entity(add.entity).insert(NextCount::default());
}
