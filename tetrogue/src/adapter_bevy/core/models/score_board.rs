use crate::tetris_core::models::score_board::ScoreBoardModel;
use bevy::prelude::Component;
use std::time::Duration;

/// 通常の消去の点数。添字は消したライン数(レベル 1)。
const LINE_POINTS: [u64; 5] = [0, 100, 300, 500, 800];
/// スピンの点数。添字は消したライン数(レベル 1)。4 ライン以上は起こらないので、最後の値に揃える。
const SPIN_POINTS: [u64; 4] = [400, 800, 1200, 1600];
/// Perfect Clear の加点。添字は消したライン数 - 1。
const PERFECT_CLEAR_POINTS: [u64; 4] = [800, 1200, 1800, 2000];
/// Back-to-Back の 4 ライン消去での Perfect Clear の加点。
const PERFECT_CLEAR_B2B_QUAD_POINTS: u64 = 3200;
/// コンボ(REN)1 あたりの加点。
const COMBO_POINTS: u64 = 50;
/// 1 セルあたりの、ソフトドロップ / ハードドロップの点。
const SOFT_DROP_POINTS: u64 = 1;
const HARD_DROP_POINTS: u64 = 2;
/// レベルが上がるまでに消すライン数。
const LINES_PER_LEVEL: u32 = 10;
/// 落下間隔の式で使う、レベルの上限。
const MAX_LEVEL: u32 = 20;

/// 得点板。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScoreBoard {
    /// 得点。加算は上限で止まる。
    pub(in crate::adapter_bevy::core) score: u64,
    /// 消去ライン数の合計。
    pub(in crate::adapter_bevy::core) lines: u32,
    /// 消去が続いた回数。消去のない固定で 0 に戻る。REN はこれから 1 を引いた数。
    pub(in crate::adapter_bevy::core) combo: u32,
    /// 直前の消去までが Back-to-Back の対象で、途切れていないとき真。
    pub(in crate::adapter_bevy::core) back_to_back: bool,
    /// 直前の固定で消したライン数。`add_clear` の前に記録する。
    pub(in crate::adapter_bevy::core) last_lines: u32,
    /// 直前の固定がスピンだったとき真。`add_clear` の前に記録する。
    pub(in crate::adapter_bevy::core) spin: bool,
    /// 直前の固定がパーフェクトクリアだったとき真。`add_clear` の前に記録する。
    pub(in crate::adapter_bevy::core) perfect_clear: bool,
}

impl ScoreBoard {
    /// 値を指定して得点板を作る(テストや、途中の得点板の復元に使う)。
    pub fn new(
        score: u64,
        lines: u32,
        combo: u32,
        back_to_back: bool,
        last_lines: u32,
        spin: bool,
        perfect_clear: bool,
    ) -> Self {
        Self {
            score,
            lines,
            combo,
            back_to_back,
            last_lines,
            spin,
            perfect_clear,
        }
    }

    pub fn score(&self) -> u64 {
        self.score
    }

    pub fn lines(&self) -> u32 {
        self.lines
    }

    pub fn combo(&self) -> u32 {
        self.combo
    }

    pub fn back_to_back(&self) -> bool {
        self.back_to_back
    }

    pub fn last_lines(&self) -> u32 {
        self.last_lines
    }

    pub fn spin(&self) -> bool {
        self.spin
    }

    pub fn perfect_clear(&self) -> bool {
        self.perfect_clear
    }

    /// レベル。消去ライン数の合計から求める(1 から始まる)。
    pub fn level(&self) -> u32 {
        self.lines / LINES_PER_LEVEL + 1
    }
}

impl ScoreBoardModel for ScoreBoard {
    type ScoreBoard = ScoreBoard;

    fn add_clear(board: ScoreBoard) -> ScoreBoard {
        let lines = board.last_lines;
        let cleared = lines > 0;
        let level = u64::from(board.level());
        // Back-to-Back の対象は、4 ライン消去と、1 ライン以上を消したスピン。
        let eligible = lines >= 4 || (board.spin && cleared);
        let back_to_back = eligible && board.back_to_back;
        let combo = if cleared {
            board.combo.saturating_add(1)
        } else {
            0
        };
        // 表の `lines` 番目。表より大きければ最後の値。
        let base = if board.spin {
            SPIN_POINTS[(lines as usize).min(SPIN_POINTS.len() - 1)]
        } else {
            LINE_POINTS[(lines as usize).min(LINE_POINTS.len() - 1)]
        };
        let line_points = if back_to_back { base + base / 2 } else { base };
        let combo_points = COMBO_POINTS.saturating_mul(combo.saturating_sub(1).into());
        let perfect_clear_points = match (board.perfect_clear && cleared, lines) {
            (false, _) => 0,
            (true, 4..) if back_to_back => PERFECT_CLEAR_B2B_QUAD_POINTS,
            (true, lines) => {
                PERFECT_CLEAR_POINTS[(lines as usize - 1).min(PERFECT_CLEAR_POINTS.len() - 1)]
            }
        };
        let points = line_points
            .saturating_add(combo_points)
            .saturating_add(perfect_clear_points)
            .saturating_mul(level);
        ScoreBoard {
            lines: board.lines.saturating_add(lines),
            combo,
            // 消去のない固定では、続いたままにする。
            back_to_back: if eligible {
                true
            } else if cleared {
                false
            } else {
                board.back_to_back
            },
            score: board.score.saturating_add(points),
            ..board
        }
    }

    fn add_soft_drop(board: ScoreBoard) -> ScoreBoard {
        ScoreBoard {
            score: board.score.saturating_add(SOFT_DROP_POINTS),
            ..board
        }
    }

    fn add_hard_drop(board: ScoreBoard, cells: u32) -> ScoreBoard {
        ScoreBoard {
            score: board
                .score
                .saturating_add(HARD_DROP_POINTS.saturating_mul(cells.into())),
            ..board
        }
    }

    /// ガイドラインの式 `(0.8 - (level - 1) * 0.007) ^ (level - 1)` 秒。
    fn fall_interval(board: &ScoreBoard) -> Duration {
        let steps = f64::from(board.level().min(MAX_LEVEL) - 1);
        Duration::from_secs_f64((0.8 - steps * 0.007).powf(steps))
    }
}
