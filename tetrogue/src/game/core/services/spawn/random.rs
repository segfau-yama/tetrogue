use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use std::time::Duration;
use tetris_core::services::spawn::SpawnService;

/// 内部の待ち行列(next 状態のミノ)の長さ。この数以上に保つ。
/// 画面に出す Next の数とは別のデータで、レリックやボスで変わる(段階3で Component にする)。
/// 表示数は `NEXT_LEN` 以下にする。古典ルールでは表示しないが、内部では補充する。
pub const NEXT_LEN: usize = 7;
/// `supply` が1回で返すミノの数。
pub const SUPPLY_LEN: usize = 7;

/// ミノの出現と、next 状態のミノの補充を行う。順番は完全ランダム(7種1巡ではない)。状態は持たない。
///
/// 出現位置は、`next` が受け取る盤面から `MinoKind::spawn_index` で決める。
/// `supply` が返すミノの `index` は仮の値(原点)で、`next` で move 状態になるときに置き直される。
pub struct RandomSpawn;

impl SpawnService for RandomSpawn {
    type Minos = Vec<Mino>;
    type Board = Board;

    /// 種類を、重複を許して `SUPPLY_LEN` 個選ぶ。カウントは 0 から順に振る。
    fn supply() -> Vec<Mino> {
        (0..SUPPLY_LEN as u32)
            .map(|count| {
                Mino::new(
                    MinoKind::ALL[rand::random_range(0..MinoKind::ALL.len())],
                    Index { i: 0, j: 0 },
                    Direction::North,
                    MinoState::Next { count },
                )
            })
            .collect()
    }

    /// 補充したミノのカウントは、いまある next 状態のミノの数から続ける。
    fn fill_next(minos: Vec<Mino>) -> Vec<Mino> {
        let waiting = minos
            .iter()
            .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
            .count() as u32;
        if waiting as usize >= NEXT_LEN {
            return minos;
        }
        let supplied = Self::supply().into_iter().map(|mino| match mino.state() {
            MinoState::Next { count } => Mino::new(
                mino.kind(),
                mino.index(),
                mino.direction(),
                MinoState::Next {
                    count: count + waiting,
                },
            ),
            _ => mino,
        });
        minos.into_iter().chain(supplied).collect()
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
                MinoState::Next { count: 0 } => Mino::new(
                    mino.kind(),
                    mino.kind().spawn_index(board),
                    Direction::North,
                    // 古典ルール: ロックダウンなし。ロックダウンを有効にするときは、`timer` を `lock_time` で始めること。
                    // `count > 0` でも `timer` が 0 だと、最初の `tick_lock_down` で固定される。
                    MinoState::Move {
                        count: 0,
                        timer: Duration::ZERO,
                        lock_time: Duration::ZERO,
                        last_rotation: None,
                    },
                ),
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
