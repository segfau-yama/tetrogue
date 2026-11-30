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
| `adapter_bevy/core` | CUI / GUI で共有する具象。Component にはしない | `tetris_core`、`rand` |
| `adapter_bevy/cui_new` | 今の CUI。`main.rs` が使う。core の型を包んで Component にし、入力・出力・進行を加える | `tetris_core`、`adapter_bevy/core`、Bevy、`serde`、`toml` |
| `adapter_bevy/cui_old` | 古いルール(壁蹴りも自動移動もない)の CUI。比較用に残していて、`main.rs` からは使わず、編集しない。構成は `cui_new` と同じ | `tetris_core`、`adapter_bevy/core`、Bevy、`serde`、`toml` |

依存の向きは `adapter_bevy/cui_new` → `adapter_bevy/core` → `tetris_core` とし、逆向きには参照しない。`cui_new` から `tetris_core` を直接使うのはよい。`cui_old` も同じ向きで依存し、`cui_new` とは互いに参照しない。

ほかのエンジンに対応するときは、`adapter_piston` のように `adapter_<エンジン名>` を追加する。

```text
tetrogue/src/
├─ main.rs
├─ tetris_core/
│  ├─ models/
│  │  ├─ mino.rs          MinoService
│  │  └─ board.rs         BoardService
│  └─ services/
│     ├─ placement.rs     PlacementService
│     ├─ spawn.rs         SpawnService
│     ├─ hold.rs          HoldService
│     └─ rotation.rs      RotationService
└─ adapter_bevy/
   ├─ core/
   │  ├─ models/          Mino, Board, Next, Hold
   │  ├─ services/        BevyPlacementService、BevySpawnService、BevyHoldService、BevyNormalRotationService、BevySuperRotationService(SRS)
   │  └─ tests/
   ├─ cui_new/
   │  ├─ plugin.rs        CuiPlugin(設定の登録と、`CuiSet` による system の実行順)
   │  ├─ config/          board.toml, control.toml, handling.toml と、その読み込み
   │  ├─ models/          CuiMino, CuiBoard, CuiShift, CuiRotationRule など
   │  ├─ services/        CuiServices、CuiRotationService、finish_turn
   │  ├─ systems/
   │  │  ├─ input.rs      キー入力(左右の自動移動を含む)
   │  │  ├─ processor.rs  ゲームの進行(ソフトドロップを含む)
   │  │  ├─ output.rs     画面表示
   │  │  └─ setup.rs      起動時の初期化
   │  └─ tests/
   └─ cui_old/            古いルールの CUI。比較用。構成は cui_new と同じ
```

`mod.rs` は省略している。

## 3. 設計のルール

### 置き場所

- **1つのモデルで完結する動き**は、`tetris_core/models` のトレイトに置く(例: ミノの移動、ライン消去)。
- **複数のモデルが関わる処理**は、`tetris_core/services` のトレイトに置く。Next や Hold のように、状態の違うミノ同士が関わる処理も含む。
- **固有の動きがないモデル**(Next / Hold)には、モデルのトレイトを作らない。型はアダプタで定義し、services の関連型に指定する。
- **Bevy の system**は、画面ごとの `systems/` に置く。`services/` には、トレイトの実装と、複数の service をまとめた関数(`finish_turn`)だけを置く。
- **struct・列挙型・実装**は、アダプタに置く。値を作る関数(例: `Board::new`)や、値を求めるメソッド(例: `Mino::cells`)は、アダプタの型に直接実装する。

### トレイト

- トレイトには宣言だけを書き、既定メソッドで実装しない。
- **models のトレイト:** 状態を変えるメソッドは、`self` だけを受け取って `Self` を返す。引数で動作を切り替えず、操作ごとにメソッドを分ける。関連型は使わない。
- **services のトレイト:** 使うモデルを関連型(`type`)で宣言し、モデルごとに引数で受け取る。`self` は受け取らない。
  - 変更するモデルは値で受け取り、変更後の値を返す。複数あるときはタプルで返す。
  - 読むだけのモデルは参照で受け取る。
- どちらのトレイトでも、元の値は書き換えない。
- services のトレイト同士は継承させず、使う側で `T: PlacementService + SpawnService + HoldService` のように組み合わせる。
- 各トレイトの関連型は独立している。ジェネリックな処理で `Board` などの型を揃える必要があれば、使う側の `where` 句で指定する。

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

### MinoService

| メソッド | 動作 |
| --- | --- |
| `shift_left` / `shift_right` | 左右に1マス移動する |
| `rotate_cw` / `rotate_ccw` / `rotate_half` | 時計回り / 反時計回りに90度、または180度回転する |
| `soft_drop` | 1マス下げる |

衝突判定と壁蹴りは含まない。呼び出し側は、動かした後のミノを `PlacementService::is_valid` で確かめ、置けなければ元のミノを使う。盤面を見て回転するときは、`RotationService` を使う。

### BoardService

| メソッド | 動作 |
| --- | --- |
| `clear_lines` | 揃った行を消して詰める |

### services

| トレイト | メソッド | 変更して返すモデル | 動作 |
| --- | --- | --- | --- |
| `PlacementService` | `is_valid` | なし(`bool` を返す) | ミノが盤面内に収まり、固定済みブロックと重ならないかを返す |
| | `lock` | Board | ミノを盤面に固定する |
| | `hard_drop` | Mino | ミノを着地するまで落とす。盤面には固定しない |
| `SpawnService` | `fill_next` | Next | 7種を1つずつ、ランダムな順番で Next の末尾に追加する |
| | `spawn` | Next、Mino | Next の先頭のミノを出現位置に出す |
| `RotationService` | `rotate_cw` / `rotate_ccw` | Mino | 時計回り / 反時計回りに90度回転する。壁蹴りをするかは実装による。回転できなければ、受け取ったミノをそのまま返す |
| | `rotate_half` | Mino | 180度回転する。回転できなければ、受け取ったミノをそのまま返す |
| `HoldService` | `hold` | Hold、Next、Mino | 操作中のミノをホールドし、代わりのミノを出す。ホールド枠が空なら Next から出す。使用済みなら何も変えない |
| | `unlock_hold` | Hold | 再びホールドできるようにする。ミノを固定した後に呼ぶ |

呼び出し側は、次の条件を守る。

- `lock` は、`is_valid` が真のときだけ呼ぶ。
- `spawn` は、Next が空でないときだけ呼ぶ。
- `hold` は、ホールド枠と Next がどちらも空のときには呼ばない。

## 5. 共有する具象(`adapter_bevy/core`)

### models

| 型 | 内容 |
| --- | --- |
| `Mino` | `kind: MinoKind`、`index: Index`、`direction: Direction` |
| `Index` | 盤面上の座標。`i` は行(下が正)、`j` は列(右が正)。盤面の外も表せるように `i32` にする |
| `Board` | マスの並び `cells`、幅 `width`、隠し行の数 `hidden_rows` |
| `Cell` | `Empty`、`Mino(MinoKind)` |
| `Next` | `Vec<MinoKind>`。先頭が次に出る |
| `Hold` | ホールド中の種類 `kind` と、使用済みかを表す `used` |

どの型も `Component` を derive しない。画面ごとに包んだ型を Component にする。

Next は、ミノ1つごとに Entity を作らず、複数の `MinoKind` を1つにまとめて持つ。ホールド中のミノも、`Hold` に種類だけを持たせる。

### ミノの形

- `Mino::cells` は、`kind`・`direction`・`index` から、ミノが占める4マスの座標を求める。
- `MinoKind::shape` は、北向きの形を 0 と 1 の行列で返す。1 がブロックのあるマスを表す。
- 行列の大きさは、I が 4x4、それ以外は 3x3。`Mino::index` は、行列の左上を指す。
- O は、向きが変わっても占めるマスが変わらない。

### 盤面

- 行 0 が上端で、上から `hidden_rows` 行は画面に表示しない。
- 空の盤面は `Board::new` で作る。
- マスを読み書きするメソッドは作らない。`is_valid` や `lock` など、必要な処理の中で `cells` を直接使う。
- `cells` を作り直すときは、すべての行の長さを `width` に揃える。
- `lock` は、盤面の外にはみ出したマスを書き込まない。panic もしないので、呼ぶ前に `is_valid` で確かめる。
- 盤面には固定済みのブロックだけを書き込む。操作中のミノは書き込まない。

### services

トレイトごとに、状態を持たない型を、それぞれのファイルで実装する。

| 型 | ファイル | 実装するトレイト |
| --- | --- | --- |
| `BevyPlacementService` | `placement.rs` | `PlacementService` |
| `BevySpawnService` | `spawn.rs` | `SpawnService` |
| `BevyHoldService` | `hold.rs` | `HoldService` |
| `BevyNormalRotationService` | `normal_rotation.rs` | `RotationService`(通常の回転) |
| `BevySuperRotationService` | `super_rotation.rs` | `RotationService`(SRS) |

置けるかどうかは、どの型も `BevyPlacementService::is_valid` で確かめる。どのトレイトにも `Board` などの関連型があり、`Self::Board` では曖昧になるので、実装には具体的な型名を書く。

- **ミノの補充:** `fill_next` は、`rand` の `choose_multiple` で、7種から7個を重複なしで選ぶ。選ばれる順番もランダムになる。
- **出現位置:** 北向きで出す。`i` は `hidden_rows - 1`、`j` は `(width - 行列の一辺) / 2` とする。隠し行が1行以上必要。
- **出現時の衝突:** `spawn` と `hold` は、出現位置が空いているかを確認しない。呼び出し側が `is_valid` で確かめる。
- **通常の回転:** `BevyNormalRotationService` が行う。壁蹴りはなく、3方向とも、その場で置けるときだけ回る。置けなければ、元のミノを返す。
- **回転(SRS):** `BevySuperRotationService` が `super_rotation.rs` に実装する。壁蹴りの表も、このファイルに置く。
  - `Direction` の North・East・South・West を、SRS の 0・R・2・L とする。
  - `rotate_cw` と `rotate_ccw` は、先にその場で回転し、J・L・S・T・Z 用と I 用の壁蹴りの表の候補を順に試して、最初に置けた位置を返す。どれも置けなければ、元のミノを返す。
  - O は壁蹴りをしない。
  - `rotate_half` は、SRS に表がないので、`BevyNormalRotationService::rotate_half` を呼ぶ。
- **ハードドロップ:** 1マスずつ `is_valid` で確かめながら下げる。`LockDown` の有無では判定しない。`Commands` による Component の付与はすぐに反映されず、同じ system 内のループでは着地を検知できないため。

## 6. CUI(`adapter_bevy/cui_new`)

キーは Bevy のウィンドウで受け取り、画面はターミナルに表示する。ウィンドウには何も描画しない。

`adapter_bevy/cui_old` は、古いルール(壁蹴りも自動移動もない)の CUI で、比較用に残している。`main.rs` からは使わず、編集しない。

### models

| 型 | 内容 | 文字での表示 |
| --- | --- | --- |
| `CuiMino` | `Mino` を包む Component。`#[require]` で、空の `CuiHold`、初期状態の `CuiShift`・`CuiSoftDrop` も付く | なし(盤面に重ねて表示する) |
| `CuiBoard` | `Board` を包む Component | 隠し行を除いた盤面 |
| `CuiNext` | `Next` を包む Component | `preview` で、先頭から指定した数を `I O T` のように表示 |
| `CuiHold` | `Hold` を包む Component | 種類の1文字。空なら `-` |
| `CuiGravity` | 自動落下のタイマー(Component) | なし |
| `CuiShift` | 左右の自動移動(DAS・ARR・DCD)の状態(Component)。Bevy に依存せず、経過時間と `ShiftKeys`(左右キーの状態)から「動かす回数」を返す。`cut` で DCD を始める | なし |
| `CuiLockDown` | 接地後の猶予(Extended Placement)の状態(Component)。Bevy に依存せず、ロックタイマー、残りの回数、最も低い行を持つ。`moved`(移動・回転)、`fell`(落下)、`tick`(時間の経過と固定の判定)、`renew`(次のミノ)で状態を変える | なし |
| `CuiSoftDrop` | ソフトドロップのキーが押されているか(Component。`bool` を包む。初期値は false) | なし |
| `CuiRotationRule` | 有効な回転のルール(Component)。`Normal`(壁蹴りなし)か `Super`(SRS)。どちらか1つだけが有効で、値を書き換えて切り替える。初期値は `board.toml` の `rotation_rule` で決める | なし |
| `CuiGameOver` | ゲームオーバーを表すマーカー(Component) | なし |
| `CuiMinoKind` / `CuiCell` | `MinoKind` / `Cell` を包む表示用の型 | 種類の1文字 / 空のマスは `.` |

### services

- `CuiServices` は、`PlacementService`・`SpawnService`・`HoldService` を Cui の型で実装する。処理は core の `BevyPlacementService`・`BevySpawnService`・`BevyHoldService` に任せ、ルールを実装し直さない。`CuiMino` と `CuiBoard` も同じように、core の型に処理を任せる。
- `CuiRotationService<S>` は、`RotationService<Board = Board, Mino = Mino>` を実装する core の型 `S` を、Cui の型で使えるようにする。
- `RotationRuleService` は、core の回転の型と `CuiRotationRule` の値(`RULE`)を対応させる。`BevyNormalRotationService` は `Normal`、`BevySuperRotationService` は `Super`。
- `finish_turn` は、固定、ライン消去、ホールドの解除、次のミノの出現を続けて行う。自動落下での固定とハードドロップの両方で使う。
- `fall` は、自動落下の計算(先に着地まで落とす、タイマーの回数だけ落とす、接地後の猶予を進める、固定するかの判定)を行う。Bevy に依存しない。`gravity_system` が呼ぶ。

### systems

system は `systems/` に置き、models や services を呼び出す。ルールは system に書かない。

| system | 置き場所 | 動作 |
| --- | --- | --- |
| `setup_system` | `setup.rs` | 起動時に、1つの Entity に `CuiBoard`、`CuiMino`、`CuiNext`、`CuiGravity`、`CuiLockDown`、`CuiRotationRule`(設定の値)を付ける。`CuiHold`、`CuiShift`、`CuiSoftDrop` は、`CuiMino` の `#[require]` で初期値のまま付く |
| `quit_input_system` | `input.rs` | 終了キーでアプリを終了する。ゲームオーバー後も使える |
| `shift_system` | `input.rs` | 左右キーに応じて、ミノを左右に動かす(DAS・ARR・DCD)。ミノを動かす前にホールドキーが押されていれば、動かさない。ミノは1マスずつ `is_valid` を確かめて動かす。ミノが動いたときは、`CuiLockDown::moved` を呼ぶ |
| `hold_system` | `input.rs` | 実行条件 `hold_pressed`(ホールドキーがこの更新で押された)のときだけ、`CuiServices::hold` を呼ぶ。ホールドが行われたときだけ、書き戻して `CuiShift::cut` を呼ぶ |
| `rotate_system<S>` | `input.rs` | `CuiRotationRule` が `S::RULE` の Entity だけを、`CuiRotationService<S>` で回す。反時計回り、時計回り、180度回転の順に、押された操作だけを行う。置けるかは確かめない。ミノが変わったときは、`CuiLockDown::moved` を呼ぶ |
| `hard_drop_system` | `input.rs` | 実行条件 `hard_drop_pressed`(ハードドロップキーがこの更新で押された)のときだけ、落として `finish_turn` を呼び、`CuiShift::cut` を呼ぶ |
| `soft_drop_system` | `input.rs` | ソフトドロップのキーが押されているかを、`CuiSoftDrop` に書く |
| `gravity_system` | `processor.rs` | 一定時間ごとに落とす。`CuiSoftDrop` が真の間は、間隔が短くなる。落とせなければ、その更新の残りは落とさない。落としたあとに接地していれば、実時間でロックタイマーを進め、満了したら `finish_turn` を呼び、`CuiShift::cut` を呼ぶ(書き戻しは、`hold_system`・`hard_drop_system` と同じ `turn.rs` の関数。`CuiLockDown` も新しく始める) |
| `game_over_system` | `processor.rs` | 操作中のミノを置けなければ、`CuiGameOver` を付ける。それ以降は、入力も自動落下も止まる |
| `refill_system` | `processor.rs` | Next が7個未満なら、1巡分を補充する |
| `output_system` | `output.rs` | 表示する内容が変わったときだけ、画面全体を表示し直す。表示する文字列は `screen` で作る |

`quit_input_system` 以外は、`CuiPlugin` で次の順に実行する。

```text
game_over → shift → hold → [rotate<Normal> → rotate<Super> → hard_drop] → game_over → soft_drop → gravity → game_over → refill → output
```

`[...]` は、順番を保った1つのグループで、`hold_not_pressed`(ホールドキーがこの更新で押されていない)を実行条件にする。`hold` は `hold_pressed`、`hard_drop` は `hard_drop_pressed` も実行条件にする(`hard_drop` は `hold_not_pressed` と両方を満たしたときだけ実行する)。条件を満たさない system は飛ばし、順番は変わらない。

この順番は、`plugin.rs` の `CuiSet`(SystemSet)で宣言する。`configure_sets` で `SpawnCheck → Operate → OperateCheck → Fall → FallCheck → Refill → Output` を `.chain()` し、system を `.in_set` で振り分ける。

| `CuiSet` | system |
| --- | --- |
| `SpawnCheck` | `game_over` |
| `Operate` | `shift → hold → [rotate<Normal> → rotate<Super> → hard_drop]` |
| `OperateCheck` | `game_over` |
| `Fall` | `soft_drop → gravity` |
| `FallCheck` | `game_over` |
| `Refill` | `refill` |
| `Output` | `output` |

- **ゲームオーバー判定:** 置けないミノを動かさないように、ミノが出る可能性のある system の直後に必ず行う。順番を指定した system の間では、`Commands` で付けた `CuiGameOver` が次の system までに反映される。
- **Next の補充:** 1フレームにミノが出るのは、入力(ホールドかハードドロップ)と自動落下の最大2回なので、毎フレーム7個以上にしておけば空にならない。1フレームにミノが出る回数を増やすときは、補充の条件も見直す。
- **書き戻し:** 必ず `set_if_neq` を使う。`output_system` は、変更された Component があるときだけ表示するため。

### 入力

- ホールドキーを押したフレームでは、ほかの操作をしない。
- 左右移動以外(回転、ホールド、ハードドロップ)は、キーを押した瞬間に1回だけ行う。長押しでは繰り返さない。
- `hold_system`、`rotate_system`、`hard_drop_system` の順に処理する。`hold_system` には `hold_pressed`、ハードドロップには `hard_drop_pressed` を付ける。回転とハードドロップには `hold_not_pressed` も付けるので、ホールドを押したフレームは、ホールドだけを行う。
- 回転は、`CuiRotationRule` が `S::RULE` の Entity を、`CuiRotationService<S>` で回す。`rotate_system` は、置けるかの確認をしない。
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
- `sdf = 0` のときは、押している間は着地するまで一気に落ちる(固定はしない)。固定は、ロックタイマーが満了したときに行う。
- 1回の更新で複数マス落ちることがある。落とせなくなったら、その更新の残りの落下は処理しない。固定は、ロックタイマーが満了したときに行う(下の「ロックダウン」)。
- ロックタイマーは実時間で進むので、`sdf` を大きくしても、接地後の猶予は変わらない。

#### ロックダウン

接地後の猶予は、Tetris Guideline の Extended Placement で、`CuiLockDown` が状態を持つ。

- 接地(1マス下げた位置が置けない)すると、ロックタイマーが始まる。`lock_delay_ms` が過ぎたら固定する。
- 接地中に、プレイヤーの移動・回転が成功して、動いたあとも接地していれば、タイマーを 0 に戻し、残りの回数を1減らす。残りが 0 なら戻さない(`lock_reset_limit` が上限)。
- 動いたあとに接地していなければ、タイマーを止める(回数は減らさない)。接地していなかったミノが動いて接地したときは、タイマーを 0 から始める(回数は減らさない)。
- ミノが、これまでに到達した最も低い行より下に落ちたとき(重力・ソフトドロップ)は、残りの回数を上限に戻す。回転の壁蹴りで上がっても、最も低い行は変わらない。
- ハードドロップは、猶予なしで固定する。
- 次のミノが出たとき(ホールドも含む)は、`renew` で新しく始める。
- `cui_old` には猶予がない。

### 設定

`board.toml`、`control.toml`、`handling.toml` の内容は、ビルド時に埋め込む。変更したら再ビルドする。`control.toml` のキーは、`bevy::input::keyboard::KeyCode` の名前で書く。

`board.toml`(`BoardConfig`)の `rotation_rule` は、回転のルールの初期値で、`Normal`(壁蹴りなし)か `Super`(SRS)を書く。初期値は `Normal`。`setup_system` が、この値を `CuiRotationRule` として Entity に付ける。

`board.toml` の接地後の猶予の項目。

| 項目 | 初期値 | 内容 |
| --- | --- | --- |
| `lock_delay_ms` | 500 | 接地してから固定するまでの時間(ミリ秒、60000以下)。0 なら猶予なし |
| `lock_reset_limit` | 15 | 接地中に、移動や回転でタイマーを戻せる回数。0 なら戻せない |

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
- テストは実装ファイルに書かず、`core/tests/` か `cui_new/tests/` に書く。新しいファイルは `tests/mod.rs` に追加する。
- `tests/` は、`core/mod.rs` と `cui_new/mod.rs` の `#[cfg(test)] mod tests;` から読み込む。このクレートはバイナリだけなので、Cargo の統合テスト(`tetrogue/tests/`)からは内部のモジュールを参照できない。
- `core/tests/super_rotation.rs` には SRS の壁蹴りのテストを、`core/tests/normal_rotation.rs` には通常の回転のテストを書く。
- `cui_new/tests/` には、config、models、services、input(shift・quit・soft_drop)、lock_down、hold、rotate、hard_drop、processor、output、setup、shift、plugin(プラグイン全体の流れと実行条件)のテストを書く。複数のテストファイルで使うヘルパーだけを `fixtures.rs` に置く。
- `cui_old/tests/` は、編集せずに残す。`cargo test` で実行される。
- models と services は、Bevy の `World` を使わずにテストする。
- system は、ウィンドウを開かず、`World` と `Schedule` でテストする。

## 8. 今後の実装

以下は、まだ実装していない要件。実装するときに設計し、この文書に追記する。

- **GUI:** core の型を包み、CUI と同じようにゲームの状態を変更せずに表示する。
- **services の委譲を減らす(GUI を作るときに再検討する):** `CuiServices` の `placement.rs`・`spawn.rs`・`hold.rs` は、`BevyPlacementService`・`BevySpawnService`・`BevyHoldService` への委譲だけを書いていて、GUI にも同じ委譲が必要になる。回転の委譲は、`CuiRotationService<S>` の1つで済む。GUI が同じ委譲になるか、別の型や処理が必要かを確かめてから決める。
  - サブトレイトのデフォルトメソッドでは、`tetris_core` のトレイトの必須メソッドを実装できない。
  - 実現できる方法は、型の対応だけを宣言するトレイト(例: `BevyTypes`)を作り、`impl<T: BevyTypes + …> HoldService for T` の一括実装(blanket impl)に共通実装を置くこと。包む型ごとに `Borrow` と `From`(core の型への変換)が必要になる。コンパイルとテストが通ることは確認済み。
  - 一括実装にすると、同じトレイトを個別の型に直接実装できなくなる。
- **対戦:** プレイヤーごとに Entity を分ける。お邪魔ラインの追加と、攻撃を溜める `AttackQueue` は、対戦機能を作るときに追加する。`output_system` は Entity が1つの前提なので、複数人を表示できるようにする。
