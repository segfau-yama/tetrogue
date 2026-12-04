use std::time::Duration;

/// ミノ固有の動き。
/// どのメソッドも、ミノを受け取り、変換したミノを返す。
/// 盤面との衝突判定は含まない。判定は `CollisionService::check_collide` で行い、接触するなら結果を捨てる。
///
/// 操作中のミノは「直前の操作が回転だったか」と、ロックダウンの状態(接地中のカウントダウンの時間と、確定までの残り回数)を持つ。
/// `rotate_cw` / `rotate_ccw` は回転を記録し、`left_shift` / `right_shift` / `soft_drop` / `fall` は解除する。
/// 操作中(move 状態)以外のミノには、回転の記録もロックダウンの操作も働かない。
///
/// ロックダウン: 接地中に一定時間(0.5秒)のカウントダウンを行い、時間が 0 になったら確定する。
/// 操作があればカウントダウンをやり直し、確定までの回数を 1 減らす。回数が 0 のミノだけが固定できる。
pub trait MinoLogic {
    type Mino;

    /// 左に1マス移動する。回転の記録を解除する。
    fn left_shift(mino: Self::Mino) -> Self::Mino;
    /// 右に1マス移動する。回転の記録を解除する。
    fn right_shift(mino: Self::Mino) -> Self::Mino;
    /// ソフトドロップで1マス下げる。回転の記録を解除する。
    fn soft_drop(mino: Self::Mino) -> Self::Mino;
    /// 重力で1マス下げる。回転の記録を解除する。
    fn fall(mino: Self::Mino) -> Self::Mino;
    /// 時計回りに90度回転する(補正位置は試さない)。回転だったことを記録する。
    fn rotate_cw(mino: Self::Mino) -> Self::Mino;
    /// 反時計回りに90度回転する(補正位置は試さない)。回転だったことを記録する。
    fn rotate_ccw(mino: Self::Mino) -> Self::Mino;
    /// ロックダウンを確定させる(回数を 0 にする)。以降、`PlacementService::lock` で固定できる。
    /// ハードドロップなどの強制固定に使う。
    fn lock_down(mino: Self::Mino) -> Self::Mino;
    /// 接地中の移動・回転で、ロックダウンのやり直しを1回使う。
    /// 回数を 1 減らし(0 のままなら 0)、カウントダウンの時間を最初に戻す。
    fn reset_lock_down(mino: Self::Mino) -> Self::Mino;
    /// 接地中に毎フレーム呼ぶ。カウントダウンの時間を `delta` だけ減らし、0 になったら回数を 0 にする(確定する)。
    fn tick_lock_down(mino: Self::Mino, delta: Duration) -> Self::Mino;
}
