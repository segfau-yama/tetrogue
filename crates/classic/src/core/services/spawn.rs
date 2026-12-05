use crate::core::models::board::Board;
use crate::core::models::mino::{
    Direction, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
};
use rand::seq::IndexedRandom;
use tetris_core::services::spawn::SpawnService;
use tetris_core::services::supply::SupplyService;

/// next 状態のミノを、この数以上に保つ(表示数)。
pub const NEXT_LEN: usize = 7;

/// ミノの出現と、next 状態のミノの補充を行う。状態は持たない。
pub struct BevySpawnService;

impl SupplyService for BevySpawnService {
    type Minos = Vec<Mino>;

    /// `rand` の `choose_multiple` で、7種から7個を重複なしで選ぶ。選ばれる順番もランダムになる。
    /// カウントは 0 から順に振る。
    fn supply() -> Vec<Mino> {
        MinoKind::ALL
            .choose_multiple(&mut rand::rng(), MinoKind::ALL.len())
            .zip(0..)
            .map(|(&kind, count)| {
                Mino::new(
                    kind,
                    kind.spawn_index(),
                    Direction::North,
                    MinoState::Next { count },
                )
            })
            .collect()
    }
}

impl SpawnService for BevySpawnService {
    type Minos = Vec<Mino>;
    type Board = Board;

    /// 補充したミノのカウントは、いまある next 状態のミノの数から続ける。
    fn fill_next(minos: Vec<Mino>) -> Vec<Mino> {
        let waiting = minos
            .iter()
            .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
            .count() as u32;
        if waiting as usize >= NEXT_LEN {
            return minos;
        }
        let bag = Self::supply().into_iter().map(|mino| match mino.state() {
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
        minos.into_iter().chain(bag).collect()
    }

    /// 出したあと、残りの next 状態のミノのカウントを 1 減らす。
    /// 出現位置は固定で、盤面は使わない。
    fn next(minos: Vec<Mino>, _board: &Board) -> Vec<Mino> {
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
                    mino.kind().spawn_index(),
                    Direction::North,
                    MinoState::Move {
                        count: LOCK_DOWN_COUNT,
                        timer: LOCK_DOWN_TIME,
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
