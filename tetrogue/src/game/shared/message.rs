//! 通知の型。毎フレーム読む `Message`(`Locked`、`Attacked`、`HardDropped`、`Damaged`、`LinesRisen`、`MenuChosen`)と、observer が受ける `Event`(`BattleWon`、`RunEnded`)を置く。
use crate::game::core::models::mino::{Index, Mino};
use crate::game::core::models::score_board::ScoreBoard;
use bevy::prelude::{Entity, Event, Message};
use std::time::Duration;

/// ミノが固定された1回につき1度だけ出る通知。ハードドロップと、接地後の固定のどちらでも、`lock_system` が出す。
/// せり上がりの判定(ライン消去がなかったか)や、表示が読む。
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    /// 固定したミノ。
    pub mino: Mino,
    /// 固定したマス(隠し行も含む)。
    pub cells: Vec<Index>,
    /// 消えた行の、消去前の盤面での番号(隠し行も数える)。上から順。
    pub rows: Vec<usize>,
    /// 判定と加点の結果。表示や戦闘は、これを使い、同じ計算をしない。
    pub result: LockResult,
}

/// ミノを1つ固定したときの結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockResult {
    /// スピンで固定したとき真。
    pub spin: bool,
    /// 消えたライン数。
    pub lines: usize,
    /// 点数に 1.5 倍を掛けたとき真。
    pub back_to_back: bool,
    /// REN。消去が続いた回数から 1 を引いた数。消去がなければ 0。
    pub ren: u32,
    pub perfect_clear: bool,
    /// この固定で加えた点数。ドロップの点を含まない、固定1回の得点。レベルの倍率を含む。
    pub points: u64,
}

impl LockResult {
    /// `Placement::clear` の前後の得点板から、結果を求める。
    /// `before` はライン消去の前(ドロップの点を加えたあと)、`after` は消去を記録して加点したあと。
    pub fn new(before: &ScoreBoard, after: &ScoreBoard) -> Self {
        let lines = after.last_lines() as usize;
        let cleared = lines > 0;
        // Back-to-Back の対象は、4 ライン消去と、1 ライン以上を消したスピン。
        let eligible = lines >= 4 || (after.spin().is_some() && cleared);
        Self {
            spin: after.spin().is_some(),
            lines,
            back_to_back: eligible && before.back_to_back(),
            ren: if cleared {
                after.combo().saturating_sub(1)
            } else {
                0
            },
            perfect_clear: cleared && after.perfect_clear(),
            points: after.score().saturating_sub(before.score()),
        }
    }
}

/// 敵の攻撃バーが満ちるたびに1つ出る通知。戦闘が `attack_queue` に積む。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attacked {
    /// 送り込むライン数。
    pub lines: u32,
    /// 盤面へせり上がるまでの時間。
    pub delay: Duration,
}

/// ハードドロップでミノを落としたときの通知。`hard_drop_system` が出し、演出が縦トレイルと着地バウンスに使う。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HardDropped {
    /// 落とす前のミノ。
    pub before: Mino,
    /// 着地位置へ落としたあとのミノ。
    pub after: Mino,
}

/// スコアの増分で相殺または敵へのダメージが起きたときの通知。`damage_system` が `damage > 0 || offset_lines > 0` のときだけ出す。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damaged {
    /// 敵の HP へ入ったダメージ。
    pub damage: u64,
    /// 相殺で打ち消したライン数。
    pub offset_lines: u32,
}

/// おじゃま行が盤面へせり上がったときの通知。`rise_system` が `lines > 0` のときだけ出す。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinesRisen {
    /// せり上がったライン数。
    pub lines: u32,
}

/// メニューで決定キーが押されたとき、選んでいる項目の Entity を知らせる。`menu_input_system` が出す。項目の印(`Start`・`Take` など)を見て動くのは、各画面。
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuChosen(pub Entity);

/// 戦闘に勝ったときに、`judge_system` が `commands.trigger` で出す通知(observer 用の Event)。保存(`save/`)が受ける。
/// `Message` にしないのは、戦闘の開始時にメッセージを空にするので、読まれる前に消えうるため。observer は、出した時点で動く。
#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleWon {
    /// この戦闘で得たゴールド。
    pub gold: u64,
    /// 勝って到達した階(倒した階の次)。
    pub reached_floor: u32,
}

/// ランが終わったときに、`judge_system` が `commands.trigger` で出す通知(observer 用の Event)。
#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunEnded {
    /// 負けた階。
    pub floor: u32,
}
