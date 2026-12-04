use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use crate::game::core::services::spawn::fill_with;
use crate::game::core::services::spawn::random::RandomSpawn;
use std::collections::BTreeMap;
use tetris_core::services::spawn::SpawnService;

/// 7種1巡の供給。7種を1つの袋にして、順番をシャッフルして補充する。状態は持たない。
///
/// 補充は袋ごと(`supply` は7個)に後ろへ足すので、待ち行列は、先頭から7個ずつ必ず全種がそろう。
/// 出現(`next`)は `RandomSpawn` と同じ。
pub struct SevenBagSpawn;

impl SpawnService for SevenBagSpawn {
    type Minos = Vec<Mino>;
    type Board = Board;

    /// 7種を1つずつ、ランダムな順で返す。カウントは 0 から順に振る。
    /// ランダムな値を鍵にした `BTreeMap` に入れて、鍵の順に取り出す(鍵が同じでも、種類の番号で区別する)。
    fn supply() -> Vec<Mino> {
        MinoKind::ALL
            .into_iter()
            .map(|kind| ((rand::random::<u64>(), kind.id()), kind))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .zip(0..)
            .map(|(kind, count)| {
                Mino::new(
                    kind,
                    Index { i: 0, j: 0 },
                    Direction::North,
                    MinoState::Next { count },
                )
            })
            .collect()
    }

    fn fill_next(minos: Vec<Mino>) -> Vec<Mino> {
        fill_with(minos, Self::supply)
    }

    fn next(minos: Vec<Mino>, board: &Board) -> Vec<Mino> {
        RandomSpawn::next(minos, board)
    }
}
