use crate::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use std::time::Duration;
use tetris_core::services::spawn::SpawnService;

/// next 状態のミノを、この数以上に保つ。古典ルールでは表示しないが、内部では補充する。
pub const NEXT_LEN: usize = 7;
/// `supply` が1回で返すミノの数。
pub const SUPPLY_LEN: usize = 7;

/// ミノの出現と、next 状態のミノの補充を行う。順番は完全ランダム(7種1巡ではない)。状態は持たない。
///
/// `supply` と `next` は盤面を受け取れないため、出現位置は next 状態のミノが持つ `index` をそのまま使う。
/// `supply` が返すミノの位置は仮(原点)なので、呼び出し側が `MinoKind::spawn_index` で置き直す。
pub struct RandomSpawn;

impl SpawnService for RandomSpawn {
    type Minos = Vec<Mino>;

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
    /// 位置は、next 状態のミノが持つ `index`。
    fn next(minos: Vec<Mino>) -> Vec<Mino> {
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
                    mino.index(),
                    Direction::North,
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
