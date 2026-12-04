use crate::game::core::models::mino::MinoKind;
use bevy::prelude::Component;
use std::time::Duration;
use tetris_core::models::score_board::ScoreBoardModel;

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
/// Back-to-Back 時の倍率(パーセント)。
const B2B_PERCENT: u64 = 150;
/// 1 セルあたりの、ソフトドロップ / ハードドロップの点。
const SOFT_DROP_POINTS: u64 = 1;
const HARD_DROP_POINTS: u64 = 2;
/// レベルが上がるまでに消すライン数。
const LINES_PER_LEVEL: u32 = 10;
/// 落下間隔の式で使う、レベルの上限。
const MAX_LEVEL: u32 = 20;

/// 得点板。フィールドは非公開。読み取りはアクセサ、変更は `ScoreBoardModel` か、`ScoreBoard::new` で新しい値を作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreBoard {
    /// 得点。加算は上限で止まる。
    score: u64,
    /// 消去ライン数の合計。
    lines: u32,
    /// 消去が続いた回数。消去のない固定で 0 に戻る。REN はこれから 1 を引いた数。
    combo: u32,
    /// 直前の消去までが Back-to-Back の対象で、途切れていないとき真。
    back_to_back: bool,
    /// 直前の固定で消したライン数。`add_clear` の前に記録する。
    last_lines: u32,
    /// 直前の固定がスピンだったときのミノの種類。`add_clear` の前に記録する。
    spin: Option<MinoKind>,
    /// 直前の固定がパーフェクトクリアだったとき真。`add_clear` の前に記録する。
    perfect_clear: bool,
    /// 点数表。戦闘の開始時に、プレイヤーのルール(`ScoreTable`)から作り直す。
    table: ScoreTable,
}

/// 点数表。基礎点・スピン点・パーフェクトクリア点・コンボ点・B2B 倍率。
/// プレイヤーのルールの値(Component)で、戦闘の開始時に、得点板(`ScoreBoard::with_table`)へ渡す。
/// フィールドは非公開。読み取りはアクセサ、変更は `ScoreTable::new` で新しい値を作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreTable {
    /// 通常の消去の点数。添字は消したライン数。
    line_points: [u64; 5],
    /// スピンの点数。添字は消したライン数。
    spin_points: [u64; 4],
    /// Perfect Clear の加点。添字は消したライン数 - 1。
    perfect_clear_points: [u64; 4],
    /// Back-to-Back の 4 ライン消去での Perfect Clear の加点。
    perfect_clear_b2b_quad_points: u64,
    /// コンボ(REN)1 あたりの加点。
    combo_points: u64,
    /// Back-to-Back 時の倍率(パーセント)。
    b2b_percent: u64,
}

impl Default for ScoreTable {
    fn default() -> Self {
        Self::new(
            LINE_POINTS,
            SPIN_POINTS,
            PERFECT_CLEAR_POINTS,
            PERFECT_CLEAR_B2B_QUAD_POINTS,
            COMBO_POINTS,
            B2B_PERCENT,
        )
    }
}

impl ScoreTable {
    /// 値を指定して点数表を作る。
    pub fn new(
        line_points: [u64; 5],
        spin_points: [u64; 4],
        perfect_clear_points: [u64; 4],
        perfect_clear_b2b_quad_points: u64,
        combo_points: u64,
        b2b_percent: u64,
    ) -> Self {
        Self {
            line_points,
            spin_points,
            perfect_clear_points,
            perfect_clear_b2b_quad_points,
            combo_points,
            b2b_percent,
        }
    }

    pub fn line_points(&self) -> [u64; 5] {
        self.line_points
    }

    pub fn spin_points(&self) -> [u64; 4] {
        self.spin_points
    }

    pub fn perfect_clear_points(&self) -> [u64; 4] {
        self.perfect_clear_points
    }

    pub fn perfect_clear_b2b_quad_points(&self) -> u64 {
        self.perfect_clear_b2b_quad_points
    }

    pub fn combo_points(&self) -> u64 {
        self.combo_points
    }

    pub fn b2b_percent(&self) -> u64 {
        self.b2b_percent
    }
}

impl Default for ScoreBoard {
    fn default() -> Self {
        Self::new(0, 0, 0, false, 0, None, false)
    }
}

impl ScoreBoard {
    /// 値を指定して得点板を作る(テストや、途中の得点板の復元に使う)。
    pub fn new(
        score: u64,
        lines: u32,
        combo: u32,
        back_to_back: bool,
        last_lines: u32,
        spin: Option<MinoKind>,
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
            table: ScoreTable::default(),
        }
    }

    /// 点数表を差し替えた得点板を返す。
    pub fn with_table(self, table: ScoreTable) -> Self {
        Self { table, ..self }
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

    pub fn spin(&self) -> Option<MinoKind> {
        self.spin
    }

    pub fn perfect_clear(&self) -> bool {
        self.perfect_clear
    }

    pub fn table(&self) -> ScoreTable {
        self.table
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
        let eligible = lines >= 4 || (board.spin.is_some() && cleared);
        let back_to_back = eligible && board.back_to_back;
        let combo = if cleared {
            board.combo.saturating_add(1)
        } else {
            0
        };
        // 表の `lines` 番目。表より大きければ最後の値。
        let base = if board.spin.is_some() {
            board.table.spin_points[(lines as usize).min(board.table.spin_points.len() - 1)]
        } else {
            board.table.line_points[(lines as usize).min(board.table.line_points.len() - 1)]
        };
        let line_points = if back_to_back {
            base.saturating_mul(board.table.b2b_percent) / 100
        } else {
            base
        };
        let combo_points = board
            .table
            .combo_points
            .saturating_mul(combo.saturating_sub(1).into());
        let perfect_clear_points = match (board.perfect_clear && cleared, lines) {
            (false, _) => 0,
            (true, 4..) if back_to_back => board.table.perfect_clear_b2b_quad_points,
            (true, lines) => {
                board.table.perfect_clear_points
                    [(lines as usize - 1).min(board.table.perfect_clear_points.len() - 1)]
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
