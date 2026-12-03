# テトリス 設計書

## 1. 目的

保守性の高いテトリスを実装する。

- 最初に **1人用テトリス** を完成させる。対戦、アイテム、GUI、ネットワーク同期は後から追加する。
- 最初の実装先は Bevy とする。Piston など、ほかのゲームエンジンでも同じ契約(トレイト)を実装できるようにする。
- 汎用性とわかりやすさを優先する。そのために、エンジンごとにルールを実装し直すことは許容する。
- 最終的には、**ローグライクテトリス**を作る。最初は通常のルールで遊び、SRS、新しいミノ、Tスピンのスコアアップなどを手に入れて強くなるゲームにする。

## 2. 全体構成

| 層 | 役割 | 依存してよいもの |
| --- | --- | --- |
| `tetris_core` | ルールの契約(トレイト)だけを定義する。型も実装も持たない | Rust の標準ライブラリだけ |
| `adapter_bevy/core` | CUI / GUI で共有する具象。Component にはしない | `tetris_core`、`rand`、`num-complex` |
| `adapter_bevy/cui_new` | 今の CUI。`main.rs` が使う。core の型を包んで Component にし、入力・出力・進行を加える | `tetris_core`、`adapter_bevy/core`、Bevy、`serde`、`toml` |
| `adapter_bevy/cui_old` | 古いルール(壁蹴りも自動移動もない)の CUI。比較用に残していて、`main.rs` からは使わず、編集しない。構成は `cui_new` と同じ | `tetris_core`、`adapter_bevy/core`、Bevy、`serde`、`toml` |

依存の向きは `adapter_bevy/cui_new` → `adapter_bevy/core` → `tetris_core` とし、逆向きには参照しない。`cui_new` から `tetris_core` を直接使うのはよい。`cui_old` も同じ向きで依存し、`cui_new` とは互いに参照しない。

ほかのエンジンに対応するときは、`adapter_piston` のように `adapter_<エンジン名>` を追加する。

```text
tetrogue/src/
├─ main.rs              起動(`tetrogue::...` を使う薄いバイナリ)
├─ lib.rs               `tetris_core` と `adapter_bevy` を公開する
├─ tetris_core/
│  ├─ models/
│  │  ├─ mino.rs          MinoModel
│  │  ├─ board.rs         BoardModel
│  │  └─ score_board.rs   ScoreBoardModel
│  └─ services/
│     ├─ collision.rs     CollisionService
│     ├─ placement.rs     PlacementService
│     ├─ rotation.rs      RotationService
│     ├─ spawn.rs         SpawnService
│     ├─ hold.rs          HoldService
│     ├─ spin.rs          SpinService
│     └─ game_over.rs     GameOverService
└─ adapter_bevy/
   ├─ core/
   │  ├─ models/          Mino, Board, ScoreBoard
   │  ├─ services/        BevyCollisionService、BevyPlacementService、BevySuperRotationService(SRS)、BevyNormalRotationService、BevySpawnService、BevyHoldService、BevySpinService、BevyGameOverService
   │  └─ (テストは、クレートの `tests/adapter_bevy/core/` に置く)
   ├─ cui_new/
   │  ├─ plugin.rs        CuiPlugin(設定の登録と、`CuiSet` による system の実行順)
   │  ├─ config/          board.toml, control.toml, handling.toml と、その読み込み
   │  ├─ models/          CuiMino, CuiBoard, CuiShift など
   │  ├─ services/        CuiServices(トレイトの実装。回転は常に SRS)、finish_turn、join / split、fall
   │  ├─ systems/
   │  │  ├─ input.rs      キー入力(左右の自動移動を含む)
   │  │  ├─ processor.rs  ゲームの進行(ソフトドロップを含む)
   │  │  ├─ output.rs     画面表示
   │  │  └─ setup.rs      起動時の初期化
   │  └─ tests/
   └─ cui_old/            古いルールの CUI。比較用。構成は cui_new と同じ。旧 core と旧トレイトの写しを `legacy/` に持つ
```

```text
tetrogue/tests/
└─ adapter_bevy/
   ├─ main.rs             統合テストの入口(`mod core;` など)
   ├─ fixtures.rs         複数のテストで使うヘルパー
   └─ core/               `src/adapter_bevy/core/` と同じ構成
      ├─ models/          mino.rs, board.rs, score_board.rs
      └─ services/        collision.rs, placement.rs, rotation.rs, spawn.rs, hold.rs, spin.rs, game_over.rs
```

`mod.rs` は省略している。

## 3. 設計のルール

### 置き場所

- **1つのモデルで完結する動き**は、`tetris_core/models` のトレイトに置く(例: ミノの移動、ライン消去、得点の加算)。
- **複数のモデルが関わる処理**は、`tetris_core/services` のトレイトに置く(例: 衝突判定、ホールド、スピンの判定)。
- **Next / Hold** は、専用の型を作らない。ミノを状態(next / move / hold)で分け、ミノの配列で持つ。`SpawnService` と `HoldService` が配列を受け取って返す。
- **Bevy の system**は、画面ごとの `systems/` に置く。`services/` には、トレイトの実装と、複数の service をまとめた関数(`finish_turn`)だけを置く。
- **struct・列挙型・実装**は、アダプタに置く。ただし、独自のメソッドは増やさない。処理はトレイトのメソッドの中に書く。型に直接実装するのは、値を作るコンストラクタ(`Mino::new`、`Board::new`)、読み取り用のアクセサ、座標を求める `Mino::cells` に限る。
- **フィールドは隠す。** core の型(`Mino`・`Board`・`ScoreBoard`)のフィールドは、core の中(models と services)だけから見える(`pub(in crate::adapter_bevy::core)`)。外(cui・gui・テスト)は、読み取り用のメソッドと、トレイトのメソッドで扱う。

### トレイト

- トレイトには宣言だけを書き、既定メソッドで実装しない。
- どのトレイトも、使うデータを関連型(`type`)で宣言し、`self` は受け取らない。実装する型は、アダプタの状態を持たない型(`BevyPlacementService` など)か、モデルそのもの(`Mino`、`Board`、`ScoreBoard`)。
  - 変更するデータは値で受け取り、変更後の値を返す。複数あるときはタプルで返す。
  - 読むだけのデータや、判定(`check_*`)に使うデータは、参照で受け取る。
  - 引数で動作を切り替えず、操作ごとにメソッドを分ける。
- どのトレイトでも、元の値は書き換えない。
- トレイト同士は継承させず(スーパートレイトにしない)、他のトレイトの機能が必要なときは、具象側で組み合わせる(例: `BevyPlacementService` が `BevyCollisionService` を使う)。使う側は `T: PlacementService + SpawnService + HoldService` のように組み合わせる。
- 各トレイトの関連型は独立している。ジェネリックな処理で型を揃える必要があれば、使う側の `where` 句で指定する。

### モジュール結合度

わかりやすさを優先し、**スタンプ結合**を使う。

- services には、幅や座標などの値をばらばらに渡さず、`Board` や `Mino` などのモデルを渡す。メソッドがモデルの一部の値しか使わなくてもよい。
- 複数のモデルを1つの struct にまとめて渡すことはしない。使うモデルだけを、それぞれ引数で渡す。

### 書き方

- models と services では、テストも含めて `mut` 変数を使わない。ただし、system とそのテストでは、Bevy の API に必要な `mut` だけを使ってよい。構造体の更新構文や、`map`・`fold`・`partition` などで新しい値を作る。
- `mod.rs` には、モジュールの宣言、`pub use`、モジュールの説明だけを書く。型や実装は専用のファイルに置く。
- 1行で済む処理を、わざわざ関数に切り出さない。
- 必要になるまで、型・トレイト・抽象化を追加しない。

### ローグライクのルール

- ルールの実装は、ルールごとに型を分ける(例: `BevyNormalRotationService`、`BevySuperRotationService`)。有効なルールは、プレイヤーの Entity の Component で表す。system の停止・再開では切り替えない。
- どれか1つだけが有効なルール(回転など)は、enum の Component にし、値を書き換えて切り替える。マーカー Component の付け外しにはしない。
- 重ねられる強化(Tスピンのスコアアップなど)は、値を持つ Component にする。
- ミノの追加は、出現するミノの一覧を持つ Component で表す。
- 重ねられる強化と、ミノの追加は、まだ実装していない。必要になったときに作る。
- 回転のルールを足す手順(`cui_new`): `CuiRotationRule` に値を足す、core にサービスの型を作る、その型に `RotationRuleService`(`RULE` に足した値)を実装する、`plugin.rs` に `rotate_system::<新しい型>` を1行足す。

## 4. `tetris_core` の契約

どのメソッドも、データを受け取り、変換したデータを返す(判定は `bool`)。衝突判定は models に含めず、`CollisionService::check_collide` で行う。

### models

| トレイト | メソッド | 動作 |
| --- | --- | --- |
| `MinoModel`(`type Mino`) | `left_shift` / `right_shift` | 左右に1マス動かす。回転の記録を解除する |
| | `soft_drop` / `fall` | 1マス下げる(操作 / 重力)。回転の記録を解除する |
| | `rotate_cw` / `rotate_ccw` | 90度回転する(補正位置は試さない)。直前の操作が回転だったことを記録する(move 状態のとき) |
| | `lock_down` | ロックダウンを確定させる(`count` を 0 にする。ハードドロップなどの強制固定用) |
| | `reset_lock_down` | 接地中の移動・回転で、やり直しを1回使う(`count` を 1 減らし、`timer` を `LOCK_DOWN_TIME` に戻す。0 なら 0 のまま。`count` が 1 のとき、つまり15回やり直した後の次のやり直しで、0 になって確定する) |
| | `tick_lock_down` | 接地中に毎フレーム呼ぶ。`timer` を経過時間だけ減らし、0 になったら `count` を 0 にする。move 状態以外では何もしない |
| `BoardModel`(`type Board`) | `add_line` | せり上がり。最下段に1マス空いた行を足して、全体を1行上げる |
| | `clear_line` | 揃った行を消して詰める |
| | `check_top_out` | 盤面の最上段(行 0)にブロックがあるか |
| | `check_perfect_clear` | 盤面にブロックが残っていないか |
| `ScoreBoardModel`(`type ScoreBoard`) | `add_clear` | 得点板に記録した直前の消去ライン数・スピン・パーフェクトクリアから、得点・消去ライン数の合計・コンボ・Back-to-Back を更新する |
| | `add_soft_drop` | 1セルにつき1点を加算する |
| | `add_hard_drop` | 落下したセル数を受け取り、1セルにつき2点を加算する |
| | `fall_interval` | レベルから落下間隔(`Duration`)を返す |

得点板は、得点・消去ライン数の合計・コンボ・Back-to-Back・直前の消去ライン数・スピン・パーフェクトクリアを持つ。レベルは、消去ライン数の合計から求める。

### services

| トレイト | メソッド | 動作 |
| --- | --- | --- |
| `CollisionService` | `check_collide` | ミノと盤面の接触・重複を判定する |
| `PlacementService` | `ghost` | 着地位置のミノを返す |
| | `hard_drop` | 着地位置に動かし、`lock_down` で確定したミノと、`add_hard_drop` で更新した得点板を返す |
| | `lock` | move 状態で `count` が 0 のとき、盤面にミノを固定した盤面を返す。固定しないときは `None` |
| | `clear` | ライン消去した盤面と、消去ライン数・スピン・パーフェクトクリアを記録して `add_clear` で更新した得点板を返す |
| `RotationService` | `rotate_cw` / `rotate_ccw` / `rotate_half` | 回転後に接触しない位置を探したミノを返す。回転できなければ、受け取ったミノをそのまま返す。通常の回転(その場だけ)も SRS(壁蹴りの候補を順に試す)も、このトレイトを実装する |
| `SpawnService` | `seven_bag` | 7種のミノを、シャッフルして next 状態の配列で返す |
| | `fill_next` | next 状態のミノが表示数より少なければ、`seven_bag` で補充する |
| | `next` | move 状態のミノがなければ、next 状態でカウントが 0 のミノを、出現位置で move 状態にする |
| `HoldService` | `hold` | hold 状態のミノが lock されていなければ、move 状態のミノを hold 状態にして lock する。hold 状態のミノがあれば、そのミノを出現位置で move 状態にする。lock されているときは、配列をそのまま返す |
| | `unlock_hold` | hold 状態のミノの lock を解除する |
| `SpinService` | `check_spin` | 直前の操作が回転で、ミノが上下左右に動けないとき、スピンと判定する(Mini の区別なし。すべてのミノを同じに扱う) |
| `GameOverService` | `check_block_out` | 出現したミノが盤面と重なるか |
| | `check_lock_out` | 固定したミノのセルがすべて表示領域より上にあるか |

`MinoModel` のロックダウンは、次の規則で動く。

- 接地中に 0.5 秒(`LOCK_DOWN_TIME`)のカウント(`timer`)を行う。adapter が接地中に毎フレーム `tick_lock_down` を呼ぶ。
- 接地中の操作(移動・回転)があれば、`reset_lock_down` で `timer` を戻し、`count` を 1 減らす。
- `timer` が 0 になったら、`count` を 0 にする。
- `count` が 0 のとき、`PlacementService::lock` で固定できる。
- `count` の初期値は `LOCK_DOWN_COUNT`(= `LOCK_DOWN_RESETS` + 1 = 16)。15 回やり直してもまだ固定されず、16 回目で 0 になる。
- ハードドロップなど、猶予なしで固定するときは `lock_down` で `count` を 0 にする。

### 固定の流れ

```text
check_spin → lock(固定しないときはここで終了) → check_lock_out → clear → unlock_hold → fill_next → next → check_block_out
```

## 5. 共有する具象(`adapter_bevy/core`)

### models

| 型 | 内容 |
| --- | --- |
| `Mino` | `kind: MinoKind`、`index: Index`、`direction: Direction`、`state: MinoState`(フィールドは core の中だけから見える)。`MinoModel` を実装する。公開するのは、`Mino::new(kind, index, direction, state)`、`kind()`・`index()`・`direction()`・`state()`、`cells()`(ミノが占める座標) |
| `MinoState` | `Next { count }`(待ち行列。`count` は順番、0 が次)、`Move { count, timer, last_rotation }`(操作中。`count` はロックダウン確定までの残り機会で、`LOCK_DOWN_COUNT`=16 から始まり、やり直せる回数は `count - 1`。`timer` は接地中のカウント。`last_rotation` は、直前の操作が回転だったときの回転前の向き)、`Hold { locked }`(ホールド中。`locked` が真ならホールドできない) |
| `Index` | 盤面上の座標。`i` は行(下が正)、`j` は列(右が正)。盤面の外も表せるように `i32` にする |
| `Board` | セルの並び、幅、隠し行の数(フィールドは core の中だけから見える)。`BoardModel` を実装する。公開するのは、`Board::new(width, visible_rows, hidden_rows)`、`Board::from_rows(rows, hidden_rows)`(セルを指定して作る)、`rows()`・`width()`・`hidden_rows()` |
| `ScoreBoard` | `score`、`lines`、`combo`、`back_to_back`、`last_lines`、`spin`、`perfect_clear`(フィールドは core の中だけから見える)。`ScoreBoardModel` を実装する。公開するのは、`ScoreBoard::new(...)`(7つの値を指定して作る)、`Default`、それぞれのアクセサ、`level()`(消去ライン数の合計から求める) |

`Complex` は、`num-complex` の `Complex<i32>` を使う。どの型も `Component` を derive しない。画面ごとに包んだ型を Component にする。

Next と Hold は、専用の型を持たない。`Vec<Mino>` を、状態で分けて持つ。

### セルの表現

- Board のセルは実数(`im` が 0)、Mino のセルは実部のない虚数(`re` が 0)で表す。0 は空き、0 以外はミノの種類(`MinoKind::id`、1〜7)。せり上がりのブロックは `GARBAGE`(8)。表示用の型(`Cell` など)は core に置かない。adapter が `MinoKind::from_id` と `GARBAGE` で読み解く。
- `BevyCollisionService::check_collide` は、Board のセルに Mino のセルを足し、実部・虚部がともに 0 でないセルがあれば、重なりと判定する。盤面の外(左右の壁、床、上端より上)は、ブロックがあるものとして扱う。

### ミノの形

- `Mino::cells` は、`kind`・`direction`・`index` から、ミノが占める4マスの座標を求める。
- `MinoKind::shape` は、北向きの形を 0 と 1 の行列で返す。1 がブロックのあるマスを表す。
- 行列の大きさは、I が 4x4、それ以外は 3x3。`Mino::index` は、行列の左上を指す。
- O は、向きが変わっても占めるマスが変わらない。

### 盤面

- 盤面は 10 列 × 40 行。見える行が 20、隠し行が 20(`Board::new(10, 20, 20)`)。
- 行 0 が上端で、上から `hidden_rows` 行は画面に表示しない。
- 空の盤面は `Board::new` で作る。`Board::from_rows` は、すべての行の長さを揃える。
- トップアウトは、最上段(行 0)にブロックがあること(`check_top_out`)。せり上がり(`add_line`)で押し上げられたブロックが行 0 に届くと判定される。
- `lock` は、盤面の外にはみ出したマスを書き込まない。
- 盤面には固定済みのブロックだけを書き込む。操作中のミノは書き込まない。

### services

トレイトごとに、状態を持たない型を、それぞれのファイルで実装する。

| 型 | ファイル | 実装するトレイト |
| --- | --- | --- |
| `BevyCollisionService` | `collision.rs` | `CollisionService` |
| `BevyPlacementService` | `placement.rs` | `PlacementService` |
| `BevySuperRotationService` | `super_rotation.rs` | `RotationService`(SRS) |
| `BevyNormalRotationService` | `normal_rotation.rs` | `RotationService`(壁蹴りなし。その場で置けるときだけ回す) |
| `BevySpawnService` | `spawn.rs` | `SpawnService` |
| `BevyHoldService` | `hold.rs` | `HoldService` |
| `BevySpinService` | `spin.rs` | `SpinService` |
| `BevyGameOverService` | `game_over.rs` | `GameOverService` |

- **ミノの補充:** `seven_bag` は、`rand` の `choose_multiple` で、7種を重複なしでシャッフルする。`fill_next` は、next 状態のミノが `NEXT_LEN`(7)個より少ないときだけ補充する。カウントは、待ち行列の順番になる。
- **出現位置:** 北向きで出す。`i` は `SPAWN_ROW`(= 19。隠し行 20 行の盤面の、隠し行の最下段。形の行列の上端をここに合わせる)、`j` は幅 `SPAWN_BOARD_WIDTH`(10)の盤面の中央。`SpawnService` の引数に盤面がないので、出現位置は盤面の大きさに合わせず、固定する。状態を移すとき(Next → Move、Hold → Move、Move → Hold)は、遷移先の初期値にする(Move は `count`=`LOCK_DOWN_COUNT`、`timer`=`LOCK_DOWN_TIME`、`last_rotation`=`None`。Hold は `locked`=真)。
- **ロックダウン:** 規則は第4節の `MinoModel`。`Move` の `count` は、ロックダウン確定までの残り機会(最大 `LOCK_DOWN_COUNT` = `LOCK_DOWN_RESETS`+1 = 16)。`LOCK_DOWN_RESETS`=15 回までやり直せ、16回目のやり直しで 0 になる。`timer` は接地中の 0.5 秒(`LOCK_DOWN_TIME`)のカウントで、adapter が接地中に毎フレーム `tick_lock_down` で進め、操作のたびに `reset_lock_down` で戻す。`count` が 0 のミノだけを、`lock` で固定できる。`hard_drop` は `lock_down` で 0 にする。接地の判定(1マス下げた位置が置けない)は adapter が行う。
- **回転:** `BevyNormalRotationService`(その場で置けるときだけ回す)と `BevySuperRotationService`(SRS の壁蹴りの候補を、表の順に試す)が、どちらも `RotationService` を実装する。どのメソッドも、回転後に接触しない位置を探し、回転できなければ受け取ったミノをそのまま返す。回転は `MinoModel::rotate_cw` / `rotate_ccw`(move 状態なら `last_rotation` に回転前の向きを記録する)で行う。SRS の表は、時計回りの4通りを `rotate_cw`、反時計回りの4通りを `rotate_ccw` の中に持つ。`rotate_half` は `MinoModel` の回転を2回呼ぶ。180度回転には表がないので、SRS でも壁蹴りをしない。
- **スピン:** `check_spin` は、`last_rotation` が記録されていて、ミノが左右・下・上のすべてに動けないときに真。T 以外のミノも、Mini の区別なしで、同じに扱う。
- **得点:** 点数にレベルを掛ける。消去の表は、1〜4 ライン(100・300・500・800)、スピン(400・800・1200・1600)。Back-to-Back(4 ライン消去と、1 ライン以上を消したスピンが続くとき)は 1.5 倍、コンボは 1 回につき 50 点、パーフェクトクリアは 800・1200・1800・2000(Back-to-Back の 4 ライン消去は 3200)。
- **落下間隔:** `fall_interval` は、ガイドラインの式 `(0.8 - (level - 1) * 0.007) ^ (level - 1)` 秒。レベルは 20 を上限とする。

## 6. CUI(`adapter_bevy/cui_new`)

キーは Bevy のウィンドウで受け取り、画面はターミナルに表示する。ウィンドウには何も描画しない。

`adapter_bevy/cui_old` は、古いルール(壁蹴りも自動移動もない)の CUI で、比較用に残している。`main.rs` からは使わず、編集しない。

### models

| 型 | 内容 | 文字での表示 |
| --- | --- | --- |
| `CuiMino` | `Mino`(move 状態)を包む Component。`MinoModel` を実装する(ロックダウンの状態 `count`・`timer` は、この `Mino` が持つ)。`#[require]` で、空の `CuiHold`、初期状態の `CuiScoreBoard`・`CuiShift`・`CuiSoftDrop` も付く | なし(盤面に重ねて表示する) |
| `CuiBoard` | `Board`(幅 10、見える 20 行、隠し 20 行の 10×40)を包む Component。`BoardModel` を実装する | 隠し行(`hidden_rows()`)を除いた盤面 |
| `CuiNext` | next 状態のミノの `Vec<Mino>` を包む Component。先頭が次に出る | `preview` で、先頭から指定した数を `I O T` のように表示 |
| `CuiHold` | hold 状態のミノの `Vec<Mino>`(0個か1個)を包む Component。ホールドできるかは、ミノの状態 `Hold { locked }` が持つ | 種類の1文字。空なら `-` |
| `CuiScoreBoard` | `ScoreBoard` を包む Component。`ScoreBoardModel` を実装する。固定・ハードドロップ・ソフトドロップの得点を貯めるだけで、画面には出さない。`fall_interval` は使わない(落下の間隔は `gravity_seconds`) | なし |
| `CuiGravity` | 自動落下のタイマー(Component) | なし |
| `CuiShift` | 左右の自動移動(DAS・ARR・DCD)の状態(Component)。Bevy に依存せず、経過時間と `ShiftKeys`(左右キーの状態)から「動かす回数」を返す。`cut` で DCD を始める | なし |
| `CuiSoftDrop` | ソフトドロップのキーが押されているか(Component。`bool` を包む。初期値は false) | なし |
| `CuiGameOver` | ゲームオーバーを表すマーカー(Component) | なし |
| `CuiMinoKind` / `CuiCell` | `MinoKind` を包む表示用の型 / 盤面のセル(`Complex<i32>` の実部。0 は `Empty`、`GARBAGE` は `Garbage`、それ以外は `MinoKind::from_id` で `Mino(kind)`)から変換する表示用の enum | 種類の1文字 / 空のマスは `.`、せり上がりのブロックは `#` |

### services

- `CuiServices` は、`CollisionService`・`PlacementService`・`SpinService`・`GameOverService`・`SpawnService`・`HoldService` を Cui の型で実装する。処理は core の `BevyCollisionService`・`BevyPlacementService`・`BevySpinService`・`BevyGameOverService`・`BevySpawnService`・`BevyHoldService` に任せ、ルールを実装し直さない。`CuiMino`・`CuiBoard`・`CuiScoreBoard` も同じように、core の型に処理を任せる。
- `SpawnService` と `HoldService` は、操作中のミノ・Next・Hold が1つの `Vec<Mino>` になっているので、`CuiServices` の `Minos` も `Vec<Mino>` にしている。Component との間は、`join`(`CuiMino`・`CuiNext`・`CuiHold` → 配列)と `split`(配列 → move・next・hold を状態で分ける。順番は保つ)で行う。
- 回転は、`CuiServices` の `RotationService` の実装が、常に `BevySuperRotationService`(SRS)に任せる。回転のルールを切り替える仕組みも、設定もない(`BevyNormalRotationService` は使わない)。引数は、回転前のミノと盤面の順で、回転できなければ、受け取ったミノをそのまま返す。
- `finish_turn` は、`固定の流れ`(第4節)を続けて行い、`Turn`(盤面・得点板・ホールド・Next・次のミノ・ロックアウトしたか)を返す。順番は、`check_spin`、`lock`(ロックダウンが確定していなければ `None` で、何も変えずにミノをそのまま返す)、`check_lock_out`、`clear`、`unlock_hold`、`fill_next`、`next`。確定済み(`count` が 0)のミノだけを渡す。ハードドロップは `hard_drop` が確定させたミノを、自動落下は `tick_lock_down` で確定したミノを渡す。出したミノが置けるか(`check_block_out`)は、`game_over_system` が確かめる。
- `fall` は、自動落下の計算(先に着地まで落とす、タイマーの回数だけ落とす、接地していれば `tick_lock_down` でロックダウンを進める、`lock` が `Some` かで固定するかを判定)を行う。Bevy に依存しない。`gravity_system` が呼ぶ。`is_grounded` は、接地(1マス落とした位置が置けない)の判定で、`shift_system`・`rotate_system`・`fall` が使う。

### systems

system は `systems/` に置き、models や services を呼び出す。ルールは system に書かない。

| system | 置き場所 | 動作 |
| --- | --- | --- |
| `setup_system` | `setup.rs` | 起動時に、1つの Entity に `CuiBoard`、`CuiMino`、`CuiNext`(`fill_next` で1巡分を補充して、1個を `next` で出す)、`CuiGravity` を付ける。`CuiHold`、`CuiScoreBoard`、`CuiShift`、`CuiSoftDrop` は、`CuiMino` の `#[require]` で初期値のまま付く |
| `quit_input_system` | `input.rs` | 終了キーでアプリを終了する。ゲームオーバー後も使える |
| `shift_system` | `input.rs` | 左右キーに応じて、ミノを左右に動かす(DAS・ARR・DCD)。ミノを動かす前にホールドキーが押されていれば、動かさない。ミノは1マスずつ `check_collide` を確かめて動かす。動く前に接地していて、ミノが動いたときは、`reset_lock_down` を呼ぶ |
| `hold_system` | `input.rs` | 実行条件 `hold_pressed`(ホールドキーがこの更新で押された)のときだけ、`join` した配列に `CuiServices::hold` を呼ぶ。ホールドが行われたとき(配列が変わったとき)だけ、`next` で次のミノを出して(ホールドが空だったとき)`split` し、書き戻して `CuiShift::cut` を呼ぶ |
| `rotate_system` | `input.rs` | `CuiServices` の `RotationService`(SRS)で回す。反時計回り、時計回り、180度回転の順に、押された操作だけを行う。置けるかは `RotationService` が確かめる。回る前に接地していて、ミノが変わったときは、`reset_lock_down` を呼ぶ |
| `hard_drop_system` | `input.rs` | 実行条件 `hard_drop_pressed`(ハードドロップキーがこの更新で押された)のときだけ、`CuiServices::hard_drop`(落ちたセルごとに2点)で落として `finish_turn` を呼び、`CuiShift::cut` を呼ぶ |
| `soft_drop_system` | `input.rs` | ソフトドロップのキーが押されているかを、`CuiSoftDrop` に書く |
| `gravity_system` | `processor.rs` | 一定時間ごとに落とす。`CuiSoftDrop` が真の間は、間隔が短くなる。落とせなければ、その更新の残りは落とさない。落としたあとに接地していれば、実時間で `tick_lock_down` を呼び、`lock` が `Some`(タイマーが満了したか、`count` が 0)なら `finish_turn` を呼び、`CuiShift::cut` を呼ぶ(書き戻しは、`hold_system`・`hard_drop_system` と同じ `turn.rs` の関数)。接地していなければ、タイマーを進めず、固定もしない。`CuiSoftDrop` が真の間に落ちたセルごとに、`add_soft_drop` で1点を足す |
| `game_over_system` | `processor.rs` | 操作中のミノが `check_block_out` なら(ブロックアウト)、`CuiGameOver` を付ける。それ以降は、入力も自動落下も止まる。ロックアウト(`finish_turn` が `locked_out` を返したとき)は、固定した system が `turn.rs` の関数で `CuiGameOver` を付ける |
| `refill_system` | `processor.rs` | Next が `NEXT_LEN`(7)個未満なら、`fill_next` で1巡分を補充する |
| `output_system` | `output.rs` | 表示する内容が変わったときだけ、画面全体を表示し直す。表示する文字列は `screen` で作る。接地中は、ロックダウンのタイマーで `CuiMino` が毎フレーム変わるので、前に出力した文字列と同じなら出力し直さない(`changed`) |

`quit_input_system` 以外は、`CuiPlugin` で次の順に実行する。

```text
game_over → shift → hold → [rotate → hard_drop] → game_over → soft_drop → gravity → game_over → refill → output
```

`[...]` は、順番を保った1つのグループで、`hold_not_pressed`(ホールドキーがこの更新で押されていない)を実行条件にする。`hold` は `hold_pressed`、`hard_drop` は `hard_drop_pressed` も実行条件にする(`hard_drop` は `hold_not_pressed` と両方を満たしたときだけ実行する)。条件を満たさない system は飛ばし、順番は変わらない。

この順番は、`plugin.rs` の `CuiSet`(SystemSet)で宣言する。`configure_sets` で `SpawnCheck → Operate → OperateCheck → Fall → FallCheck → Refill → Output` を `.chain()` し、system を `.in_set` で振り分ける。

| `CuiSet` | system |
| --- | --- |
| `SpawnCheck` | `game_over` |
| `Operate` | `shift → hold → [rotate → hard_drop]` |
| `OperateCheck` | `game_over` |
| `Fall` | `soft_drop → gravity` |
| `FallCheck` | `game_over` |
| `Refill` | `refill` |
| `Output` | `output` |

- **ゲームオーバー判定:** 置けないミノを動かさないように、ミノが出る可能性のある system の直後に必ず行う。順番を指定した system の間では、`Commands` で付けた `CuiGameOver` が次の system までに反映される。
- **Next の補充:** `finish_turn` の中の `fill_next` と `refill_system` が補充する。1フレームにミノが出るのは、入力(ホールドかハードドロップ)と自動落下の最大2回なので、毎フレーム7個以上にしておけば空にならない。1フレームにミノが出る回数を増やすときは、補充の条件も見直す。
- **書き戻し:** 必ず `set_if_neq` を使う。`output_system` は、変更された Component があるときだけ表示するため。

### 入力

- ホールドキーを押したフレームでは、ほかの操作をしない。
- 左右移動以外(回転、ホールド、ハードドロップ)は、キーを押した瞬間に1回だけ行う。長押しでは繰り返さない。
- `hold_system`、`rotate_system`、`hard_drop_system` の順に処理する。`hold_system` には `hold_pressed`、ハードドロップには `hard_drop_pressed` を付ける。回転とハードドロップには `hold_not_pressed` も付けるので、ホールドを押したフレームは、ホールドだけを行う。
- 回転は、常に SRS で行う。置けるかは `RotationService` が確かめ、回転できなければミノは変わらない。
- ハードドロップは、回転した後のミノを落として固定する。
- 次のミノが出たとき(ホールド、ハードドロップ、自動落下での固定)に、`CuiShift::cut` を呼ぶ。

#### 左右の自動移動

`shift_system` が、`CuiShift` と `HandlingConfig` で行う。

- 左右キーを押した瞬間に1マス動く。DAS が過ぎると1回動き、そのあとは ARR の間隔で動く。
- 左右を同時に押したときは、右を優先する。後から押した方向が優先され、その方向を離して反対が押されたままなら、反対方向を DAS から数え直す(動かない)。
- DAS(Delayed Auto Shift)は、左右キーを押し続けてから、自動移動を始めるまでの時間。
- ARR(Auto Repeat Rate)は、自動移動が始まった後の、1マス移動する間隔。0 なら壁まで一気に動く。
- DCD(DAS Cut Delay)は、次のミノが出たときに、押し続けているキーの自動移動を止める時間。0 なら止めない。DCD が過ぎたら、すでに溜まった DAS から ARR で再開する。

#### ソフトドロップ

`soft_drop_system` がキーの状態を `CuiSoftDrop` に書き、`gravity_system` がそれを読んで落とす。キーを押した瞬間の1マスの移動はない。

- `sdf` は、`CuiSoftDrop` が真の間(キーを押している間)の落下の速さの倍率。落下の間隔は `gravity_seconds / sdf` になる。
- `sdf = 0` のときは、押している間は着地するまで一気に落ちる(固定はしない)。固定は、ロックダウンのタイマーが満了したときに行う。
- 1回の更新で複数マス落ちることがある。落とせなくなったら、その更新の残りの落下は処理しない。固定は、ロックダウンのタイマーが満了したときに行う(下の「ロックダウン」)。
- ロックダウンのタイマーは実時間で進むので、`sdf` を大きくしても、接地後の猶予は変わらない。

#### ロックダウン

ロックダウンの規則と状態は、core の `Mino`(`MinoState::Move { count, timer, .. }`)が持つ(第4節の `MinoModel`)。cui_new には、独自の状態も設定もない。adapter が、接地の判定と、`MinoModel` の呼び出しを行う。

- 接地の判定は、`is_grounded`(`check_collide(&fall(mino), &board)`)。
- `gravity_system`(`fall`)が、落としたあとに接地していれば、毎フレーム `tick_lock_down(mino, time.delta())` を呼ぶ。タイマー(0.5 秒)が 0 になると `count` が 0 になり、`lock` が `Some` を返すので、`finish_turn` で固定する。固定するかは `lock` の `Some` / `None` で決める。接地していなければ、`tick_lock_down` も `lock` も呼ばない(`count` が 0 でも、空中のミノは固定しない)。
- `shift_system`・`rotate_system` は、動く前に接地していて、移動・回転が成功したときに、`reset_lock_down`(`count` を 1 減らし、タイマーを 0.5 秒に戻す)を呼ぶ。動く前に空中だったときと、置けなくて動けなかったときは、呼ばない。`count` は 16 から始まるので、15回やり直しても固定されず、16回目のやり直しで 0 になり、その更新の `gravity_system` で固定される。
- ミノが、これまでより低い行に落ちても、`count` は戻らない(core にその規則はない)。
- ハードドロップは、`hard_drop` が `lock_down` で `count` を 0 にしたミノを返すので、すぐに固定される。
- 次のミノが出たとき(ホールドも含む)は、core が `count` と `timer` を初期値(16、0.5 秒)で出す。
- 接地の時間と回数は、core の固定値(`LOCK_DOWN_TIME`、`LOCK_DOWN_COUNT`)で、設定では変えられない。
- `cui_old` には猶予がない。

### 設定

`board.toml`、`control.toml`、`handling.toml` の内容は、ビルド時に埋め込む。変更したら再ビルドする。`control.toml` のキーは、`bevy::input::keyboard::KeyCode` の名前で書く。

`board.toml`(`BoardConfig`)の項目。盤面は、core の出現位置(行 19)に合わせて、隠し行を 20 行にする(見える 20 行と合わせて 10×40)。回転は、設定ではなく、常に SRS。

| 項目 | 初期値 | 内容 |
| --- | --- | --- |
| `width` | 10 | 盤面の幅(4以上) |
| `visible_rows` | 20 | 表示する行数 |
| `hidden_rows` | 20 | 表示しない行数 |
| `next_visible_count` | 5 | 表示する Next の数(7以下) |
| `gravity_seconds` | 1.0 | 1マス落ちるまでの秒数 |

`handling.toml`(`HandlingConfig`)の項目。時間の単位はミリ秒。

| 項目 | 初期値 | 内容 |
| --- | --- | --- |
| `das_ms` | 150 | DAS |
| `arr_ms` | 30 | ARR。0 なら壁まで一気に動く |
| `dcd_ms` | 0 | DCD。0 なら止めない |
| `sdf` | 20.0 | ソフトドロップの倍率。0 なら着地まで一気に落ちる |

初期設定のキー割り当て(`KeyCode` はキーの位置を表すので、表は US 配列での文字):

| 操作 | キー |
| --- | --- |
| 左 / 右に移動 | `a` / `d` |
| ソフトドロップ | `s` |
| ハードドロップ | `w`、スペース |
| 反時計回り / 時計回りに回転 | `j` / `k` |
| 180度回転 | `l` |
| ホールド | `h` |
| 終了 | `Escape` |

### 起動

リポジトリの `tetrogue/` で `cargo run` を実行する。Bevy のウィンドウを選択した状態で操作する。

Ubuntu では、ウィンドウを開くために `libxkbcommon-x11-0` が必要(依存する `libxcb-xkb1` も一緒に入る)。

## 7. テスト

- `tetrogue/` で `cargo test` を実行する。
- core のテストは `tetrogue/tests/adapter_bevy/core/` に置く。`src/adapter_bevy/core/` と同じフォルダ構成にする(例: `src/.../models/mino.rs` → `tests/adapter_bevy/core/models/mino.rs`)。入口は `tests/adapter_bevy/main.rs` で、cargo が1つの統合テストとして実行する。新しいファイルは、そのフォルダの `mod.rs` に追加する。複数のファイルで使うヘルパーだけを `tests/adapter_bevy/fixtures.rs` に置く。
- テストは、公開されたもの(`tetrogue::tetris_core`、`tetrogue::adapter_bevy`)だけで書く。そのために、クレートは `src/lib.rs` を持ち、`tetris_core` と `adapter_bevy` を公開する。`main.rs` は `tetrogue::...` を使う。
- core のテストの内訳: models(mino、board、score_board)、services(collision、placement、rotation(通常と SRS の両方)、spawn、hold、spin、game_over)。
- `cui_new/tests/`、`gui/tests/`、`cui_old/tests/` は、各 adapter の `mod.rs` の `#[cfg(test)] mod tests;` から読み込むので、`src/` に置いたままにする。`cui_new/tests/` には、config、models、services、input(shift・quit・soft_drop)、hold、rotate、hard_drop、processor、output、setup、shift、plugin(プラグイン全体の流れと実行条件)のテストを書く。ロックダウンのテストは、`input`(接地中の移動で `reset_lock_down`)、`rotate`(接地中の回転で `reset_lock_down`)、`processor`(接地中の `tick_lock_down` と、`lock` での固定)、`plugin`(15回のやり直しと16回目の固定、タイマー満了での固定)に置く。複数のテストファイルで使うヘルパーだけを `fixtures.rs` に置く。
- `cui_old/tests/` は、編集せずに残す。`cargo test` で実行される。`cui_old/legacy/` は、旧 core と旧トレイトの写しで、新しい core の設計に追従しない。
- models と services は、Bevy の `World` を使わずにテストする。
- system は、ウィンドウを開かず、`World` と `Schedule` でテストする。

## 8. 今後の実装

以下は、まだ実装していない要件。実装するときに設計し、この文書に追記する。

- **GUI:** core の型を包み、CUI と同じようにゲームの状態を変更せずに表示する。
- **services の委譲を減らす(GUI を作るときに再検討する):** `CuiServices` の `placement.rs`・`spawn.rs`・`hold.rs` は、`BevyPlacementService`・`BevySpawnService`・`BevyHoldService` への委譲だけを書いていて、GUI にも同じ委譲が必要になる。回転の委譲(`CuiServices` の `RotationService`)も、同じ形になる。GUI が同じ委譲になるか、別の型や処理が必要かを確かめてから決める。
  - サブトレイトのデフォルトメソッドでは、`tetris_core` のトレイトの必須メソッドを実装できない。
  - 実現できる方法は、型の対応だけを宣言するトレイト(例: `BevyTypes`)を作り、`impl<T: BevyTypes + …> HoldService for T` の一括実装(blanket impl)に共通実装を置くこと。包む型ごとに `Borrow` と `From`(core の型への変換)が必要になる。コンパイルとテストが通ることは確認済み。
  - 一括実装にすると、同じトレイトを個別の型に直接実装できなくなる。
- **対戦:** プレイヤーごとに Entity を分ける。お邪魔ラインの追加と、攻撃を溜める `AttackQueue` は、対戦機能を作るときに追加する。`output_system` は Entity が1つの前提なので、複数人を表示できるようにする。
