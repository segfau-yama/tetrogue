use crate::game::core::models::board::{Board, GARBAGE};
use crate::game::core::models::mino::{Index, MinoKind};
use bevy::prelude::*;
use num_complex::Complex;

/// プレイヤーの Entity の印。ランの間ずっと残り、戦闘をまたいで同じ Entity を使う。
/// 追加されたとき(`On<Add<Player>>`)、各関心事が、自分のルールの Component(`BoardSize`、`MinoColors`、`GravityInterval`、`LockDown`、`NextVisible`、`OffsetRate` など)の既定値を付ける。
/// 盤面(`Board`)、得点板(`ScoreBoard`)、キューなどの戦闘ごとの値は、戦闘の開始時に、この Entity へ入れ直す。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player;

/// 盤面の大きさ(ルールの値)。戦闘の開始時に、この値から `Board` を作る。カードやレリックで変える(次の戦闘から反映される)。
/// 初期値は `board.toml`。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardSize {
    width: usize,
    visible_rows: usize,
    hidden_rows: usize,
}

impl BoardSize {
    /// ミノが出現できない値(幅が `MIN_WIDTH` 未満、表示行か隠し行が 0)は `assert!` で拒否する。
    pub fn new(width: usize, visible_rows: usize, hidden_rows: usize) -> Self {
        Board::check_size(width, visible_rows, hidden_rows);
        Self {
            width,
            visible_rows,
            hidden_rows,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn visible_rows(&self) -> usize {
        self.visible_rows
    }

    pub fn hidden_rows(&self) -> usize {
        self.hidden_rows
    }
}

/// 敗北の原因。ラン終了画面に出す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefeatCause {
    /// 出たミノが盤面と重なった。
    BlockOut,
    /// ミノが、すべて隠し行に収まる位置で固定された。
    LockOut,
    /// せり上がりで、ブロックが盤面の上端に届いた。
    TopOut,
}

/// 敗北した(ブロックアウト、ロックアウト、トップアウト)プレイヤーに付ける。原因を持つ。
/// services の `GameOver`(判定の型)と区別するため、`Defeated` と名づける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defeated {
    cause: DefeatCause,
}

impl Defeated {
    pub fn new(cause: DefeatCause) -> Self {
        Self { cause }
    }

    pub fn cause(&self) -> DefeatCause {
        self.cause
    }
}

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

/// 敗北の覆い(UI)。`Defeated` があるときだけ表示する。
#[derive(Component)]
pub struct DefeatedCover;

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

/// ミノを種類ごとの色で描くか(ルールの値)。ランの間ずっと残り、既定は描かない(すべてのミノが同じ灰色)。
/// 盤面の固定済みのブロック、操作中のミノ、Next、Hold、ゴーストのすべてが読む。戦闘の開始時に決まる値で、戦闘中は変えない。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MinoColors(bool);

impl MinoColors {
    pub fn new(colored: bool) -> Self {
        Self(colored)
    }

    /// 種類ごとの色で描くか。
    pub fn colored(&self) -> bool {
        self.0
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

    /// ミノの種類の色。色の選び方はここだけ。`colors` が色なしなら、どの種類も同じ灰色。
    pub fn of(kind: MinoKind, colors: &MinoColors) -> Self {
        if !colors.colored() {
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
    pub fn of_cell(cell: Complex<i32>, colors: &MinoColors) -> Self {
        match cell.re {
            0 => Self(Color::NONE),
            GARBAGE => Self(GARBAGE_COLOR),
            id => MinoKind::ALL
                .into_iter()
                .find(|kind| kind.id() == id)
                .map_or(Self(GARBAGE_COLOR), |kind| Self::of(kind, colors)),
        }
    }
}
