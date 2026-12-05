use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Mino, MinoKind, MinoState};
use crate::game::core::services::spawn::fill_with;
use std::time::Duration;
use tetris_core::services::spawn::SpawnService;
use tetris_core::services::supply::SupplyService;

/// `supply` が1回で返すミノの数。
pub const SUPPLY_LEN: usize = 7;

/// ミノの供給・補充と出現を行う。順番は完全ランダム(7種1巡ではない)。状態は持たない。
///
/// 出現位置は、`next` が受け取る盤面から `MinoKind::spawn_index` で決める。
/// `fill_next` が作るミノの `index` は仮の値(原点)で、`next` で move 状態になるときに置き直される。
pub struct RandomSpawn;

impl SupplyService for RandomSpawn {
    type Minos = Vec<MinoKind>;

    /// 種類を、重複を許して `SUPPLY_LEN` 個選ぶ。
    fn supply() -> Vec<MinoKind> {
        (0..SUPPLY_LEN)
            .map(|_| MinoKind::ALL[rand::random_range(0..MinoKind::ALL.len())])
            .collect()
    }
}

impl SpawnService for RandomSpawn {
    type Minos = Vec<Mino>;
    type Board = Board;

    /// 補充したミノのカウントは、いまある next 状態のミノの数から続ける。
    fn fill_next(minos: Vec<Mino>) -> Vec<Mino> {
        fill_with(minos, Self::supply)
    }

    /// 出したあと、残りの next 状態のミノのカウントを 1 減らす。
    /// 古典ルールの出現時は、ロックダウンの回数・猶予とも 0(接地した瞬間に固定)。
    /// 位置は、盤面の幅と隠し行から決まる出現位置。
    fn next(minos: Vec<Mino>, board: &Board) -> Vec<Mino> {
        let has_move = minos
            .iter()
            .any(|mino| matches!(mino.state(), MinoState::Move { .. }));
        let has_head = minos
            .iter()
            .any(|mino| mino.state() == MinoState::Next { count: 0 });
        if has_move || !has_head {
            return minos;
        }
        minos
            .into_iter()
            .map(|mino| match mino.state() {
                MinoState::Next { count: 0 } => {
                    let index = mino.kind().spawn_index(board);
                    Mino::new(
                        mino.kind(),
                        index,
                        Direction::North,
                        // この service の既定はロックダウンなし(ゲームでは呼ぶ側が `LockDownRule::apply` で上書きする)。ロックダウンを有効にするときは、`timer` を `lock_time` で始めること。
                        // `count > 0` でも `timer` が 0 だと、最初の `tick_lock_down` で固定される。
                        // 最下行(`lowest`)は出現した行。回数の出現時の値(`count_max`)は、`count` と同じ。
                        MinoState::Move {
                            count: 0,
                            timer: Duration::ZERO,
                            lock_time: Duration::ZERO,
                            last_rotation: None,
                            lowest: index.i,
                            count_max: 0,
                        },
                    )
                }
                MinoState::Next { count } => Mino::new(
                    mino.kind(),
                    mino.index(),
                    mino.direction(),
                    MinoState::Next { count: count - 1 },
                ),
                _ => mino,
            })
            .collect()
    }
}
