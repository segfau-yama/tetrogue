use super::CuiServices;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::adapter_bevy::core::services::BevyHoldService;
use crate::tetris_core::services::hold::HoldService;

/// ミノの配列(`join` でまとめたもの)を、そのまま core に渡す。
impl HoldService for CuiServices {
    type Minos = Vec<Mino>;

    fn hold(minos: Vec<Mino>) -> Vec<Mino> {
        BevyHoldService::hold(minos)
    }

    fn unlock_hold(minos: Vec<Mino>) -> Vec<Mino> {
        BevyHoldService::unlock_hold(minos)
    }
}
