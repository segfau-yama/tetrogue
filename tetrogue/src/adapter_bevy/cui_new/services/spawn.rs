use super::CuiServices;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::adapter_bevy::core::services::BevySpawnService;
use crate::tetris_core::services::spawn::SpawnService;

/// ミノの配列(`join` でまとめたもの)を、そのまま core に渡す。
impl SpawnService for CuiServices {
    type Minos = Vec<Mino>;

    fn seven_bag() -> Vec<Mino> {
        BevySpawnService::seven_bag()
    }

    fn fill_next(minos: Vec<Mino>) -> Vec<Mino> {
        BevySpawnService::fill_next(minos)
    }

    fn next(minos: Vec<Mino>) -> Vec<Mino> {
        BevySpawnService::next(minos)
    }
}
