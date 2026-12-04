use crate::game::core::models::board::Board;
use bevy::prelude::*;

/// プレイヤーの Entity の印。ランの間ずっと残り(`DespawnOnExit(InRun)`)、戦闘をまたいで同じ Entity を使う。`run` が、ランの最初の戦闘で作る。
/// 追加されたとき(`On<Add<Player>>`)、各関心事が、自分のルールの Component の既定値を付ける。
/// 戦闘ごとの値は、この Entity には置かず、戦闘の開始時に各関心事が自分の Entity に作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player;

/// 盤面の大きさ(ルールの値)。`Player` に付き、戦闘の開始時に、この値から `Board` を作る。画面の配置(`layout`)も、この値から決める。
/// カードやレリックで変える(次の戦闘から反映される)。初期値は `board.toml`。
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
