use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::services::collision::CollisionService;

/// ミノと盤面の接触を判定する。状態は持たない。
pub struct BevyCollisionService;

impl CollisionService for BevyCollisionService {
    type Mino = Mino;
    type Board = Board;

    /// 盤面のセル(実数)にミノのセル(虚数)を重ね、実部・虚部がともに 0 でないセルがあれば重なり。
    /// 盤面の外(左右の壁・床・上端より上)は、ブロックがあるものとして扱う。
    fn check_collide(mino: &Mino, board: &Board) -> bool {
        mino.cells()
            .into_iter()
            .any(|index| (board.at(index) + mino.cell()).is_overlapped())
    }
}
