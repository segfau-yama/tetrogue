use crate::adapter_bevy::cui_old::legacy::models::board::{Board, Cell};
use crate::adapter_bevy::cui_old::legacy::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::config::BoardConfig;

pub(super) fn board() -> Board {
    Board::new(10, 20, 2)
}

/// 最下段の左6マスを埋めた盤面。
pub(super) fn board_with_bottom_six() -> Board {
    let board = board();
    let cells = board
        .cells
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.iter()
                .enumerate()
                .map(|(j, &cell)| {
                    if i == 21 && j < 6 {
                        Cell::Mino(MinoKind::Z)
                    } else {
                        cell
                    }
                })
                .collect()
        })
        .collect();
    Board { cells, ..board }
}

/// 最下段の右4マスに収まる I ミノ。
pub(super) fn bottom_i() -> Mino {
    Mino::new(MinoKind::I, Index { i: 20, j: 6 })
}

pub(super) fn next(kinds: &[MinoKind]) -> Next {
    Next(kinds.to_vec())
}

pub(super) fn spawned(kind: MinoKind) -> Mino {
    Mino::new(
        kind,
        Index {
            i: 1,
            j: (10 - kind.shape().len() as i32) / 2,
        },
    )
}

pub(super) fn config() -> BoardConfig {
    BoardConfig {
        width: 10,
        visible_rows: 20,
        hidden_rows: 2,
        next_visible_count: 5,
        gravity_seconds: 1.0,
    }
}
