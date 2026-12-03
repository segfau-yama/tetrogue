//! 旧 `tetris_core` のトレイト(比較用に cui_old だけが使う)。
/// ミノ固有の動き。各エンジンが自前の Mino struct に実装する。
/// どのメソッドも `self` だけを受け取り、動かした後の `Self` を返す。
/// 盤面との衝突判定は行わない。判定は `PlacementService::is_valid` で行い、不可なら結果を捨てる。
pub trait MinoService: Sized {
    /// 左に1マス移動する。
    fn shift_left(self) -> Self;
    /// 右に1マス移動する。
    fn shift_right(self) -> Self;
    /// 時計回りに90度回転する(壁蹴りは含まない)。
    fn rotate_cw(self) -> Self;
    /// 反時計回りに90度回転する(壁蹴りは含まない)。
    fn rotate_ccw(self) -> Self;
    /// 180度回転する(壁蹴りは含まない)。
    fn rotate_half(self) -> Self;
    /// 1マス下げる。
    fn soft_drop(self) -> Self;
}

/// 盤面固有の動き。各エンジンが自前の Board struct に実装する。
/// `self` だけを受け取り、変更後の `Self` を返す。
pub trait BoardService: Sized {
    /// 揃った行を消して詰める。
    fn clear_lines(self) -> Self;
}


/// Board と Mino にまたがるルール。
pub trait PlacementService {
    type Board: BoardService;
    type Mino: MinoService;

    /// ミノが盤面内に収まり、固定済みブロックと重ならないか。
    fn is_valid(board: &Self::Board, mino: &Self::Mino) -> bool;
    /// ミノを固定した盤面を返す。`is_valid` が真のときだけ呼ぶ。
    fn lock(board: Self::Board, mino: &Self::Mino) -> Self::Board;
    /// 着地するまで落としたミノを返す。盤面には固定しない。
    fn hard_drop(board: &Self::Board, mino: Self::Mino) -> Self::Mino;
}

/// Board / Next / Mino にまたがるルール(ミノの供給)。
pub trait SpawnService {
    type Board;
    type Next;
    type Mino;

    /// 7種を1巡分、順番をシャッフルして Next の末尾に追加する。
    fn fill_next(next: Self::Next) -> Self::Next;
    /// Next の先頭のミノを、盤面の出現位置に出す。Next が空のときは呼ばない。
    /// 戻り値は (先頭を除いた Next, 出したミノ)。
    fn spawn(board: &Self::Board, next: Self::Next) -> (Self::Next, Self::Mino);
}

/// Board / Hold / Next / Mino にまたがるルール。1回のロックにつき1回だけホールドできる。
pub trait HoldService {
    type Board;
    type Hold;
    type Next;
    type Mino;

    /// 操作中のミノをホールドし、代わりのミノを盤面の出現位置に出す。
    /// ホールド枠が空なら Next の先頭のミノを、あればホールド中のミノを出す。
    /// 使用済みなら、受け取った値をそのまま返す。
    /// ホールド枠と Next がどちらも空のときは呼ばない。
    fn hold(
        board: &Self::Board,
        hold: Self::Hold,
        next: Self::Next,
        mino: Self::Mino,
    ) -> (Self::Hold, Self::Next, Self::Mino);
    /// ミノがロックされたときに、ホールドの使用済みを解除する。
    fn unlock_hold(hold: Self::Hold) -> Self::Hold;
}

