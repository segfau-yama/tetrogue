use crate::game::board::component::{Defeated, Field};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::services::spawn::random::RandomSpawn;
use crate::game::core::services::spawn::seven_bag::SevenBagSpawn;
use crate::game::mino::component::LockDown;
use crate::game::next::component::{NextVisible, SpawnRule};
use crate::game::shared::component::Player;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use tetris_core::services::spawn::SpawnService;

/// next 状態のミノが `NEXT_LEN` 個未満なら、`fill_next` で補充する(足りない分の Entity を作る。戦闘が終わると消える)。
/// 補充の仕方は、供給のルール(`SpawnRule`)で選ぶ。画面に出す数(`NextVisible`)とは関係なく、内部の待ち行列を保つ。
/// 敗北したら止まる。
pub fn refill_system(
    mut commands: Commands,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    rule: Single<&SpawnRule, With<Player>>,
    minos: Query<&Mino>,
) {
    let waiting = minos.iter().copied().collect::<Vec<_>>();
    let filled = match *rule {
        SpawnRule::Random => RandomSpawn::fill_next(waiting.clone()),
        SpawnRule::SevenBag => SevenBagSpawn::fill_next(waiting.clone()),
    };
    for new in filled.iter().skip(waiting.len()) {
        commands.spawn((*new, DespawnOnExit(AppState::Battle)));
    }
}

/// 操作中のミノがなければ、`next` で次のミノを出す。出現位置は盤面から決まる。
/// 出たミノのロックダウンは、プレイヤーの `LockDown` の値で始める(`LockDown::apply`)。
/// 古典ルールの `LockDown` は回数 0・猶予 0 なので、接地した瞬間に固定される。
pub fn spawn_system(
    board: Single<&Board, Without<Defeated>>,
    rules: Single<(&LockDown, &SpawnRule), With<Player>>,
    mut minos: Query<&mut Mino>,
) {
    let (lock_down, rule) = *rules;
    let before = minos.iter().copied().collect::<Vec<_>>();
    let after = match rule {
        SpawnRule::Random => RandomSpawn::next(before.clone(), &board),
        SpawnRule::SevenBag => SevenBagSpawn::next(before.clone(), &board),
    };
    for ((mut mino, old), new) in minos.iter_mut().zip(before).zip(after) {
        let spawned = match (old.state(), new.state()) {
            (MinoState::Next { .. }, MinoState::Move { .. }) => lock_down.apply(new),
            _ => new,
        };
        mino.set_if_neq(spawned);
    }
}

/// プレイヤーに、Next のルールの値(`NextVisible`、`SpawnRule`)の既定値を付ける。`Player` が追加されたときに動く。
/// 古典ルールは、表示しない(0)、完全ランダム。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands) {
    commands
        .entity(add.entity)
        .insert((NextVisible::default(), SpawnRule::default()));
}
