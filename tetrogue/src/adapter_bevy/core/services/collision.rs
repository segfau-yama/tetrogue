use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino};
use crate::tetris_core::services::collision::CollisionService;
use num_complex::Complex;

/// ミノと盤面の接触を判定する。状態は持たない。
pub struct BevyCollisionService;

impl CollisionService for BevyCollisionService {
    type Mino = Mino;
    type Board = Board;

    /// 盤面のセル(実数)にミノのセル(実部のない虚数)を重ね、実部・虚部がともに 0 でないセルがあれば重なり。
    /// 盤面の外(左右の壁・床・上端より上)は、ブロックがあるものとして扱う。
    fn check_collide(mino: &Mino, board: &Board) -> bool {
        mino.cells().into_iter().any(|Index { i, j }| {
            usize::try_from(i)
                .ok()
                .zip(usize::try_from(j).ok())
                .and_then(|(i, j)| board.rows().get(i).and_then(|line| line.get(j)))
                .is_none_or(|&cell| {
                    let sum = cell + Complex::new(0, mino.kind().id());
                    sum.re != 0 && sum.im != 0
                })
        })
    }
}
