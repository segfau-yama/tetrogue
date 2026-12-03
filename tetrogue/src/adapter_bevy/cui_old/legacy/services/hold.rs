use super::BevySpawnService;
use crate::adapter_bevy::cui_old::legacy::models::board::Board;
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::Mino;
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::legacy::traits::HoldService;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;

/// ホールドを行う。状態は持たない。
pub struct BevyHoldService;

impl HoldService for BevyHoldService {
    type Board = Board;
    type Hold = Hold;
    type Next = Next;
    type Mino = Mino;

    fn hold(board: &Board, hold: Hold, next: Next, mino: Mino) -> (Hold, Next, Mino) {
        if hold.used {
            return (hold, next, mino);
        }
        // ホールド中のミノがあれば Next の先頭に入れ、すぐに出す。
        let next = Next(hold.kind.into_iter().chain(next.0).collect());
        let (next, spawned) = BevySpawnService::spawn(board, next);
        let hold = Hold {
            kind: Some(mino.kind),
            used: true,
        };
        (hold, next, spawned)
    }

    fn unlock_hold(hold: Hold) -> Hold {
        Hold {
            used: false,
            ..hold
        }
    }
}
