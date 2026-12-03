use crate::tetris_core::models::score_board::ScoreBoardModel;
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

/// 表の `lines` 番目。表より大きければ最後の値。
fn table(points: &[u64], lines: u32) -> u64 {
    points[(lines as usize).min(points.len() - 1)]
}

/// 得点板。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScoreBoard {
    /// 得点。加算は上限で止まる。
    pub score: u64,
    /// 消去ライン数の合計。
    pub lines: u32,
    /// 消去が続いた回数。消去のない固定で 0 に戻る。REN はこれから 1 を引いた数。
    pub combo: u32,
    /// 直前の消去までが Back-to-Back の対象で、途切れていないとき真。
    pub back_to_back: bool,
    /// 直前の固定で消したライン数。`add_clear` の前に記録する。
    pub last_lines: u32,
    /// 直前の固定がスピンだったとき真。`add_clear` の前に記録する。
    pub spin: bool,
    /// 直前の固定がパーフェクトクリアだったとき真。`add_clear` の前に記録する。
    pub perfect_clear: bool,
}

impl ScoreBoard {
    /// レベル。消去ライン数の合計から求める(1 から始まる)。
    pub fn level(&self) -> u32 {
        self.lines / LINES_PER_LEVEL + 1
    }

    fn added(self, points: u64) -> Self {
        Self {
            score: self.score.saturating_add(points),
            ..self
        }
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
        let base = if board.spin {
            table(&SPIN_POINTS, lines)
        } else {
            table(&LINE_POINTS, lines)
        };
        let line_points = if back_to_back { base + base / 2 } else { base };
        let combo_points = COMBO_POINTS.saturating_mul(combo.saturating_sub(1).into());
        let perfect_clear_points = match (board.perfect_clear && cleared, lines) {
            (false, _) => 0,
            (true, 4..) if back_to_back => PERFECT_CLEAR_B2B_QUAD_POINTS,
            (true, lines) => table(&PERFECT_CLEAR_POINTS, lines - 1),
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
            ..board.added(points)
        }
    }

    fn add_soft_drop(board: ScoreBoard) -> ScoreBoard {
        board.added(SOFT_DROP_POINTS)
    }

    fn add_hard_drop(board: ScoreBoard, cells: u32) -> ScoreBoard {
        board.added(HARD_DROP_POINTS.saturating_mul(cells.into()))
    }

    /// ガイドラインの式 `(0.8 - (level - 1) * 0.007) ^ (level - 1)` 秒。
    fn fall_interval(board: &ScoreBoard) -> Duration {
        let steps = f64::from(board.level().min(MAX_LEVEL) - 1);
        Duration::from_secs_f64((0.8 - steps * 0.007).powf(steps))
    }
}
