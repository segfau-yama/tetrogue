//! ミノの供給のルール。規則ごとに型を分ける。古典ルールは `random`(完全ランダム)、`seven_bag` は7種1巡。
pub mod random;
pub mod seven_bag;

/// 内部の待ち行列(next 状態のミノ)の長さ。この数以上に保つ。
/// 画面に出す Next の数(`NextVisible`)とは別のデータで、レリックやボスで変わる。
/// 表示数は `NEXT_LEN` 以下にする。古典ルールでは表示しないが、内部では補充する。
pub const NEXT_LEN: usize = 7;
