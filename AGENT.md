# Bevy テトリス 概要設計書

## 1. 目的

Bevy で保守性の高いテトリスを実装する。

初期段階では **1人用テトリス** を完成させ、後から **対戦、アイテム、GUI、ネットワーク同期** を追加できる余地を残す。

ただし、初期実装では複雑な抽象化を避ける。参考実装 `segfau-yama/tetris_roguelike` のように、以下の流れを基本にする。

```text
Bag Mino
    ↓
Next Mino
    ↓
Active Mino
    ↓
Board Matrix に固定
    ↓
Mino Entity は despawn
```

固定済みミノは Entity として残さず、Board Entity の `Matrix` に虚数値として保存する。

---

## 2. 設計方針

### 2.1 ECS の基本方針

Component は分割できない最小単位で定義する。

状態名を大きな構造体に閉じ込めず、Component の組み合わせで意味を作る。

```text
Mino + Bag    = BagMino
Mino + Next   = NextMino
Mino + Active = ActiveMino
Mino + Hold   = HoldMino
```

この設計では、`HoldMino` や `NextMino` という専用 Component は作らない。

### 2.2 Entity

| Entity | 役割 |
| --- | --- |
| Board Entity | 盤面、固定済みブロック、重力、Hold 使用済み状態を持つ |
| Mino Entity | Bag / Next / Active / Hold のいずれかの状態を持つ |
| AttackQueue Entity | 対戦用。初期実装では不要 |
| Render Entity | GUI 描画用。CLI プロトタイプでは不要 |

### 2.3 Component

| 種別 | Component | 内容 |
| --- | --- | --- |
| 所属 | `Player` | プレイヤー ID |
| 種類 | `Mino`, `Kind` | ミノであること、ミノ種別 |
| 状態 | `Bag`, `Next`, `Active`, `Hold` | Mino Entity の状態 |
| 位置 | `Position` | Board 上のセル座標 |
| 回転 | `Rotation` | 回転方向 |
| 入力要求 | `Move`, `Rotate`, `HoldRequest`, `HardDrop` | 1フレーム内の操作要求 |
| 盤面 | `Board`, `Matrix`, `Gravity`, `HoldUsed`, `GameOver` | Board Entity の状態 |
| 固定 | `LockDown` | Active Mino の接地状態 |

`Kind` と `Matrix` を同じ Mino Entity に付与しない。ミノ形状は `Kind + Rotation` から一時的に生成する。

---

## 3. 参考実装から採用する方針

参考実装では、Bag / Next / Active / Hold / Board 固定が単純な流れで扱われている。

本設計では、それを Bevy ECS に合わせて以下のように置き換える。

| 参考実装の考え方 | Bevy での採用方針 |
| --- | --- |
| Bag に7種のミノを用意する | `Mino + Bag + Kind` を7個生成する |
| Next に並べる | `Bag` を外して `Next { order }` を付与する |
| Active を操作する | `Next` を外して `Active + Position + Rotation + Move + Rotate` を付与する |
| Hold は1ロック1回だけ | `Hold` は Mino の状態、使用済みは Board の `HoldUsed` で表す |
| 固定時に Board matrix へ書き込む | `Matrix { cells: Array2<Complex<i8>> }` を更新し、Active Mino Entity は `despawn` する |

---

## 4. Component 設計

### 4.1 共通 Component

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
struct Player {
    id: PlayerId,
}

#[derive(Component)]
struct Mino;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct Kind {
    mino: MinoKind,
}

enum MinoKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}
```

`Mino` はミノであることを示すマーカー。`Kind` はミノ種別だけを持つ。

### 4.2 Mino 状態 Component

```rust
#[derive(Component)]
struct Bag {
    order: u8,
}

#[derive(Component)]
struct Next {
    order: u32,
}

#[derive(Component)]
struct Active;

#[derive(Component)]
struct Hold;
```

`Bag`、`Next`、`Active`、`Hold` は同じ Mino Entity に同時付与しない。

状態遷移は Component の付け替えで表す。

```text
BagMino
  remove Bag
  insert Next { order }

NextMino
  remove Next
  insert Active, Position, Rotation, Move, Rotate

ActiveMino
  remove Active, Position, Rotation, Move, Rotate, LockDown
  insert Hold

ActiveMino 固定
  Board.Matrix に合成
  despawn
```

### 4.3 位置と回転

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct Rotation {
    direction: Direction,
}

enum Direction {
    North,
    East,
    South,
    West,
}
```

`Position` は Board 上のセル座標であり、描画座標ではない。

### 4.4 入力要求 Component

参考実装と同じく、移動量と回転量は Active Mino に付与された Component に書き込む。

```rust
#[derive(Component, Default)]
struct Move {
    dx: i32,
    dy: i32,
}

#[derive(Component, Default)]
struct Rotate {
    direction: RotateDirection,
}

enum RotateDirection {
    None,
    Cw,
    Ccw,
    Half,
}

#[derive(Component)]
struct HoldRequest;

#[derive(Component)]
struct HardDrop;
```

`Move` と `Rotate` は、処理後に必ず初期値へ戻す。

移動成功通知 Event や回転成功通知 Event は作らない。

### 4.5 Board Component

```rust
#[derive(Component)]
struct Board;

#[derive(Component)]
struct Matrix {
    cells: Array2<Complex<i8>>,
}

#[derive(Component)]
struct Gravity {
    timer: Timer,
    interval: f32,
}

#[derive(Component)]
struct HoldUsed;

#[derive(Component)]
struct GameOver;
```

Board Entity には `Matrix` を付与する。

`Matrix.cells` の値は以下の意味を持つ。

```text
0      = 空
1..7   = 操作中ミノ
i..7i  = 固定済みブロック
a + bi = 操作中ミノと固定済みブロックが重なった状態
```

衝突判定では、合成後のセルに実部と虚部が両方あれば衝突とみなす。

`HoldUsed` は、現在の Active Mino が固定されるまで Hold を再使用できないことを表すマーカー。

### 4.6 LockDown Component

```rust
#[derive(Component)]
struct LockDown {
    timer: Timer,
    reset_count: u8,
}
```

`LockDown` は接地中の Active Mino にだけ付与する。

接地が解消されたら削除する。

---

## 5. Resource / Local State 設計

### 5.1 GameRule

ゲームルールは Resource として持つ。

初期値は Rust コードへ直接書かず、`src/config/board.toml` から読み込んで `GameRule` を作る。

```rust
#[derive(Resource)]
struct GameRule {
    board_width: usize,
    board_visible_height: usize,
    board_hidden_height: usize,
    next_visible_count: usize,
    gravity_interval: f32,
    lock_down_duration: f32,
    lock_down_reset_count: u8,
}
```

### 5.2 ControlConfig

コントローラー設定は `src/config/control.toml` から読み込む。

CLI プロトタイプでは、入力文字列を `ControlConfig` で `PlayerCommand` に変換する。

```toml
active_profile = "cui"

[controls.cui]
move_left = ["a"]
move_right = ["d"]
soft_drop = ["s"]
hard_drop = ["w", " "]
rotate_ccw = ["j"]
rotate_cw = ["k"]
rotate_180 = ["l"]
hold = ["h"]
quit = ["Escape"]
```

未定義の入力は `PlayerCommand::None` として扱う。

### 5.3 BagState

Bag 生成用の乱数状態は Resource にしない。

`BagSystem` の `Local<BagState>` に閉じ込める。

```rust
struct BagState {
    next_order: u32,
    rng: StdRng,
}
```

`next_order` は単調増加にする。Next を1つ消費しても既存の `Next.order` は詰め直さない。

---

## 6. Shape 設計

Mino Entity に `Matrix` は持たせない。

形状は `Kind + Rotation` から `ndarray::Array2<Complex<i8>>` として一時的に生成する。

I ミノは4x4行列、それ以外は回転中心を行列中央に置く3x3行列として作る。

```rust
use ndarray::Array2;
use num_complex::Complex;

fn mino_matrix(kind: MinoKind, direction: Direction) -> Array2<Complex<i8>> {
    let base = base_mino_matrix(kind);
    rotate_matrix(base, direction)
}
```

ミノ生成時は実部にミノ種別を入れる。

```rust
// Tミノなら 3, 固定後のTなら 3i
let raw = arr2(&[
    [0, 3, 0],
    [3, 3, 3],
    [0, 0, 0],
]);

let active = raw.mapv(|value| Complex::new(value, 0));
```

固定時は実部を虚部へ移す。

---

## 7. System 設計

### 7.1 System 実行順序

```text
Startup:
  SpawnBoardSystem
  BagSystem
  NextSystem
  SpawnNextMinoSystem

Update:
  InputSystem
  HoldSystem
  GravitySystem
  MoveSystem
  RotateSystem
  LockDownSystem
  FixMinoSystem
  LineClearSystem
  BagSystem
  NextSystem
  SpawnNextMinoSystem
  RenderSyncSystem
```

`BagSystem` と `NextSystem` を分ける。参考実装の `BagSystem` / `NextSystem` と同じ考え方にする。

### 7.2 SpawnBoardSystem

Board Entity を1つ生成する。

```text
spawn Board Entity
  insert Player
  insert Board
  insert Matrix { cells: Array2<Complex<i8>> }
  insert Gravity
```

Matrix は `board_width * (visible_height + hidden_height)` で作る。

### 7.3 BagSystem

BagMino が不足していて、NextMino も表示数以下になった場合、7種1巡分の BagMino を生成する。

```text
Player ごとに NextMino 数を数える
Player ごとに BagMino 数を数える
NextMino 数 <= next_visible_count かつ BagMino 数 == 0
    ↓
I/O/T/S/Z/J/L をシャッフル
    ↓
7個の Mino Entity を spawn
    ↓
Mino + Player + Kind + Bag { order } を付与
```

Bag の中に Vec を持たせない。

`Mino + Bag` の組み合わせが Bag 内のミノを表す。

`Bag.order` は1巡内の順序だけを表す。参考実装の `Bag(id)` と同じ位置づけで、Bag 全体を保持する Resource ではない。

### 7.4 NextSystem

BagMino を NextMino に変換する。

```text
NextMino 数 <= next_visible_count
    ↓
同じ Player の BagMino を取得
    ↓
Bag.order 順に並べる
    ↓
Bag を削除
    ↓
Next { order } を付与
```

`order` は `BagState.next_order` から採番する。

既存の NextMino の `order` は更新しない。

### 7.5 SpawnNextMinoSystem

ActiveMino が存在しない場合、NextMino の先頭を ActiveMino にする。

```text
同じ Player の ActiveMino が存在しない
    ↓
Next.order が最小の NextMino を取得
    ↓
Next を削除
    ↓
Active + Position + Rotation + Move + Rotate を付与
    ↓
スポーン位置で衝突するなら Board に GameOver を付与
```

### 7.6 InputSystem

入力を読み、ActiveMino の `Move` / `Rotate` / `HoldRequest` / `HardDrop` を更新する。

```text
左入力     -> Move.dx = -1
右入力     -> Move.dx = 1
下入力     -> Move.dy = 1
回転入力   -> Rotate.direction = Cw / Ccw / Half
Hold入力   -> HoldRequest を付与
HardDrop   -> HardDrop を付与
```

独自の MoveEvent / RotateEvent は作らない。

### 7.7 MoveSystem

ActiveMino の `Move` を処理する。

```text
ActiveMino の Kind / Position / Rotation / Move を取得
    ↓
Kind + Rotation から一時形状を取得
    ↓
Position + Move の仮位置を計算
    ↓
Board.Matrix と一時形状を合成して衝突判定
    ↓
衝突しないなら Position を更新
    ↓
衝突するなら Position は更新しない
    ↓
Move を 0 に戻す
```

衝突した場合は移動量を0として扱う。

`Position` は変更しないため、Bevy の変更検知で「成功した移動」だけを拾える。

### 7.8 RotateSystem

ActiveMino の `Rotate` を処理する。

```text
ActiveMino の Kind / Position / Rotation / Rotate を取得
    ↓
回転後 Direction を計算
    ↓
SRS 候補を順に試す
    ↓
Board.Matrix と一時形状を合成して衝突しない候補があれば Position / Rotation を更新
    ↓
すべて失敗したら更新しない
    ↓
Rotate を None に戻す
```

最初は SRS なしで、単純回転だけ実装してよい。

### 7.9 GravitySystem

Board Entity の `Gravity` を進め、一定時間ごとに ActiveMino の `Move.dy` に `1` を加える。

```text
Gravity.timer が満了
    ↓
同じ Player の ActiveMino を取得
    ↓
Move.dy += 1
    ↓
Gravity.timer をリセット
```

### 7.10 LockDownSystem

ActiveMino が下方向へ移動できない場合に `LockDown` を付与し、タイマーを進める。

```text
ActiveMino が下方向へ移動できない
    ↓
LockDown がなければ付与
    ↓
Position または Rotation が変わったら timer をリセット
    ↓
timer が満了したら固定対象にする
```

固定対象の表現は、余計な Event を増やさず `Fix` マーカーでよい。

```rust
#[derive(Component)]
struct Fix;
```

### 7.11 FixMinoSystem

`Active + Fix` の Mino Entity を Board の Matrix に固定する。

```text
Active + Fix Mino を取得
    ↓
Kind + Rotation から一時形状を取得
    ↓
Position を使って Board.Matrix に固定済みブロックを虚部として書き込む
    ↓
Mino Entity を despawn
    ↓
Board から HoldUsed を削除
```

固定済み Mino Entity は残さない。

### 7.12 LineClearSystem

Board の `Matrix` だけを対象にライン消去する。

```text
Board.Matrix を下から走査
    ↓
全セルの虚部が0ではない行を検出
    ↓
対象行を削除
    ↓
上の行を下へ詰める
```

### 7.13 HoldSystem

`HoldRequest` が付いた ActiveMino を処理する。

#### 初回 Hold

```text
HoldRequest + ActiveMino を取得
    ↓
Board に HoldUsed があれば何もしない
    ↓
同じ Player の HoldMino が存在しない
    ↓
Active / Position / Rotation / Move / Rotate / LockDown / HoldRequest を削除
    ↓
Hold を付与
    ↓
Board に HoldUsed を付与
```

この後、ActiveMino が存在しないため `SpawnNextMinoSystem` が NextMino を ActiveMino にする。

#### 2回目以降の Hold

```text
HoldRequest + ActiveMino を取得
    ↓
Board に HoldUsed があれば何もしない
    ↓
同じ Player の HoldMino を取得
    ↓
ActiveMino から Active / Position / Rotation / Move / Rotate / LockDown / HoldRequest を削除
    ↓
ActiveMino に Hold を付与
    ↓
HoldMino から Hold を削除
    ↓
HoldMino に Active / Position / Rotation / Move / Rotate を付与
    ↓
Board に HoldUsed を付与
```

`Hold` 自体は値を持たない。

### 7.14 RenderSyncSystem

CLI では Board.Matrix に ActiveMino を一時合成して表示する。

GUI では Board / Mino のゲームロジック Component から、描画用 Entity や `Transform` を更新する。

RenderSyncSystem はゲーム状態を変更しない。

---

## 8. 対戦拡張設計

対戦対応では、各 Entity に `Player` を付ける。

```text
Player 1:
  Board + Matrix + Gravity
  Mino + Active
  Mino + Next
  Mino + Hold
  Mino + Bag

Player 2:
  Board + Matrix + Gravity
  Mino + Active
  Mino + Next
  Mino + Hold
  Mino + Bag
```

対戦用の攻撃キューは、初期実装では入れない。

必要になった時点で以下を追加する。

```rust
#[derive(Component)]
struct AttackQueue {
    attacks: VecDeque<GarbageAttack>,
}
```

`AttackQueue` は Board ではなく、独立した Entity に `Player + AttackQueue` として付与する。

---

## 9. ディレクトリ構成

```text
src/
├─ main.rs
├─ config/
│  ├─ mod.rs
│  ├─ board.toml
│  └─ control.toml
├─ game/
│  ├─ mod.rs
│  ├─ components.rs
│  ├─ resources.rs
│  ├─ systems/
│  │  ├─ mod.rs
│  │  ├─ setup.rs
│  │  ├─ input.rs
│  │  ├─ bag.rs
│  │  ├─ next.rs
│  │  ├─ spawn.rs
│  │  ├─ movement.rs
│  │  ├─ rotation.rs
│  │  ├─ gravity.rs
│  │  ├─ lock_down.rs
│  │  ├─ fix.rs
│  │  ├─ line_clear.rs
│  │  └─ hold.rs
│  └─ rules/
│     ├─ mod.rs
│     ├─ shape.rs
│     ├─ collision.rs
│     └─ srs.rs
├─ render/
│  ├─ mod.rs
│  ├─ cli.rs
│  └─ bevy_render.rs
└─ tests/
   ├─ bag_tests.rs
   ├─ movement_tests.rs
   ├─ rotation_tests.rs
   ├─ line_clear_tests.rs
   └─ hold_tests.rs
```

---

## 10. 最小実装ステップ

### Step 1: Component と Board を作る

* `Board`
* `Matrix`
* `Mino`
* `Kind`
* `Position`
* `Rotation`
* `Move`
* `Rotate`

### Step 2: Bag / Next / Spawn を作る

* `Bag`
* `Next`
* `Active`
* `BagSystem`
* `NextSystem`
* `SpawnNextMinoSystem`

### Step 3: CLI 表示を作る

* Board.Matrix を表示
* ActiveMino を一時合成して表示
* NextMino / HoldMino を表示

### Step 4: 移動と衝突判定を作る

* `MoveSystem`
* `collision(board, kind, position, rotation)`
* 移動成功時のみ `Position` を更新

### Step 5: 回転を作る

* `RotateSystem`
* 最初は単純回転
* 後から SRS を追加

### Step 6: 重力と固定を作る

* `Gravity`
* `GravitySystem`
* `LockDown`
* `Fix`
* `FixMinoSystem`

### Step 7: ライン消去を作る

* `LineClearSystem`
* Board.Matrix の行詰め

### Step 8: Hold を作る

* `Hold`
* `HoldRequest`
* `HoldUsed`
* `HoldSystem`

### Step 9: GUI に移行する

* Board / Mino のゲームロジックは変えない
* 描画 Entity と `Transform` だけ追加する

---

## 11. テスト方針

### 11.1 Bag / Next

* BagSystem が7種類の BagMino を生成する
* NextSystem が BagMino を NextMino に変換する
* Next.order は単調増加する
* Next を消費しても既存 order を詰め直さない

### 11.2 Movement

* 左右移動できる
* 壁を越えない
* 固定済みブロックに重ならない
* 衝突時は `Position` が更新されない
* 処理後に `Move` が0へ戻る

### 11.3 Rotation

* 回転できる
* 衝突する回転では `Rotation` が更新されない
* 処理後に `Rotate` が `None` へ戻る

### 11.4 Fix / LineClear

* 固定時に Board.Matrix の虚部にミノ種別が書き込まれる
* 固定後に Mino Entity が despawn される
* 1〜4ライン消去できる
* 消去後に上の行が正しく落ちる

### 11.5 Hold

* 初回 Hold で ActiveMino が HoldMino になる
* Hold 後に ActiveMino が Next から補充される
* 2回目以降の Hold で ActiveMino と HoldMino が入れ替わる
* Board に `HoldUsed` がある間は Hold できない
* 固定後に `HoldUsed` が削除される

---

## 12. 結論

本設計では、ECS の基本に従い、状態を Component の組み合わせで表す。

```text
Mino + Bag
Mino + Next
Mino + Active
Mino + Hold
```

参考実装のように、固定済みブロックは Board の Matrix に集約する。固定後の Mino Entity は残さない。

初期実装では、独自 Event や大きな State 構造体を増やさず、`Move` / `Rotate` / 状態マーカー Component の付け替えで進める。

疑問点:

* `Move` / `Rotate` は ActiveMino に常時付与して0へ戻す方針でよいか、それとも入力時だけ付与して処理後に削除する方針にするか
* `Fix` は固定対象マーカーとして追加してよいか、それとも `LockDown` の完了状態だけで FixMinoSystem に渡すか
