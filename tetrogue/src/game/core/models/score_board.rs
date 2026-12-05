use crate::game::core::models::mino::MinoKind;
use bevy::prelude::Component;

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
/// レベルが上がるまでに消すライン数。
const LINES_PER_LEVEL: u32 = 10;

/// 得点板。フィールドは非公開。読み取りはアクセサ、変更は `ScoreBoardService` か、`ScoreBoard::new` で新しい値を作る。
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
    /// 点数表。戦闘の開始時に、プレイヤーのルール(`ScoreTable`)から作る。
    table: ScoreTable,
}

/// 点数表。基礎点・スピン点(と、ミノの種類ごとの倍率)・パーフェクトクリア点・コンボ点・B2B 倍率・消去スコア全体の倍率。
/// プレイヤーのルールの値(Component)で、戦闘の開始時に、得点板(`ScoreBoard::with_table`)へ渡す。
/// フィールドは非公開。読み取りはアクセサ、変更は `ScoreTable::new` か、項目ごとの `with_*` で新しい値を作る。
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
    /// ミノの種類ごとのスピンの点数の倍率(パーセント。既定は 100)。添字は `MinoKind::ALL` の中の位置(`id` ではない)。
    spin_percent: [u64; 7],
    /// 消去で入る点数全体(通常消去・スピン・REN・B2B・PC)の倍率(パーセント。既定は 100)。ソフト/ハードドロップ点には掛からない。
    clear_percent: u64,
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
    /// 値を指定して点数表を作る。ミノの種類ごとのスピンの倍率と消去スコア全体の倍率は、すべて 100%(`with_spin_percent`・`with_clear_percent` で差し替える)。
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
            spin_percent: [100; 7],
            clear_percent: 100,
        }
    }

    /// `kind` のスピンの点数の倍率(パーセント)だけを差し替えた点数表を返す。
    pub fn with_spin_percent(self, kind: MinoKind, percent: u64) -> Self {
        let mut spin_percent = self.spin_percent;
        spin_percent[Self::slot(kind)] = percent;
        Self {
            spin_percent,
            ..self
        }
    }

    /// `spin_percent` の中の、`kind` の位置(`MinoKind::ALL` の並び)。
    fn slot(kind: MinoKind) -> usize {
        MinoKind::ALL
            .iter()
            .position(|&other| other == kind)
            .expect("ALL にはすべての種類がある")
    }

    /// コンボ(REN)1 あたりの加点だけを差し替えた点数表を返す。
    pub fn with_combo_points(self, combo_points: u64) -> Self {
        Self {
            combo_points,
            ..self
        }
    }

    /// Back-to-Back 時の倍率(パーセント)だけを差し替えた点数表を返す。
    pub fn with_b2b_percent(self, b2b_percent: u64) -> Self {
        Self {
            b2b_percent,
            ..self
        }
    }

    /// Perfect Clear の加点(通常と、Back-to-Back の 4 ライン消去)だけを差し替えた点数表を返す。
    pub fn with_perfect_clear_points(
        self,
        perfect_clear_points: [u64; 4],
        perfect_clear_b2b_quad_points: u64,
    ) -> Self {
        Self {
            perfect_clear_points,
            perfect_clear_b2b_quad_points,
            ..self
        }
    }

    /// 消去で入る点数全体の倍率(パーセント)だけを差し替えた点数表を返す。
    pub fn with_clear_percent(self, clear_percent: u64) -> Self {
        Self {
            clear_percent,
            ..self
        }
    }

    pub fn line_points(&self) -> [u64; 5] {
        self.line_points
    }

    pub fn spin_points(&self) -> [u64; 4] {
        self.spin_points
    }

    /// `kind` のスピンの点数の倍率(パーセント)。
    pub fn spin_percent(&self, kind: MinoKind) -> u64 {
        self.spin_percent[Self::slot(kind)]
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

    /// 消去で入る点数全体の倍率(パーセント)。
    pub fn clear_percent(&self) -> u64 {
        self.clear_percent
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

    /// 得点だけを差し替えた得点板を返す。
    pub fn with_score(self, score: u64) -> Self {
        Self { score, ..self }
    }

    /// 得点・消去ライン数の合計・コンボ・Back-to-Back を差し替えた得点板を返す(記録した直前の消去は保つ)。
    pub fn with_progress(self, score: u64, lines: u32, combo: u32, back_to_back: bool) -> Self {
        Self {
            score,
            lines,
            combo,
            back_to_back,
            ..self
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
