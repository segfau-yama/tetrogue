use crate::adapter_bevy::core::models::mino::{LOCK_DOWN_RESETS, Mino, MinoState};
use crate::tetris_core::services::hold::HoldService;

/// ホールドを行う。状態は持たない。
pub struct BevyHoldService;

impl HoldService for BevyHoldService {
    type Minos = Vec<Mino>;

    fn hold(minos: Vec<Mino>) -> Vec<Mino> {
        let held = minos
            .iter()
            .find(|mino| mino.state == MinoState::Hold)
            .copied();
        let moving = minos.iter().any(|mino| mino.state == MinoState::Move);
        if !moving || held.is_some_and(|mino| mino.locked) {
            return minos;
        }
        minos
            .into_iter()
            .map(|mino| match mino.state {
                // 操作中のミノは、出現位置に戻して hold 状態にし、lock する。
                MinoState::Move => Mino {
                    locked: true,
                    ..Mino::spawned(mino.kind, MinoState::Hold, 0)
                },
                // すでにあった hold 状態のミノは、出現位置で move 状態にする。
                MinoState::Hold => Mino::spawned(mino.kind, MinoState::Move, LOCK_DOWN_RESETS),
                MinoState::Next => mino,
            })
            .collect()
    }

    fn unlock_hold(minos: Vec<Mino>) -> Vec<Mino> {
        minos
            .into_iter()
            .map(|mino| match mino.state {
                MinoState::Hold => Mino {
                    locked: false,
                    ..mino
                },
                _ => mino,
            })
            .collect()
    }
}
