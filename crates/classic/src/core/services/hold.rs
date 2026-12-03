use crate::core::models::board::Board;
use crate::core::models::mino::{Direction, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoState};
use tetris_core::services::hold::HoldService;

/// ホールドを行う。状態は持たない。
pub struct BevyHoldService;

impl HoldService for BevyHoldService {
    type Minos = Vec<Mino>;
    type Board = Board;

    fn hold(minos: Vec<Mino>, _board: &Board) -> Vec<Mino> {
        let locked = minos
            .iter()
            .any(|mino| mino.state() == MinoState::Hold { locked: true });
        let moving = minos
            .iter()
            .any(|mino| matches!(mino.state(), MinoState::Move { .. }));
        if !moving || locked {
            return minos;
        }
        minos
            .into_iter()
            .map(|mino| match mino.state() {
                // 操作中のミノは、出現位置に戻して hold 状態にし、lock する。
                MinoState::Move { .. } => Mino::new(
                    mino.kind(),
                    mino.kind().spawn_index(),
                    Direction::North,
                    MinoState::Hold { locked: true },
                ),
                // すでにあった hold 状態のミノは、出現位置で move 状態にする。
                MinoState::Hold { .. } => Mino::new(
                    mino.kind(),
                    mino.kind().spawn_index(),
                    Direction::North,
                    MinoState::Move {
                        count: LOCK_DOWN_COUNT,
                        timer: LOCK_DOWN_TIME,
                        last_rotation: None,
                    },
                ),
                MinoState::Next { .. } => mino,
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
