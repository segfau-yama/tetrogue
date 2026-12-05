use bevy::prelude::{Component, Timer, TimerMode};
use std::time::Duration;

/// 敵を倒したあとの余韻の時間。このあと自動で獲得画面(`Reward`)へ進む(決定キーでスキップできる)。
pub const VICTORY_PAUSE: Duration = Duration::from_millis(1000);

/// 相殺の基準(ルールの値)。スコア何点で、1ラインのせり上がりを打ち消すか(「1 ライン = X 点」の X)。
/// 初期値は `battle.toml`(1 ラインの消去 100 点の2回ぶん)。プレイヤーの Entity に付け、カードやレリックで変える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffsetRate(u64);

impl OffsetRate {
    /// `points` が 0 だと、点数が足りることがなくなるので、パニックする。
    pub fn new(points: u64) -> Self {
        assert!(points > 0, "1ラインの点数は 0 より大きくする");
        Self(points)
    }

    /// 1ラインを打ち消す点数。
    pub fn points(&self) -> u64 {
        self.0
    }
}

/// 戦闘の進行の Entity。戦闘ごとに作り(`DespawnOnExit(Battle)`)、その戦闘の記録(経過時間、最大の REN)と、被弾予定のキュー(`AttackQueue`)、ダメージにしたスコア(`CountedScore`)、
/// 判定後の `BattleJudged`・`VictoryPause`、被弾予定のゲージ(見た目)を持つ。
/// 経過時間は、盤面が止まっていない間(`Defeated` が付いていない間)だけ進む。勝敗が決まったとき、`judge_system` が `Run` に写す。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bout {
    elapsed: Duration,
    max_ren: u32,
}

impl Bout {
    /// 戦闘の経過時間。
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// この戦闘での最大の REN。
    pub fn max_ren(&self) -> u32 {
        self.max_ren
    }

    /// 経過時間を `delta` 進めた記録。
    pub fn ticked(self, delta: Duration) -> Self {
        Self {
            elapsed: self.elapsed.saturating_add(delta),
            ..self
        }
    }

    /// REN が `ren` の固定があったときの記録。最大を更新する。
    pub fn with_ren(self, ren: u32) -> Self {
        Self {
            max_ren: self.max_ren.max(ren),
            ..self
        }
    }
}

/// 積まれた攻撃1つぶん。送り込むラインの数と、盤面へせり上がるまでの残り時間。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incoming {
    lines: u32,
    remaining: Duration,
}

impl Incoming {
    pub fn new(lines: u32, remaining: Duration) -> Self {
        Self { lines, remaining }
    }

    pub fn lines(&self) -> u32 {
        self.lines
    }

    pub fn remaining(&self) -> Duration {
        self.remaining
    }

    /// 時間が来ている(残り時間が 0)なら真。
    pub fn is_due(&self) -> bool {
        self.remaining.is_zero()
    }
}

/// 被弾予定の攻撃のキュー(`attack_queue`)。`Bout` に付ける。先頭が最も古い攻撃。
/// 打ち消しで割り切れなかった点数(端数)は、次の打ち消しに持ち越す。キューが空になったときの端数は、敵へのダメージにする。
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct AttackQueue {
    entries: Vec<Incoming>,
    /// 持ち越した端数の点数。キューが空でなければ `OffsetRate` 未満。
    carry: u64,
}

impl AttackQueue {
    /// 積まれた攻撃。先頭が最も古い。
    pub fn entries(&self) -> &[Incoming] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 積まれたライン数の合計。
    pub fn total_lines(&self) -> u32 {
        self.entries.iter().map(Incoming::lines).sum()
    }

    /// 時間が来ているライン数の合計。
    pub fn due_lines(&self) -> u32 {
        self.entries
            .iter()
            .filter(|incoming| incoming.is_due())
            .map(Incoming::lines)
            .sum()
    }

    /// 攻撃を末尾に積む。0 ラインは積まない。
    pub fn push(self, lines: u32, delay: Duration) -> Self {
        if lines == 0 {
            return self;
        }
        let entries = self
            .entries
            .into_iter()
            .chain([Incoming::new(lines, delay)])
            .collect();
        Self { entries, ..self }
    }

    /// 時間を `delta` 進める。残り時間は 0 で止まる。
    pub fn tick(self, delta: Duration) -> Self {
        let entries = self
            .entries
            .into_iter()
            .map(|incoming| Incoming::new(incoming.lines, incoming.remaining.saturating_sub(delta)))
            .collect();
        Self { entries, ..self }
    }

    /// スコアの増分 `points` で、先頭から打ち消す。戻り値は (新しいキュー, 敵へのダメージ)。
    /// 持ち越した端数と `points` を足した点数で、`rate` の点数につき1ライン打ち消す。端数は持ち越す。
    /// キューが空になったら(はじめから空の場合を含む)、残りの点数をすべてダメージにする。
    pub fn offset(self, points: u64, rate: OffsetRate) -> (Self, u64) {
        let budget = self.carry.saturating_add(points);
        let cancel = (budget / rate.points()).min(u64::from(self.total_lines())) as u32;
        let left = budget - u64::from(cancel) * rate.points();
        let entries: Vec<Incoming> = self
            .entries
            .into_iter()
            .scan(cancel, |rest, incoming| {
                let cut = (*rest).min(incoming.lines);
                *rest -= cut;
                Some(Incoming::new(incoming.lines - cut, incoming.remaining))
            })
            .filter(|incoming| incoming.lines > 0)
            .collect();
        if entries.is_empty() {
            (Self::default(), left)
        } else {
            (
                Self {
                    entries,
                    carry: left,
                },
                0,
            )
        }
    }

    /// 時間が来た攻撃を取り出す。戻り値は (残りのキュー, 取り出したライン数)。
    pub fn take_due(self) -> (Self, u32) {
        let due = self.due_lines();
        let entries = self
            .entries
            .into_iter()
            .filter(|incoming| !incoming.is_due())
            .collect();
        (Self { entries, ..self }, due)
    }
}

/// ダメージにした(`attack_queue` の打ち消しに回した)ところまでのスコア。`ScoreBoard::score()` との差が、今回の増分。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountedScore(u64);

impl CountedScore {
    pub fn new(score: u64) -> Self {
        Self(score)
    }

    pub fn score(&self) -> u64 {
        self.0
    }
}

/// 被弾予定のゲージのうち、時間が来たライン(赤)。
#[derive(Component)]
pub struct IncomingDue;

/// 被弾予定のゲージのうち、まだ時間が来ていないライン(橙)。
#[derive(Component)]
pub struct IncomingPending;

/// その戦闘の勝敗を判定済みであることを示すマーカー(`Bout` に付く)。
/// 同じ戦闘で `judge_system` が二重に発火するのを防ぎ、付いた次の更新からは戦闘の進行(`SpawnCheck`〜`FallCheck`)を一括で止める。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleJudged;

/// 敵を倒したあとの余韻のタイマー(`Bout` に付く)。時間が来るか決定キーが押されたら獲得画面(`Reward`)へ進む。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct VictoryPause {
    pause: Timer,
}

impl Default for VictoryPause {
    fn default() -> Self {
        Self::new()
    }
}

impl VictoryPause {
    /// 余韻(`VICTORY_PAUSE`)のタイマーを始めて作る。
    pub fn new() -> Self {
        Self {
            pause: Timer::new(VICTORY_PAUSE, TimerMode::Once),
        }
    }

    /// 余韻の時間を `delta` だけ進める。
    pub fn tick(&mut self, delta: Duration) {
        self.pause.tick(delta);
    }

    /// 余韻が終わったか。
    pub fn finished(&self) -> bool {
        self.pause.is_finished()
    }
}
