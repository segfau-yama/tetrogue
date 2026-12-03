use std::time::Duration;

/// 得点板固有の動き。
/// 得点板は、得点・消去ライン数の合計・コンボ・Back-to-Back・直前の消去ライン数・スピン・パーフェクトクリアを持つ。
/// レベルは、消去ライン数の合計から求める。
pub trait ScoreBoardModel {
    type ScoreBoard;

    /// 得点板に記録した、直前の消去ライン数・スピン・パーフェクトクリアから、
    /// 得点・消去ライン数の合計・コンボ・Back-to-Back を更新する。
    fn add_clear(score_board: Self::ScoreBoard) -> Self::ScoreBoard;
    /// ソフトドロップで1セル落ちたぶん、1点を加算する。
    fn add_soft_drop(score_board: Self::ScoreBoard) -> Self::ScoreBoard;
    /// ハードドロップで落ちたセル数を受け取り、1セルにつき2点を加算する。
    fn add_hard_drop(score_board: Self::ScoreBoard, cells: u32) -> Self::ScoreBoard;
    /// 現在のレベルでの、1マス落ちるまでの間隔。
    fn fall_interval(score_board: &Self::ScoreBoard) -> Duration;
}
