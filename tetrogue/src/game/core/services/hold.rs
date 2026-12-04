use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Mino, MinoState};
use std::time::Duration;
use tetris_core::services::hold::HoldService;

/// ホールド。ミノの配列の中で、move 状態のミノと hold 状態のミノを入れ替える。状態は持たない。
///
/// 入れ替えて出るミノは、盤面から決めた出現位置に、北向きで置く。
/// ロックダウンの回数と猶予は、0(この service の既定)で作る。ルールの値(`LockDownRule`)で作り直すのは、呼ぶ側の system。
pub struct HoldSwap;

impl HoldService for HoldSwap {
    type Minos = Vec<Mino>;
    type Board = Board;

    /// lock されているか、move 状態のミノがなければ、そのまま返す。
    /// hold 状態のミノがなければ、move 状態のミノを hold 状態(lock つき)にする。次のミノは `next` が出す。
    /// hold 状態のミノがあれば、move 状態のミノを hold 状態(lock つき)にして、hold 状態だったミノを move 状態にする。
    fn hold(minos: Vec<Mino>, board: &Board) -> Vec<Mino> {
        let moving = minos
            .iter()
            .any(|mino| matches!(mino.state(), MinoState::Move { .. }));
        let locked = minos
            .iter()
            .any(|mino| mino.state() == MinoState::Hold { locked: true });
        if !moving || locked {
            return minos;
        }
        minos
            .into_iter()
            .map(|mino| match mino.state() {
                MinoState::Move { .. } => Mino::new(
                    mino.kind(),
                    mino.kind().spawn_index(board),
                    Direction::North,
                    MinoState::Hold { locked: true },
                ),
                MinoState::Hold { locked: false } => {
                    let index = mino.kind().spawn_index(board);
                    Mino::new(
                        mino.kind(),
                        index,
                        Direction::North,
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
                _ => mino,
            })
            .collect()
    }

    fn unlock_hold(minos: Vec<Mino>) -> Vec<Mino> {
        minos
            .into_iter()
            .map(|mino| match mino.state() {
                MinoState::Hold { .. } => Mino::new(
                    mino.kind(),
                    mino.index(),
                    mino.direction(),
                    MinoState::Hold { locked: false },
                ),
                _ => mino,
            })
            .collect()
    }
}
