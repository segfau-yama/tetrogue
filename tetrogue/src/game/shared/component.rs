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

/// レリックの印。レリックの定義(アプリの間ずっと残る)と、持っている1つ(`Player` の子。ラン中だけ残る)のどちらにも付く。
/// 定義は、`Limit`・`Price`・`Caption` を持つ(`(With<Relic>, With<Limit>)` で選ぶ)。持っている1つは、定義の複製から、定義だけの部品を除いたもの。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relic;

/// カードの印。`Relic` と同じ作りで、定義(アプリの間ずっと残る)と、持っている1つ(`Player` の子。ラン中だけ残る。ラン中のみで、保存しない)のどちらにも付く。
/// 定義は、`Limit` と `Caption` を持つ(`(With<Card>, With<Limit>)` で選ぶ)。持っている数がカードのレベル。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Card;

/// デバフの印。ボスのデバフの定義(`Startup` で作り、アプリの間ずっと残る)と、戦闘中に発動している1つ(`ActiveDebuff` を持ち、`DespawnOnExit(AppState::Battle)` で消える)のどちらにも付く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debuff;

/// 戦闘中に発動しているデバフの印。発動している1つにだけ付く(定義には付かない)。
/// 効果を読む system は、定義を誤読しないように必ず `With<ActiveDebuff>`(カードとも共有する効果は `ActiveEffect`)で絞る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveDebuff;

/// 戦闘中に有効な効果の絞り込み(発動中のデバフ `ActiveDebuff`、またはカード等から `Player` に付いた効果)。
/// 定義(どちらの印も持たない)を誤読しないために使う。
pub type ActiveEffect = Or<(With<ActiveDebuff>, With<Player>)>;

/// 定義(レリックかカード)を持てる数の上限(定義の部品)。レリックは、永続のものと、ラン中に取ったものの合計にかかる。カードは、持っている数がレベルで、上限が最大レベル。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit(u32);

impl Limit {
    pub fn new(limit: u32) -> Self {
        Self(limit)
    }

    pub fn get(&self) -> u32 {
        self.0
    }
}

/// レリックの定義の値段の基準(定義の部品。ゴールド)。n 個目を買う値段は、基準 × n(`for_next`)。持っているものには付かない。カードは売らないので付けない。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price(u64);

impl Price {
    pub fn new(base: u64) -> Self {
        Self(base)
    }

    /// すでに `owned` 個持っているとき、次の1つの値段(基準 × (`owned` + 1)。あふれたら最大で止める)。
    pub fn for_next(&self, owned: u32) -> u64 {
        self.0.saturating_mul(u64::from(owned) + 1)
    }
}

/// 定義(レリック・カード・デバフ)の表示用の文字(定義の部品)。名前、帯に出す略号、説明。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caption {
    name: &'static str,
    short: &'static str,
    text: &'static str,
}

impl Caption {
    pub fn new(name: &'static str, short: &'static str, text: &'static str) -> Self {
        Self { name, short, text }
    }

    /// 獲得画面や戦闘画面に出す名前。
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// 上端の帯の下に出す略号。
    pub fn short(&self) -> &'static str {
        self.short
    }

    /// 獲得画面や戦闘画面に出す説明。
    pub fn text(&self) -> &'static str {
        self.text
    }
}

/// 定義(レリックかカード)の組(定義の部品)。1回の提示には、同じ組から1枚まで。組のない定義は、制限なし。
/// 組の名前だけを持つので、提示する側は、効果の型を知らずに制限できる。持っている1つには付けない(`Grant` が複製しない)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group(&'static str);

impl Group {
    pub fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub fn name(&self) -> &'static str {
        self.0
    }
}

/// 持っている1つ(レリックかカード)や戦闘中に発動しているデバフが、どの定義の複製かを表す(Bevy の関係)。定義の側には、`Instances` が自動で付く。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship(relationship_target = Instances)]
pub struct InstanceOf(Entity);

impl InstanceOf {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}

/// 定義から複製した、持っているもの(レリックかカード)や戦闘中に発動しているデバフの一覧(定義の側。Bevy が `InstanceOf` から保つ)。数は `len`。空になると Bevy が外すので、`Option` で読む(ないなら 0 個)。
#[derive(Component, Debug, PartialEq, Eq)]
#[relationship_target(relationship = InstanceOf)]
pub struct Instances(Vec<Entity>);
