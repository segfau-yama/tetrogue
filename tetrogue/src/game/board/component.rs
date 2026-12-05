use crate::game::core::models::board::GARBAGE;
use crate::game::core::models::mino::{Index, MinoKind};
use bevy::prelude::*;
use num_complex::Complex;
use std::time::Duration;

/// 盤面の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、`Board`、敗北したときの `Defeated`、最後のミスの `FinalDefeat`、盤面の見た目(地、マス目、外枠、セル、敗北の覆い)を持つ。
/// 敗北したら(ライフが残っていれば一時的に)止まる system は、この Entity を `Without<Defeated>` で受け取る(`Defeated` は、この Entity にだけ付く)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field;

/// 敗北の原因。盤面の覆いとラン終了画面に出す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefeatCause {
    /// 出たミノが盤面と重なった。
    BlockOut,
    /// ミノが、すべて隠し行に収まる位置で固定された。
    LockOut,
    /// せり上がりで、ブロックが盤面の上端に届いた。
    TopOut,
}

impl DefeatCause {
    /// 敗因の表示名。
    pub fn label(self) -> &'static str {
        match self {
            Self::BlockOut => "ブロックアウト",
            Self::LockOut => "ロックアウト",
            Self::TopOut => "トップアウト",
        }
    }
}

/// ミス(敗北)で止まる時間。この間、盤面を見せる。
pub const MISS_PAUSE: Duration = Duration::from_millis(1500);

/// ミス(ブロックアウト、ロックアウト、トップアウト)をした盤面(`Field`)に付ける。原因と、止まる時間のタイマーを持つ。
/// 付いている間は、ミノ・攻撃・せり上がりが止まる。残りのライフがあれば、止まる時間が終わったあと、`battle/` が盤面を作り直して外す。
/// services の `GameOver`(判定の型)と区別するため、`Defeated` と名づける。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Defeated {
    cause: DefeatCause,
    pause: Timer,
}

impl Defeated {
    /// 止まる時間(`MISS_PAUSE`)のタイマーを始めて作る。
    pub fn new(cause: DefeatCause) -> Self {
        Self {
            cause,
            pause: Timer::new(MISS_PAUSE, TimerMode::Once),
        }
    }

    pub fn cause(&self) -> DefeatCause {
        self.cause
    }

    /// 止まる時間を `delta` だけ進める。
    pub fn tick(&mut self, delta: Duration) {
        self.pause.tick(delta);
    }

    /// 止まる時間が終わったか。
    pub fn finished(&self) -> bool {
        self.pause.is_finished()
    }
}

/// 最後のミス(ライフ 0)でラン終了の確認待ちに入った盤面(`Field`)に付ける印。
/// `battle/` の `judge_system` が付け、`board/` は覆いの表示を「ゲームオーバー」に切り替え、`battle/` は決定キーでラン終了へ進める。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FinalDefeat;

/// 盤面の1マス。起動時に、見える行ぶんを作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    index: Index,
}

impl Cell {
    pub fn new(index: Index) -> Self {
        Self { index }
    }

    /// 盤面上の座標(隠し行を含む行番号)。
    pub fn index(&self) -> Index {
        self.index
    }
}

/// ミスの覆い(`Field` の子)。`Defeated` があるときだけ表示する。
#[derive(Component)]
pub struct DefeatedCover;

/// 覆いの見出しの文字(`DefeatedCover` の子)。通常ミスは「ミス」、最後のミスは「ゲームオーバー」。
#[derive(Component)]
pub struct DefeatedTitle;

/// 覆いの敗因の文字(`DefeatedCover` の子)。
#[derive(Component)]
pub struct DefeatedCauseText;

/// 覆いの操作案内の文字(`DefeatedCover` の子)。最後のミスのときだけ「Enter で結果へ」を出す。
#[derive(Component)]
pub struct DefeatedHintText;

/// 画像のハンドル。`init_resource` で、build のときに `AssetServer` から読み込む。盤面、ミノ、Next の描画が使う。
#[derive(Resource, Clone, Debug)]
pub struct Textures {
    block: Handle<Image>,
}

impl FromWorld for Textures {
    fn from_world(world: &mut World) -> Self {
        Self {
            block: world.resource::<AssetServer>().load("gui/block.png"),
        }
    }
}

impl Textures {
    /// ブロックの画像。色は `Sprite` の色の乗算で付ける。
    pub fn block(&self) -> &Handle<Image> {
        &self.block
    }
}

/// ミノを種類ごとの色で描く、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、ないときは、すべてのミノが同じ灰色。
/// 盤面の固定済みのブロック、操作中のミノ、Next、Hold、ゴーストのすべてが読む。戦闘の開始時に決まる値で、戦闘中は変えない。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Colored;

/// 盤面の固定済みブロックを隠すデバフの効果(定義と発動中の1つに付く)。
/// 操作中のミノは見える。ミス(`Defeated`)の間は盤面を見せ、復活して `Defeated` が外れるとまた隠す。
/// 効果を読む system は、定義を誤読しないように `With<ActiveDebuff>` で絞る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlindBoard;

/// 戦闘の開始時に積むおじゃま行の段数(開始時ラインカードの効果と、`Player` の合計値)。
/// `Player` の子の分を `start_lines_system` が合算して `Player` に書き戻し、戦闘の開始時(`field_setup_system`)に下から積む。
/// ミスからの復活時は空の盤面から再開するので、ここからは読まない。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartLines {
    lines: usize,
}

impl StartLines {
    pub fn new(lines: usize) -> Self {
        Self { lines }
    }

    /// おじゃま行の段数。
    pub fn lines(&self) -> usize {
        self.lines
    }
}

/// 画面での見た目。ブロックの色を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Display(Color);

/// 色なしのときの、すべてのミノの色。
const PLAIN: Color = Color::srgb(0.75, 0.75, 0.75);
/// せり上がりのセルの色。
const GARBAGE_COLOR: Color = Color::srgb(0.5, 0.5, 0.5);

impl Display {
    /// ブロックの色。
    pub fn color(&self) -> Color {
        self.0
    }

    /// ミノの種類の色。色の選び方はここだけ。`colored` が偽なら、どの種類も同じ灰色。
    pub fn of(kind: MinoKind, colored: bool) -> Self {
        if !colored {
            return Self(PLAIN);
        }
        Self(match kind {
            MinoKind::I => Color::srgb_u8(0x42, 0xaf, 0xe1),
            MinoKind::O => Color::srgb_u8(0xf7, 0xd3, 0x08),
            MinoKind::T => Color::srgb_u8(0xb9, 0x4b, 0xc6),
            MinoKind::S => Color::srgb_u8(0x66, 0xc6, 0x5c),
            MinoKind::Z => Color::srgb_u8(0xef, 0x62, 0x4d),
            MinoKind::J => Color::srgb_u8(0x11, 0x65, 0xb5),
            MinoKind::L => Color::srgb_u8(0xef, 0x95, 0x35),
        })
    }

    /// 盤面のセル(実部が 0 なら空きで透明、`GARBAGE` ならせり上がりの灰色、それ以外は `MinoKind::id` の `of` の色)の色にする。
    /// 知らない値は、せり上がりと同じ灰色にする。
    pub fn of_cell(cell: Complex<i32>, colored: bool) -> Self {
        match cell.re {
            0 => Self(Color::NONE),
            GARBAGE => Self(GARBAGE_COLOR),
            id => MinoKind::ALL
                .into_iter()
                .find(|kind| kind.id() == id)
                .map_or(Self(GARBAGE_COLOR), |kind| Self::of(kind, colored)),
        }
    }
}
