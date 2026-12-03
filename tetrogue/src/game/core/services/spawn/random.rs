use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use crate::game::core::services::spawn::NEXT_LEN;
use std::time::Duration;
use tetris_core::services::spawn::SpawnService;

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

/// next 状態のミノが `NEXT_LEN` 個未満なら、`supply` で作ったミノを、カウントを続けて後ろに足す。
/// 補充の仕方(カウントの振り直し)は、供給の規則によらず同じなので、`SevenBagSpawn` も使う。
pub fn fill_with(minos: Vec<Mino>, supply: fn() -> Vec<Mino>) -> Vec<Mino> {
    let waiting = minos
        .iter()
        .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
        .count() as u32;
    if waiting as usize >= NEXT_LEN {
        return minos;
    }
    let supplied = supply().into_iter().map(|mino| match mino.state() {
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
