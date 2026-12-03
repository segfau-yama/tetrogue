use crate::game::board::component::Defeated;
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::services::spawn::random::RandomSpawn;
use crate::game::mino::component::LockDown;
use crate::game::next::component::NextVisible;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use tetris_core::services::spawn::SpawnService;

/// next 状態のミノが `NEXT_LEN` 個未満なら、`fill_next` で補充する(足りない分の Entity を作る。戦闘が終わると消える)。
/// 画面に出す数(`NextVisible`)とは関係なく、内部の待ち行列を保つ。
pub fn refill_system(mut commands: Commands, minos: Query<&Mino>) {
    let waiting = minos.iter().copied().collect::<Vec<_>>();
    for new in RandomSpawn::fill_next(waiting.clone())
        .iter()
        .skip(waiting.len())
    {
        commands.spawn((*new, DespawnOnExit(AppState::Battle)));
    }
}

/// 操作中のミノがなければ、`next` で次のミノを出す。出現位置は盤面から決まる。
/// 出たミノのロックダウンは、プレイヤーの `LockDown` の値で始める(`timer` を `lock_time` で始める)。
/// 古典ルールの `LockDown` は回数 0・猶予 0 なので、接地した瞬間に固定される。
pub fn spawn_system(
    player: Single<(&Board, &LockDown), Without<Defeated>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, lock_down) = *player;
    let before = minos.iter().copied().collect::<Vec<_>>();
    let after = RandomSpawn::next(before.clone(), board);
    for ((mut mino, old), new) in minos.iter_mut().zip(before).zip(after) {
        let spawned = match (old.state(), new.state()) {
            (MinoState::Next { .. }, MinoState::Move { last_rotation, .. }) => Mino::new(
                new.kind(),
                new.index(),
                new.direction(),
                MinoState::Move {
                    count: lock_down.count(),
                    timer: lock_down.time(),
                    lock_time: lock_down.time(),
                    last_rotation,
                },
            ),
            _ => new,
        };
        mino.set_if_neq(spawned);
    }
}

/// プレイヤー(`Board` の Entity)に、画面に出す Next の数を付ける。`Board` が追加されたときに動く。古典ルールは表示しない(0)。
pub fn rule_setup_system(add: On<Add<Board>>, mut commands: Commands) {
    commands.entity(add.entity).insert(NextVisible::default());
}
