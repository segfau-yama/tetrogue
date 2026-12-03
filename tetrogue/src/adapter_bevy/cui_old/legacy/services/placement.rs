use crate::adapter_bevy::cui_old::legacy::models::board::{Board, Cell};
use crate::adapter_bevy::cui_old::legacy::models::mino::{Index, Mino};
use crate::adapter_bevy::cui_old::legacy::traits::MinoService;
use crate::adapter_bevy::cui_old::legacy::traits::PlacementService;

/// 盤面への置き方を判定する。状態は持たない。
pub struct BevyPlacementService;

impl PlacementService for BevyPlacementService {
    type Board = Board;
    type Mino = Mino;

    fn is_valid(board: &Board, mino: &Mino) -> bool {
        mino.cells().into_iter().all(|index| {
            // 負の座標は、usize に変換すると盤面の外の大きな値になる。
            board
                .cells
                .get(index.i as usize)
                .and_then(|line| line.get(index.j as usize))
                == Some(&Cell::Empty)
        })
    }

    fn lock(board: Board, mino: &Mino) -> Board {
        let locked = mino.cells();
        let cells = board
            .cells
            .into_iter()
            .zip(0..)
            .map(|(line, i)| {
                line.into_iter()
                    .zip(0..)
                    .map(|(old, j)| {
                        if locked.contains(&Index { i, j }) {
                            Cell::Mino(mino.kind)
                        } else {
                            old
                        }
                    })
                    .collect()
            })
            .collect();
        Board { cells, ..board }
    }

    fn hard_drop(board: &Board, mino: Mino) -> Mino {
        let lowered = mino.soft_drop();
        if Self::is_valid(board, &lowered) {
            Self::hard_drop(board, lowered)
        } else {
            mino
        }
    }
}
