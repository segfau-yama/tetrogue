use crate::adapter_bevy::cui_old::legacy::models::board::Board;
use crate::adapter_bevy::cui_old::legacy::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;
use rand::seq::IndexedRandom;

/// ミノの出現と Next の補充を行う。状態は持たない。
pub struct BevySpawnService;

impl SpawnService for BevySpawnService {
    type Board = Board;
    type Next = Next;
    type Mino = Mino;

    fn fill_next(next: Next) -> Next {
        // 7種から7個を重複なしで選ぶ。選ばれる順番もランダムになる。
        let kinds = MinoKind::ALL.choose_multiple(&mut rand::rng(), MinoKind::ALL.len());
        Next(next.0.into_iter().chain(kinds.copied()).collect())
    }

    fn spawn(board: &Board, next: Next) -> (Next, Mino) {
        let (&kind, rest) = next
            .0
            .split_first()
            .expect("Next が空。先に fill_next で補充する");
        // 形の行列を盤面の中央に置き、上端を隠し行の最下段に合わせる。
        let index = Index {
            i: board.hidden_rows as i32 - 1,
            j: (board.width as i32 - kind.shape().len() as i32) / 2,
        };
        (Next(rest.to_vec()), Mino::new(kind, index))
    }
}
