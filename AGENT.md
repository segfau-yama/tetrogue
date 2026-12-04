# テトリス 設計書

## 1. 目的

保守性の高いテトリスを実装する。

- 最初に **1人用テトリス** を完成させる。対戦、アイテム、GUI、ネットワーク同期は後から追加する。
- 最初の実装先は Bevy とする。Piston など、ほかのゲームエンジンでも同じ契約(トレイト)を実装できるようにする。
- 汎用性とわかりやすさを優先する。そのために、エンジンごとにルールを実装し直すことは許容する。
- 最終的には、**ローグライクテトリス**(tetrogue)を作る。古典的なルールから始め、レリックとカードでルールと強化を手に入れて敵と戦う。仕様は9章。

## 2. 全体構成

| 層 | 役割 | 依存してよいもの |
| --- | --- | --- |
| `tetris_core` | ルールの契約(トレイト)だけを定義する。型も実装も持たない | Rust の標準ライブラリだけ |
| `classic/core` | CUI / GUI で共有する具象と、共通の進行。`Mino`・`Board`・`ScoreBoard` は、そのまま Bevy の Component として使える(`#[derive(Component)]`)。共通の Component(`Shift`・`SoftDrop`・`Gravity`・`GameOver`)、設定、固定を知らせるメッセージ、入力と進行の system、それらを登録する `Plugin` を持つ。描画やエンジン固有の見た目は持たない | `tetris_core`、`rand`、`num-complex`、`serde`、`toml`、Bevy(ECS の `Component`・`Resource`・system・メッセージ、入力、時間。ウィンドウや描画には依存しない) |
| `classic/cui_new` | 今の CUI。`main.rs` が使う。`core::Plugin` に、見た目(`Display`)と画面の出力を加える薄い層 | `tetris_core`、`classic/core`、Bevy |
| `classic/gui` | Bevy のウィンドウに描画する GUI。`main.rs` が `gui` 引数で使う。`core::Plugin` に、カメラ、見た目(`Display`)、盤面とミノの持続する Entity(world の `Sprite`)、HUD(Bevy UI)、ゴースト、演出(フラッシュ、ライン消去、粒子、残像、画面の揺れ、結果の文字)を加える層。ブロック画像・枠とグリッド・統計とレベルの表示を含む | `tetris_core`、`classic/core`、Bevy(描画と UI を含む)、`num-complex` |
| `classic/cui_old` | 古いルール(壁蹴りも自動移動もない)の CUI。比較用に残していて、`main.rs` からは使わず、編集しない。構成は `cui_new` と同じ | `tetris_core`、`classic/core`、Bevy、`serde`、`toml` |

依存の向きは `classic/cui_new` → `classic/core` → `tetris_core` とし、逆向きには参照しない。`cui_new` から `tetris_core` を直接使うのはよい。`cui_old` も同じ向きで依存し、`cui_new` とは互いに参照しない。

Cargo のワークスペースで、3つのクレートに分ける。

```text
Cargo.toml                 [workspace](members = crates/tetris_core, crates/classic, tetrogue。resolver = "3")と [workspace.dependencies]
Cargo.lock                 ワークスペースで1つ
rust-toolchain.toml
crates/
├─ tetris_core/            ルールの契約。依存なし(std のみ)
│  └─ src/
│     ├─ lib.rs
│     ├─ models/
│     │  ├─ mino.rs          MinoModel
│     │  ├─ board.rs         BoardModel
│     │  └─ score_board.rs   ScoreBoardModel
│     └─ services/
│        ├─ collision.rs     CollisionService
│        ├─ placement.rs     PlacementService
│        ├─ rotation.rs      RotationService
│        ├─ spawn.rs         SpawnService(`supply`、`fill_next`、`next`)
│        ├─ hold.rs          HoldService
│        ├─ spin.rs          SpinService
│        └─ game_over.rs     GameOverService
├─ classic/                参照用。従来のテトリス。`cargo run -p classic` で起動する
│  ├─ Cargo.toml           依存: tetris_core、bevy、num-complex、rand、serde、toml
│  ├─ assets/gui/block.png
│  ├─ src/                 lib.rs(公開)、main.rs(`gui` 引数で GUI)、core、cui_new、gui、cui_old(下図)
│  └─ tests/               統合テスト(下図)
tetrogue/                  新しいゲーム本体。依存: tetris_core、bevy。`classic` には依存しない
├─ Cargo.toml
├─ src/
│  ├─ lib.rs               `pub mod game;`
│  ├─ main.rs              仮の main(段階3で game の Plugin を起動する)
│  └─ game/                9章
└─ tests/                  段階2から
```

`crates/classic/src/` の構成。

```text
├─ core/
│  ├─ models/          Mino, Board, ScoreBoard
│  ├─ services/        BevyCollisionService、BevyPlacementService、BevySuperRotationService(SRS)、BevyNormalRotationService、BevySpawnService、BevyHoldService、BevySpinService、BevyGameOverService
│  ├─ components/      プレイヤーの Entity に付ける共通の Component。Shift(Side、ShiftKeys、ShiftMove を含む)、SoftDrop、Gravity、GameOver
│  ├─ config/          設定(Resource)。BoardConfig、ControlConfig、HandlingConfig と、board.toml、control.toml、handling.toml
│  ├─ events/          固定を知らせるメッセージ。Locked(LockResult を含む)
│  ├─ systems/
│  │  ├─ input.rs      キー入力(左右の自動移動、ホールド、回転、ハードドロップ、ソフトドロップ、終了)と、その実行条件
│  │  ├─ processor.rs  ゲームの進行(重力、固定、ゲームオーバー判定、Next の補充)
│  │  └─ setup.rs      起動時の初期化(プレイヤーの Entity と、`Mino` だけのミノの Entity)
│  ├─ plugin.rs        Plugin(設定とメッセージの登録、setup、system の実行順 `Set`)
│  └─ (テストは、クレートの `tests/core/` に置く)
├─ cui_new/
│  ├─ plugin.rs        Plugin(`core::Plugin` に、更新間隔、`display_system`、`output_system` を加える)
│  ├─ systems/         (`components/` と `services/` はない。system が core の `Bevy*Service` を直接呼ぶ)
│  │  └─ output.rs     `Display`(見た目の Component と `From` の実装)、`display_system`(`Mino` が追加された Entity に `Display` を付ける)、画面表示
│  └─ tests/           output(Display、display_system、画面表示)、Plugin(`Display` が付くこと)
├─ gui/
│  ├─ plugin.rs        Plugin(`core::Plugin` に、起動時の作成と、`Set::Sync`・`Set::Effect`・`Set::Animate` の system を加える)と、`gui::Set`
│  ├─ style.rs         寸法・位置・色・演出の時間と強さの定数(調整はここ)と、`Index` から world 座標を求める式
│  ├─ components/      描画の Entity に付ける Component(system は置かない)。見た目 `Display`、盤面 `Field`・`Cell`、HUD `StatText`(と `Stat`)・`ResultLog`・`GameOverCover`、統計 `Stats`、`Look`、`Ghost`、画像のハンドル `Textures`(Resource)、動きの汎用 `Smooth`・`Lifetime`・`Fade`・`Scale`・`Velocity`・`Trauma`
│  ├─ systems/         system だけを置く
│  │  ├─ setup.rs      起動時の組み立て。作るものごとの Startup system(`textures_setup_system`・`camera_setup_system`・`field_setup_system`・`panel_setup_system`・`hud_setup_system`・`stats_setup_system`・`ghost_setup_system`)
│  │  ├─ output.rs     描画の同期(毎フレーム、`Changed` などで必要なものだけ)。`board_system`・`spawn_system`・`mino_system`・`score_system`・`stats_text_system`・`game_over_system`・`ui_scale_system`
│  │  ├─ stats.rs      `stats_system`(`Locked` と `Time` から `Stats` を数える。ゲームオーバー後は時間を止める)
│  │  ├─ effects.rs    演出。`Locked` と `Smooth` の変化から、一時的な Entity を作る(`flash_system`・`line_system`・`particle_system`・`shake_system`・`result_system`・`trail_system`)。ゴースト(`ghost_system`)は、持続する Entity を更新する。ミノの表示名 `name`
│  │  └─ animation.rs  汎用の Component を動かす(`smooth_system`・`velocity_system`・`scale_system`・`fade_system`・`lifetime_system`・`trauma_system`)
│  └─ tests/           output(`Display`、起動時の Entity、セル、ミノの目標位置と見た目、得点、ゲームオーバー、`UiScale`)、animation(各 Component と system)、effects(ゴースト、各演出の生成、揺れ、結果の文字、表示名)、plugin(起動直後の Entity、持続、演出の生成と消滅)
└─ cui_old/            古いルールの CUI。比較用。構成は cui_new と同じ。旧 core と旧トレイトの写しを `legacy/` に持つ
```

```text
crates/classic/tests/
├─ main.rs             統合テストの入口(`mod core;` など)
├─ fixtures.rs         複数のテストで使う、モデル用のヘルパー
├─ game_fixtures.rs    system と Plugin のテストで使う、盤面・ミノ・World のヘルパー
└─ core/               `src/core/` と同じ構成
   ├─ models/          mino.rs, board.rs, score_board.rs
   ├─ services/        collision.rs, placement.rs, rotation.rs, spawn.rs, hold.rs, spin.rs, game_over.rs
   ├─ components/      shift.rs
   ├─ config/          board.rs, control.rs, handling.rs
   ├─ events/          locked.rs
   ├─ systems/         input.rs, processor.rs, setup.rs
   └─ plugin.rs        プラグイン全体の流れと実行条件
```

`mod.rs` は省略している。

## 3. 設計のルール

### 置き場所

- **1つのモデルで完結する動き**は、`tetris_core/models` のトレイトに置く(例: ミノの移動、ライン消去、得点の加算)。
- **複数のモデルが関わる処理**は、`tetris_core/services` のトレイトに置く(例: 衝突判定、ホールド、スピンの判定)。
- **Next / Hold** は、専用の型を作らない。ミノを状態(next / move / hold)で分け、ミノの配列で持つ。`SpawnService` と `HoldService` が配列を受け取って返す。
- **Bevy の system**は、CUI と GUI で同じものを `core/systems/` に置き、`core::Plugin` が登録する。画面ごとの `systems/` には、その画面だけの system(`Display` を付ける、出力する、描画する)を置く。画面ごとの `services/` は置かない(固定の流れなどは、system の中で core の `Bevy*Service` を順に呼んで書く)。
- **共通の Component・設定・メッセージ**は、`core/components/`・`core/config/`・`core/events/` に置く(設定は Resource なので Component とは分ける)。見た目(`Display` など)は、画面側に置く。
- **struct・列挙型・実装**は、アダプタに置く。ただし、独自のメソッドは増やさない。処理はトレイトのメソッドの中に書く。型に直接実装するのは、値を作るコンストラクタ(`Mino::new`、`Board::new`)、読み取り用のアクセサ、座標を求める `Mino::cells` に限る。例外として、関心事のフォルダ(`mino/` など)の Component・Resource が持つ、入力などの純粋な状態遷移(例: `Shift` の DAS・ARR の `tick`・`cut`)は、その Component のメソッドにしてよい。
- **フィールドは隠す。** core の型(`Mino`・`Board`・`ScoreBoard`)のフィールドは、完全に非公開(修飾なしの private)にする。`pub(in ...)`・`pub(crate)`・`pub(super)` などの制限付き公開は使わない。services も、外(cui・gui・テスト)と同じく、フィールドに触れない。
  - 読み取りは、アクセサ(`kind()`・`rows()`・`score()` など)を使う。
  - 状態の変更は、トレイトのメソッドを使う。トレイトにない変更(位置だけ動かす、盤面に固定する、得点板に消去を記録するなど)は、公開コンストラクタ(`Mino::new`、`Board::from_rows`、`ScoreBoard::new`)で新しい値を作る。`Board::from_rows` は、矩形でない入力や、行数を超える隠し行を拒否する。
  - 出現位置のような、複数のサービスで使う値は、モデルの独自メソッドにせず、種類ごとのデータとして `MinoKind` に置く(`spawn_index()`)。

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
- 重ねられる強化は、値を持つ Component を、持ち物の数から作る(段階5b-2のレリックの重ね: ロックダウンの回数、Next の表示数)。ミノの追加はまだ実装していない。必要になったときに作る。
- ルールの Component の持ち主は、1つに決める。レリックが持ち主の値(`RotationRule`・`SpawnRule`・`HoldEnabled`・`GhostVisible`・`MinoColors`・`LockDown`・`NextVisible`)は、戦闘の開始時にレリックが基準値から作り直す。カード・デバフが修正する Component は、毎戦闘、修正の前に基準値から作り直されていること(9章「ルールの表し方」)。
- `cui_new` の回転は、現在は常に SRS(`BevySuperRotationService`)で、切り替える仕組みはない。回転のルールを切り替えるときは、上の方針(enum の Component を書き換える)で設計する。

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
| | `clear` | ライン消去した盤面と、消去ライン数・スピン(`Option<&Self::Mino>`)・パーフェクトクリアを記録して `add_clear` で更新した得点板を返す |
| `RotationService` | `rotate_cw` / `rotate_ccw` / `rotate_half` | 回転後に接触しない位置を探したミノを返す。回転できなければ、受け取ったミノをそのまま返す。通常の回転(その場だけ)も SRS(壁蹴りの候補を順に試す)も、このトレイトを実装する |
| `SpawnService`(`type Minos`、`type Board`) | `seven_bag` | 7種のミノを、シャッフルして next 状態の配列で返す |
| | `fill_next` | next 状態のミノが表示数より少なければ、`seven_bag` で補充する |
| | `next(minos, board)` | move 状態のミノがなければ、next 状態でカウントが 0 のミノを、盤面から決めた出現位置(`spawn_index(board)`)で move 状態にする |
| `HoldService`(`type Minos`、`type Board`) | `hold(minos, board)` | hold 状態のミノが lock されていなければ、move 状態のミノを hold 状態にして lock する。hold 状態のミノがあれば、そのミノを、盤面から決めた出現位置で move 状態にする。lock されているときは、配列をそのまま返す |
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

## 5. 共有する具象(`classic/core`)

### models

| 型 | 内容 |
| --- | --- |
| `Mino` | `kind: MinoKind`、`index: Index`、`direction: Direction`、`state: MinoState`(フィールドは非公開)。`MinoModel` を実装する。公開するのは、`Mino::new(kind, index, direction, state)`、`kind()`・`index()`・`direction()`・`state()`、`cells()`(ミノが占める座標) |
| `MinoState` | `Next { count }`(待ち行列。`count` は順番、0 が次)、`Move { count, timer, last_rotation }`(操作中。`count` はロックダウン確定までの残り機会で、`LOCK_DOWN_COUNT`=16 から始まり、やり直せる回数は `count - 1`。`timer` は接地中のカウント。`last_rotation` は、直前の操作が回転だったときの回転前の向き)、`Hold { locked }`(ホールド中。`locked` が真ならホールドできない) |
| `Index` | 盤面上の座標。`i` は行(下が正)、`j` は列(右が正)。盤面の外も表せるように `i32` にする |
| `Board` | セルの並び、幅、隠し行の数(フィールドは非公開)。`BoardModel` を実装する。公開するのは、`Board::new(width, visible_rows, hidden_rows)`、`Board::from_rows(rows, hidden_rows)`(セルを指定して作る)、`rows()`・`width()`・`hidden_rows()` |
| `ScoreBoard` | `score`、`lines`、`combo`、`back_to_back`、`last_lines`、`spin`、`perfect_clear`(フィールドは非公開)。`ScoreBoardModel` を実装する。公開するのは、`ScoreBoard::new(...)`(7つの値を指定して作る)、`Default`、それぞれのアクセサ、`level()`(消去ライン数の合計から求める) |

`Complex` は、`num-complex` の `Complex<i32>` を使う。`Mino`・`Board`・`ScoreBoard` は `Component` を derive していて、画面側はそのまま Entity に付ける(包む型は作らない)。描画やエンジン固有の見た目(表示する文字や色)は、core に入れず、画面側の Component(cui_new の `Display`)に持たせる。core が Bevy に依存してよいのは、ECS(`Component`・`Resource`・system・`Message`・`SystemSet`・`Plugin`)、入力(`ButtonInput<KeyCode>`)、時間(`Time`)で、ウィンドウ・描画には依存しない。`tetris_core` は引き続き標準ライブラリだけ。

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
- **出現位置:** 北向きで出す。`i` は `SPAWN_ROW`(= 19。隠し行 20 行の盤面の、隠し行の最下段。形の行列の上端をここに合わせる)、`j` は幅 `SPAWN_BOARD_WIDTH`(10)の盤面の中央。`SpawnService::next` と `HoldService::hold` は盤面を引数で受け取るが、classic の実装は使わず(挙動は変えない)、出現位置は盤面の大きさに合わせず固定する。状態を移すとき(Next → Move、Hold → Move、Move → Hold)は、遷移先の初期値にする(Move は `count`=`LOCK_DOWN_COUNT`、`timer`=`LOCK_DOWN_TIME`、`last_rotation`=`None`。Hold は `locked`=真)。
- **ロックダウン:** 規則は第4節の `MinoModel`。`Move` の `count` は、ロックダウン確定までの残り機会(最大 `LOCK_DOWN_COUNT` = `LOCK_DOWN_RESETS`+1 = 16)。`LOCK_DOWN_RESETS`=15 回までやり直せ、16回目のやり直しで 0 になる。`timer` は接地中の 0.5 秒(`LOCK_DOWN_TIME`)のカウントで、adapter が接地中に毎フレーム `tick_lock_down` で進め、操作のたびに `reset_lock_down` で戻す。`count` が 0 のミノだけを、`lock` で固定できる。`hard_drop` は `lock_down` で 0 にする。接地の判定(1マス下げた位置が置けない)は adapter が行う。
- **回転:** `BevyNormalRotationService`(その場で置けるときだけ回す)と `BevySuperRotationService`(SRS の壁蹴りの候補を、表の順に試す)が、どちらも `RotationService` を実装する。どのメソッドも、回転後に接触しない位置を探し、回転できなければ受け取ったミノをそのまま返す。回転は `MinoModel::rotate_cw` / `rotate_ccw`(move 状態なら `last_rotation` に回転前の向きを記録する)で行う。SRS の表は、時計回りの4通りを `rotate_cw`、反時計回りの4通りを `rotate_ccw` の中に持つ。`rotate_half` は `MinoModel` の回転を2回呼ぶ。180度回転には表がないので、SRS でも壁蹴りをしない。
- **スピン:** `check_spin` は、`last_rotation` が記録されていて、ミノが左右・下・上のすべてに動けないときに真。T 以外のミノも、Mini の区別なしで、同じに扱う。
- **得点:** 点数にレベルを掛ける。消去の表は、1〜4 ライン(100・300・500・800)、スピン(400・800・1200・1600)。Back-to-Back(4 ライン消去と、1 ライン以上を消したスピンが続くとき)は 1.5 倍、コンボは 1 回につき 50 点、パーフェクトクリアは 800・1200・1800・2000(Back-to-Back の 4 ライン消去は 3200)。
- **落下間隔:** `fall_interval` は、ガイドラインの式 `(0.8 - (level - 1) * 0.007) ^ (level - 1)` 秒。レベルは 20 を上限とする。

## 6. 共通の進行(`classic/core`)と CUI(`classic/cui_new`)

キーは Bevy のウィンドウで受け取り、画面はターミナルに表示する。ウィンドウには何も描画しない。

進行と入力(Entity、Component、設定、入力、固定、実行順)は、`classic/core` の `Plugin` にあり、GUI も同じものを使う。`cui_new` の `Plugin` は、`core::Plugin` を追加したうえで、次のものだけを加える。

- `WinitSettings`(描画しない CUI の更新間隔。1秒に約60回)
- `display_system`(`Added<Mino>` の Entity に、種類の `Display` を付ける)と `output_system`(画面の出力)。この順に、`core::Set::Refill` のあとに実行する。

`core::Set`(`SpawnCheck → Operate → OperateCheck → Fall → Lock → FallCheck → Refill`)は公開していて、フロントエンドは、自分の system を `.after(core::Set::Refill)` などで並べる。`Plugin` と `Set` には、`Cui` や `Gui` の接頭辞を付けない(Bevy の `Plugin` と同名なので、`impl bevy::prelude::Plugin for Plugin` と完全修飾する)。以下の Entity、systems、入力、ロックダウン、設定は、`Display`・`display_system`・`output_system` を除いて、`classic/core` にある。

`classic/cui_old` は、古いルール(壁蹴りも自動移動もない)の CUI で、比較用に残している。`main.rs` からは使わず、編集しない。

### Entity と Component

1人分のゲームは、プレイヤーの Entity 1つと、ミノごとの Entity で表す。system は、プレイヤーの Entity を `Single` で、ミノを `Query<&mut Mino>` などで問い合わせる。

| Entity | Component | 内容 |
| --- | --- | --- |
| プレイヤー(1つ) | `Board` | core の盤面(10×40)。画面には、隠し行を除いて表示する |
| | `ScoreBoard` | core の得点板。固定・ハードドロップ・ソフトドロップの得点を貯めるだけで、画面には出さない |
| | `Gravity` | 自動落下のタイマー |
| | `Shift` | 左右の自動移動(DAS・ARR・DCD)の状態。Bevy に依存せず、経過時間と `ShiftKeys`(左右キーの状態)から「動かす回数」を返す。`cut` で DCD を始める |
| | `SoftDrop` | ソフトドロップのキーが押されているか(`bool` を包む。初期値は false) |
| | `GameOver` | ゲームオーバーになったときに付けるマーカー(付くまではない) |
| ミノごと(操作中が1つ、Next、Hold) | `Mino` | core のミノ。状態(`MinoState` の `Move`・`Next`・`Hold`)で役割が決まる。ロックダウンの `count`・`timer` は `Move` が持つ。core の system は、これだけを付けて作る |
| | `Display`(cui_new) | 画面での見た目。`display_system` が、`Mino` が追加された Entity に付ける。表示する1文字(`I`・`T` など)を持つ。`From<MinoKind>` と、盤面のセル(`Complex<i32>`: 空きは `.`、せり上がりは `#`、ミノは種類の文字)からの `From` がある |

- ミノの Entity は、種類が変わらないので、`Display` は一度付けたままにする。core の system(`setup_system`・`lock_system`・`refill_system`)は、`Mino` だけで Entity を作り、見た目は付けない。各フロントエンドが、`Added<Mino>` の Entity に自分の見た目を付ける system を持つ。Entity の数は、操作中のミノ + Next + Hold。固定したミノの Entity は消える。
- Next・Hold・操作中のミノを別々の Component にまとめ直さない。`SpawnService`・`HoldService` が受け取る `Vec<Mino>` は、`Query<&Mino>` を `.iter().copied().collect()` で集めて渡し、結果は、同じ順番の `Query<&mut Mino>` に `zip` して `set_if_neq` で書き戻す(`hold` と `next` と `unlock_hold` は同じ長さ、同じ順番で返す)。`fill_next` で増えた分だけ、新しい Entity(`Mino`)を `Commands` で作る。
- 画面に出す文字列は、`(&Mino, &Display)` を問い合わせて作る。Next は `count` の小さい順、Hold は hold 状態のミノ、操作中のミノは盤面に重ねる(盤面は書き換えない)。盤面のセルの文字は、`Display::from(セル)`。
- 回転は、常に SRS(`BevySuperRotationService`)。回転のルールを切り替える仕組みも、設定もない(`BevyNormalRotationService` は使わない)。
- 接地の判定は、system の中で `check_collide(&Mino::fall(mino), board)` と書く(`shift_system`・`rotate_system`・`gravity_system`・`lock_system`)。

### systems

system は、共通のものを `core/systems/`、CUI だけのものを `cui_new/systems/` に置き、core の `Bevy*Service` を直接呼ぶ。ルールは system に書かない。

| system | 置き場所 | 動作 |
| --- | --- | --- |
| `setup_system` | `setup.rs` | 起動時に、プレイヤーの Entity(`Board`、`ScoreBoard`、`Gravity`、`Shift`、`SoftDrop`)と、ミノの Entity(`fill_next` で1巡分を補充して、1個を `next` で出したもの。操作中が1つ、next が6つ)を作る |
| `quit_input_system` | `input.rs` | 終了キーでアプリを終了する。ゲームオーバー後も使える。GUI にも同じものがあるので、core に置く |
| `shift_system` | `input.rs` | 左右キーに応じて、ミノを左右に動かす(DAS・ARR・DCD)。ミノを動かす前にホールドキーが押されていれば、動かさない。ミノは1マスずつ `check_collide` を確かめて動かす。動く前に接地していて、ミノが動いたときは、`reset_lock_down` を呼ぶ |
| `hold_system` | `input.rs` | 実行条件 `hold_pressed` のときだけ、集めた配列に `BevyHoldService::hold` を呼ぶ。ホールドが行われたとき(配列が変わったとき)だけ、`BevySpawnService::next` で次のミノを出して書き戻し、`Shift::cut` を呼ぶ |
| `rotate_system` | `input.rs` | `BevySuperRotationService` で回す。反時計回り、時計回り、180度回転の順に、押された操作だけを行う。回る前に接地していて、ミノが変わったときは、`reset_lock_down` を呼ぶ |
| `hard_drop_system` | `input.rs` | 実行条件 `hard_drop_pressed` のときだけ、`BevyPlacementService::hard_drop`(落ちたセルごとに2点)で着地位置まで落とし、ロックダウンを確定させる(`count` が 0 になる)。固定は `lock_system` が行う |
| `soft_drop_system` | `input.rs` | ソフトドロップのキーが押されているかを、`SoftDrop` に書く |
| `gravity_system` | `processor.rs` | 一定時間ごとに落とす。`SoftDrop` が真の間は、間隔が短くなる。落とせなければ、その更新の残りは落とさない。落としたあとに接地していれば、実時間で `tick_lock_down` を呼ぶ。接地していなければ、タイマーを進めない。`SoftDrop` が真の間に落ちたセルごとに、`add_soft_drop` で1点を足す。固定はしない |
| `lock_system` | `processor.rs` | 固定の流れを持つ唯一の system。接地している操作中のミノで `lock` が `Some`(`count` が 0)のとき、`check_spin → lock → check_lock_out → clear → unlock_hold → fill_next → next` を、core のサービスを順に呼んで行う。ハードドロップ(`count` を 0 にしたミノ)と、自動落下(タイマーの満了、やり直しの使い切り)のどちらで確定したミノも、ここで固定する(2か所に同じ流れを書かない)。固定したミノの Entity は消し、`Shift::cut` を呼ぶ。ロックアウトなら `GameOver` を付ける。固定したときは、`Locked` を1つ出す(下の「固定のメッセージ」)。空中のミノは、`count` が 0 でも固定しない |
| `game_over_system` | `processor.rs` | 操作中のミノが `check_block_out` なら(ブロックアウト)、`GameOver` を付ける。それ以降は、入力も自動落下も止まる |
| `refill_system` | `processor.rs` | next 状態のミノが `NEXT_LEN`(7)個未満なら、`fill_next` で1巡分を補充する(足りない分の Entity を作る) |
| `display_system`(cui_new) | `output.rs` | `Added<Mino>` の Entity に、`Display::from(mino.kind())` を付ける |
| `output_system`(cui_new) | `output.rs` | 毎フレーム、`(&Mino, &Display)` と `Board` から画面の文字列を `screen` で作り、前に出力した文字列と違うときだけ、画面全体を表示し直す(`changed`)。接地中は、ロックダウンのタイマーで `Mino` が毎フレーム変わるが、画面は変わらない |

プレイヤーの Entity を `Single` で問い合わせる system は、`GameOver` が付いたら実行しない(`Without<GameOver>`)。

`quit_input_system` 以外は、`core::Plugin` が次の順に実行する(CUI は、最後に `display → output` を加える)。

```text
game_over → shift → hold → [rotate → hard_drop] → game_over → soft_drop → gravity → lock → game_over → refill → (cui_new: display → output)
```

`[...]` は、順番を保った1つのグループで、`hold_not_pressed`(ホールドキーがこの更新で押されていない)を実行条件にする。`hold` は `hold_pressed`、`hard_drop` は `hard_drop_pressed` も実行条件にする(`hard_drop` は `hold_not_pressed` と両方を満たしたときだけ実行する)。条件を満たさない system は飛ばし、順番は変わらない。

この順番は、`core/plugin.rs` の `Set`(SystemSet。公開)で宣言する。`configure_sets` で `SpawnCheck → Operate → OperateCheck → Fall → Lock → FallCheck → Refill` を `.chain()` し、system を `.in_set` で振り分ける。フロントエンドの描画の system は、`Set::Refill` のあとに置く。

| `Set` | system |
| --- | --- |
| `SpawnCheck` | `game_over` |
| `Operate` | `shift → hold → [rotate → hard_drop]` |
| `OperateCheck` | `game_over` |
| `Fall` | `soft_drop → gravity` |
| `Lock` | `lock` |
| `FallCheck` | `game_over` |
| `Refill` | `refill` |

`Refill` のあとに、フロントエンドが自分の system を `.after(core::Set::Refill)` で置く(cui_new は `display → output`)。

- **ゲームオーバー判定:** 置けないミノを動かさないように、ミノが出る可能性のある system の直後に必ず行う。順番を指定した system の間では、`Commands` で付けた `GameOver` が次の system までに反映される。
- **Next の補充:** `lock_system` の中の `fill_next` と `refill_system` が補充する。1フレームにミノが出るのは、ホールドと、固定(ハードドロップか自動落下)の最大2回なので、毎フレーム7個以上にしておけば空にならない。1フレームにミノが出る回数を増やすときは、補充の条件も見直す。
- **書き戻し:** 必ず `set_if_neq` を使う。画面側が、変更された Component があるときだけ表示し直せるようにするため。

#### 固定のメッセージ

`lock_system` は、ミノを固定した1回につき1度だけ `Locked` を出す(ホールドでは出ない)。`core/events/` にあり、`core::Plugin` が `add_message` で登録する。ゲームの状態は変えず、フロントエンドの演出・表示・統計が読む。CUI と GUI は、今は読まない。

```rust
pub struct Locked {
    pub mino: Mino,         // 固定したミノ(種類は `mino.kind()`)
    pub cells: Vec<Index>,  // 固定したマス(隠し行も含む)
    pub rows: Vec<usize>,   // 消えた行の、消去前の盤面での番号(隠し行も数える。上から順)
    pub result: LockResult, // 判定と加点の結果
}
pub struct LockResult {
    pub spin: bool,
    pub lines: usize,       // 消えたライン数(rows.len() と同じ)
    pub back_to_back: bool, // 1.5 倍が掛かったとき真
    pub ren: u32,           // 消去が続いた回数 - 1。消去がなければ 0
    pub perfect_clear: bool,
    pub points: u64,        // この固定で加えた点(ドロップの点は含まない。レベルの倍率を含む)
}
```

- `LockResult::new(before, after)` は、`BevyPlacementService::clear` の前後の得点板から求める(`before` はドロップの点を加えたあと)。フロントエンドは、同じ計算をしない。

### 入力

- ホールドキーを押したフレームでは、ほかの操作をしない。
- 左右移動以外(回転、ホールド、ハードドロップ)は、キーを押した瞬間に1回だけ行う。長押しでは繰り返さない。
- `hold_system`、`rotate_system`、`hard_drop_system` の順に処理する。`hold_system` には `hold_pressed`、ハードドロップには `hard_drop_pressed` を付ける。回転とハードドロップには `hold_not_pressed` も付けるので、ホールドを押したフレームは、ホールドだけを行う。
- 回転は、常に SRS で行う。置けるかは `RotationService` が確かめ、回転できなければミノは変わらない。
- ハードドロップは、回転した後のミノを落とし、その更新の `lock_system` が固定する。
- 次のミノが出たとき(ホールド、固定)に、`Shift::cut` を呼ぶ。

#### 左右の自動移動

`shift_system` が、`Shift` と `HandlingConfig` で行う。

- 左右キーを押した瞬間に1マス動く。DAS が過ぎると1回動き、そのあとは ARR の間隔で動く。
- 左右を同時に押したときは、右を優先する。後から押した方向が優先され、その方向を離して反対が押されたままなら、反対方向を DAS から数え直す(動かない)。
- DAS(Delayed Auto Shift)は、左右キーを押し続けてから、自動移動を始めるまでの時間。
- ARR(Auto Repeat Rate)は、自動移動が始まった後の、1マス移動する間隔。0 なら壁まで一気に動く。
- DCD(DAS Cut Delay)は、次のミノが出たときに、押し続けているキーの自動移動を止める時間。0 なら止めない。DCD が過ぎたら、すでに溜まった DAS から ARR で再開する。

#### ソフトドロップ

`soft_drop_system` がキーの状態を `SoftDrop` に書き、`gravity_system` がそれを読んで落とす。キーを押した瞬間の1マスの移動はない。

- `sdf` は、`SoftDrop` が真の間(キーを押している間)の落下の速さの倍率。落下の間隔は `gravity_seconds / sdf` になる。
- `sdf = 0` のときは、押している間は着地するまで一気に落ちる(固定はしない)。固定は、ロックダウンのタイマーが満了したときに行う。
- 1回の更新で複数マス落ちることがある。落とせなくなったら、その更新の残りの落下は処理しない。固定は、ロックダウンのタイマーが満了したときに行う(下の「ロックダウン」)。
- ロックダウンのタイマーは実時間で進むので、`sdf` を大きくしても、接地後の猶予は変わらない。

#### ロックダウン

ロックダウンの規則と状態は、core の `Mino`(`MinoState::Move { count, timer, .. }`)が持つ(第4節の `MinoModel`)。画面側には、独自の状態も設定もない。adapter が、接地の判定と、`MinoModel` の呼び出しを行う。

- 接地の判定は、`check_collide(&Mino::fall(mino), board)`(system の中に直接書く)。
- `gravity_system` が、落としたあとに接地していれば、毎フレーム `tick_lock_down(mino, time.delta())` を呼ぶ。タイマー(0.5 秒)が 0 になると `count` が 0 になり、`lock_system` が `lock` の `Some` で固定する。接地していなければ、`tick_lock_down` も `lock` も呼ばない(`count` が 0 でも、空中のミノは固定しない)。
- `shift_system`・`rotate_system` は、動く前に接地していて、移動・回転が成功したときに、`reset_lock_down`(`count` を 1 減らし、タイマーを 0.5 秒に戻す)を呼ぶ。動く前に空中だったときと、置けなくて動けなかったときは、呼ばない。`count` は 16 から始まるので、15回やり直しても固定されず、16回目のやり直しで 0 になり、その更新の `lock_system` で固定される。
- ミノが、これまでより低い行に落ちても、`count` は戻らない(core にその規則はない)。
- ハードドロップは、`hard_drop` が `lock_down` で `count` を 0 にしたミノを返すので、その更新の `lock_system` で固定される。
- 次のミノが出たとき(ホールドも含む)は、core が `count` と `timer` を初期値(16、0.5 秒)で出す。
- 接地の時間と回数は、core の固定値(`LOCK_DOWN_TIME`、`LOCK_DOWN_COUNT`)で、設定では変えられない。
- `cui_old` には猶予がない。

### 設定

設定は、`core/config/` の `BoardConfig`・`ControlConfig`・`HandlingConfig`(Resource)で、`core::Plugin` が読み込む。`board.toml`、`control.toml`、`handling.toml` の内容は、ビルド時に埋め込む。変更したら再ビルドする。`control.toml` のキーは、`bevy::input::keyboard::KeyCode` の名前で書く。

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

リポジトリのルートで、CUI は `cargo run -p classic`、GUI は `cargo run -p classic -- gui` を実行する。Bevy のウィンドウを選択した状態で操作する。

Ubuntu では、ウィンドウを開くために `libxkbcommon-x11-0` が必要(依存する `libxcb-xkb1` も一緒に入る)。

### GUI の描画(`classic/gui`)

毎回全部を描き直さない。盤面のセルとミノを**持続する Entity**にして、`Changed<…>` のときだけ更新する。動きは、汎用の Component とその system で表す。

#### 実装済み

**持続する Entity(第1段階)**

| Entity | Component | 内容 |
| --- | --- | --- |
| カメラ(1つ) | `Camera2d`、`Projection`(`ScalingMode::AutoMin`)、`Trauma` | 設計解像度(`design_size`: 盤面、左右の枠、余白を含む)が収まるように拡縮する。ウィンドウの大きさによらず、world の座標は固定。画面の揺れは、このカメラの `Transform` で表す(盤面・ミノ・演出が一緒に揺れ、UI は揺れない) |
| 盤面の親(1つ) | `Field` | 盤面の地(不透明な暗い色)、マス目の線、外枠(4辺)、セルの親(揺れはカメラで表すので、この Entity は揺らさない)。線と枠は細い `Sprite` |
| セル(見える行 × 幅。10×20) | `Cell`(`Index`)、`Sprite`(ブロックの画像 `gui/block.png`。色は乗算。空は透明) | 起動時に1回だけ作る。隠し行のセルは作らない。`board_system` が、`Changed<Board>` のとき、変わった色だけ更新する |
| HOLD・NEXT の枠の地(2つ) | `Sprite`、子の外枠(`Sprite` 4つ) | world に置く(ミノが UI に隠れないように)。地は不透明な暗い色 |
| ミノごと | `Mino`(core)、`Display`、`Smooth`、`Look`、`Transform`、子の `Sprite` 4つ(ブロックの画像) | `spawn_system` が `Added<Mino>` で付け、`mino_system` が `Changed<Mino>` で、形(子の位置)・色・目標(`Smooth`)・可視を更新する。ロックダウンのタイマーだけの変化は、`Look` と比べて処理しない。固定されて Entity が消えると、子も消える |
| 統計(1つ) | `Stats` | 経過時間と置いたミノの数。`stats_system` が数える |
| ゴースト(1つ) | `Ghost`、子の `Sprite` 4つ(ブロックの画像を薄く) | 起動時に作る。`ghost_system` が、盤面か操作中のミノの位置・向きが変わったときだけ、着地位置(`PlacementService::ghost`)に動かし、ミノの色を薄く(`GHOST_ALPHA`)する。操作中のミノがないとき(ゲームオーバーを含む)は隠す |
| HUD(UI) | `Node`、`Text`、`TextShadow` | 設計解像度の `Node` の中に、HOLD・NEXT の見出しの帯(`BackgroundColor`)、統計と得点(盤面の右下。LEVEL・LINES・TIME・PIECES・PPS・SCORE。数値は `StatText`)、結果の文字の枠(`ResultLog`。HOLD の枠の下)、ゲームオーバーの覆い(`GameOverCover`。起動時は `Visibility::Hidden`)を置く。`score_system` が `Changed<ScoreBoard>` で得点・レベル・ライン数を、`stats_text_system` が `Changed<Stats>` で時間・ミノ数・PPS を、文字が変わるときだけ更新する。`game_over_system` は、`GameOver` の有無で覆いの表示・非表示を決める |

- **ミノの位置:** 操作中・Hold・Next を、状態から決まる目標(位置と大きさ。`Smooth`)として統一する。操作中は、形の左上のマスの盤面上の位置(実寸)。Hold は HOLD の枠の中央、Next は順番(`count`)の位置に、形の中心を合わせて縮小(`MINI_CELL / CELL`)する。Next の `count` が減ると、目標が変わって自動で繰り上がる。`next_visible_count` 以降の Next と、操作中のミノの隠し行のマスは、非表示。Hold が `locked` のときは、色を暗くする(`DIM`)。Hold と Next の専用の system はない。
- **滑り:** `smooth_system` が、`Transform` の位置と大きさを、`Smooth` の目標に、1秒あたり `RATE`(60)の速さで近づける(指数的。時定数は約 17 ミリ秒で、1マスは約 70 ミリ秒で追いつく)。出現した直後と、見えない状態から見える状態になったとき(Next の6個目など)は、目標に直接置く。`Smooth` は、目標を変える前の目標(`previous`)も持つ。
- **world と UI の位置合わせ:** UI の `Node` は、設計解像度と同じ大きさ(`Val::Px`)の箱を、画面の中央に置き、その中に、world の座標を左上原点に直して並べる。`ui_scale_system` が、ウィンドウ(論理サイズ)が設計解像度の何倍かの小さい方を `UiScale` に設定する。これは `AutoMin` の拡縮と同じなので、ウィンドウの大きさが変わっても、world と UI の位置はずれない。
- **座標・寸法・色:** `style.rs` にある。演出の時間・色・強さも、ここで調整する。
- **背景:** 黒の単色(`ClearColor`、`BACKGROUND`)。背景の画像は使わない。
- **画像:** `textures_setup_system` が `AssetServer`(なければ既定のハンドル)で `assets/gui/block.png` を読み、`Textures`(Resource)に持つ。`MinimalPlugins` のテストでも動く。
- **枠とグリッド:** `Material2d`(`frame.wesl`)でなく、細い `Sprite` で作る(マス目の線 31 本、外枠 4 辺ずつ)。線と枠の太さ・色は `style.rs`。シェーダーより実装が少なく、枠が増えても同じ部品で済むため。角丸やぼかしが必要になったら、`4a05413` の `frame.wesl` を参考に `Material2d` にする。
- **重なり(world の z):** 地 1 < グリッド・枠 2 < 固定ブロック 3 < ゴースト 4 < 残像 4.5 < 操作中のミノ 5 < 演出 6。HUD は UI で、最も手前。
- **重なり:** UI は、world のスプライトの手前に描かれる。ミノを UI の下に隠さないため、枠の地は world の `Sprite` にし、UI は見出しの帯と文字だけにする。

**演出(第2段階)**

演出の Entity は、専用のメッセージを作らず、`core::events::Locked` と、`Smooth` の変化から作る。汎用の Component(`Lifetime`・`Fade`・`Scale`・`Velocity`)の組み合わせで表し、動かすのは `animation.rs`。`effects.rs` は、生成するだけで、状態を持たない(`trail_system` が、前の更新の位置を `Local` に覚えるだけ)。

| 演出 | 生成するとき | Entity(Component) | 消えるとき |
| --- | --- | --- | --- |
| フラッシュ | `Locked`(固定したマスのうち、見える行) | 白いスプライト(`Lifetime`・`Fade`・`Scale` 1 → `FLASH_GROW`) | `FLASH_SECONDS` |
| ライン消去 | `Locked.rows`(見える行) | 盤面の幅の光る帯(`Lifetime`・`Fade`・`Scale` 縦 1 → `LINE_SHRINK`) | `LINE_SECONDS` |
| 粒子 | `Locked`(固定したマスと、消えた行のマス) | 小さな四角(`Velocity` に重力、`Lifetime`・`Fade`・`Scale`)。方向と速さは、乱数でなく黄金角で決める | `PARTICLE_SECONDS` |
| 残像 | 操作中のミノが、1フレームで真下に `TRAIL_MIN` 以上落ちたとき。目標が飛んだ場合(`Smooth` の `previous` と `target`。無限ソフトドロップ)と、同じ更新で固定された場合(ハードドロップ。`Locked` のミノの位置と、前の更新の位置の差) | 各列の一番上のマスから着地までの縦長のスプライト(`Lifetime`・`Fade`) | `TRAIL_SECONDS` |
| 画面の揺れ | 残像を出すとき(`HARD_DROP_TRAUMA`)と、`Locked`(消去ライン数 `LINE_TRAUMA`、スピン、パーフェクトクリアで足す) | カメラの `Trauma` に足す。`trauma_system` が `TRAUMA_DECAY` で減らし、強さの2乗に比例して揺らす | 強さが 0 になると、元の位置に戻る |
| 結果の文字 | `Locked`(`LockResult`): PERFECT CLEAR、`T-SPIN` とライン名(SINGLE から TETRIS)、BACK-TO-BACK、`REN n` | `ResultLog` の子の `Text`(`Lifetime`・`Fade`。寿命の `RESULT_HOLD` まで保ってから消える) | `RESULT_SECONDS` |

- **起動時の登録:** `Plugin` が、`camera_setup_system`・`field_setup_system`・`panel_setup_system`・`hud_setup_system`・`ghost_setup_system` を Startup に1つの組で登録し、`ClearColor` も入れる。
- **結果の文字の種類名:** `effects::name` が、`MinoKind` から表示名を返す(明示的な `match`。core には足さない)。
- **実行順:** `core::Set::Refill` の後に、`gui::Set::Sync`(状態を Entity に反映。ゴーストを含む)→ `gui::Set::Effect`(演出の生成)→ `gui::Set::Animate`(`smooth_system`、`trauma_system`、`velocity_system` → `scale_system` → `fade_system` → `lifetime_system`)。
- **`Lifetime` の遅れ:** `scale_system` と `fade_system` は、寿命を進める前の割合で動くので、1フレーム遅れる。

#### 予定(未実装)

- **シェーダーの枠:** 角丸・ぼかしの枠が必要になったら、`git show 4a05413:tetrogue/assets/shaders/frame.wesl` を参考に `Material2d` にする。
- **粒子の重ね画像:** `4a05413` の `tetris_particles_overlay_3840x2160.png` は、使っていないので戻していない。
- **粒子などの上限:** 負荷が問題になったら、数を絞る(`style.rs` の定数)。

## 7. テスト

- ルートで `cargo test --workspace` を実行する。テストは、各クレートの `tests/` に置く(`tetris_core` は trait だけなので持たない)。
- classic の core のテストは `crates/classic/tests/core/` に置く。`src/core/` と同じフォルダ構成にする(例: `src/.../models/mino.rs` → `tests/core/models/mino.rs`)。入口は `tests/main.rs` で、`Cargo.toml` の `[[test]]`(`autotests = false`)で、cargo が1つの統合テスト(`classic`)として実行する。新しいファイルは、そのフォルダの `mod.rs` に追加する。複数のファイルで使うヘルパーだけを `tests/` の `fixtures.rs`(モデル用)と `game_fixtures.rs`(system と Plugin のテスト用の、盤面・ミノ・World)に置く。
- テストは、公開されたもの(`tetris_core`、`classic`)だけで書く。`classic` は `src/lib.rs` を持ち、`main.rs` は `classic::...` を使う。
- core のテストの内訳: models(mino、board、score_board)、services(collision、placement、rotation(通常と SRS の両方)、spawn、hold、spin、game_over)、components(shift)、config(board、control、handling)、events(locked)、systems(input: shift・quit・soft_drop・hold・rotate・hard_drop と実行条件、processor: 重力・`lock_system` の固定の流れと `Locked`・ゲームオーバー・補充、setup)、plugin(プラグイン全体の流れ)。ロックダウンのテストは、systems の `input`(接地中の移動・回転で `reset_lock_down`)、`processor`(接地中の `tick_lock_down` と、`lock_system` での固定)、`plugin`(15回のやり直しと16回目の固定、タイマー満了での固定)に置く。
- `cui_new/tests/`、`gui/tests/`、`cui_old/tests/` は、classic の各画面の `mod.rs` の `#[cfg(test)] mod tests;` から読み込むので、`src/` に置いたままにする。`cui_new/tests/` には、CUI だけのテスト(output: `Display`、`display_system`、画面の文字列、plugin: すべての `Mino` に `Display` が付くこと)を書く。`gui/tests/` には、GUI だけのテスト(output: `Display`、起動時の Entity、セルの色、ミノの見た目と目標位置、得点、ゲームオーバー、`UiScale`。animation: 各 Component と system。effects: ゴースト、各演出の生成、揺れ、結果の文字。plugin: 起動直後の Entity、盤面とセルが作り直されないこと、すべての `Mino` に見た目が付くこと)を、`MinimalPlugins` か `World` で書く。進行と入力のテストは、core の統合テストに置く。複数のテストファイルで使うヘルパーだけを `fixtures.rs` に置く。
- `cui_old/tests/` は、編集せずに残す。`cargo test` で実行される。`cui_old/legacy/` は、旧 core と旧トレイトの写しで、新しい core の設計に追従しない。
- models と services は、Bevy の `World` を使わずにテストする。
- system は、ウィンドウを開かず、`World` と `Schedule` でテストする。

## 8. 今後の実装

以下は、まだ実装していない要件。実装するときに設計し、この文書に追記する。

- **GUI の拡張:** シェーダーの枠はまだない。設計は、「GUI の描画」の「予定」に書いた。
- **対戦:** プレイヤーごとに Entity を分ける。お邪魔ラインの追加と、攻撃を溜める `AttackQueue` は、対戦機能を作るときに追加する。`output_system` と、`Single` で問い合わせる system は、プレイヤーの Entity が1つの前提なので、複数人を表示できるようにする。

## 9. tetrogue(ローグライク)の仕様

確定した仕様。段階5b-2まで実装した(カードとショップは段階5c以降)。実装は「実装の構成」の順に進め、段階ごとにアーキテクチャの監視(後述)を通す。

### 概要

- テトリスで敵と戦うローグライク。ステージは固定の一本道(マップなし)。1 ラン = 階を順に戦う。10 階ごとにボス。敵のレベルは上限なく上がる。
- **ダメージ = スコアの増分**(ソフトドロップ・ハードドロップの点も含む)。落とし続ければ点は入るが、自滅の危険も増える。
- 戦闘ごとに、盤面と `ScoreBoard`(スコア・レベル・REN・B2B)をリセットする。
- `tetris_core` の敗北条件(ブロックアウト、ロックアウト、トップアウト)に当てはまれば、即敗北。

### 攻撃と相殺(`attack_queue`)

- 敵は、攻撃バーが満ちるたびに、(ライン数, 送り込むまでの残り時間)をキューに積む。
- こちらのスコアの増分は、「1 ライン = X 点」でキューを先頭から打ち消す。余りは敵の HP へのダメージになる。X は調整用の数値。
- 打ち消せなかったラインは、ライン消去のない固定のときに、盤面へせり上がる。

### 初期ルール(古典テトリス)

- 回転は Normal(SRS なし)。Hold なし。Next の表示なし。ロックダウンなし(接地した瞬間に固定)。
- ミノの順番は完全ランダム(7種1巡ではない)。
- ゴースト(着地位置の影)は出さない。ミノの色はなし(盤面の固定済みブロック、操作中、Next、Hold のすべてが同じ灰色)。段階5b-1で、この2つもルールの値(`GhostVisible`・`MinoColors`)にした。

### レリック(ルールの開放)

- ルールの開放は、カードではなくレリック。レリックは、現代のテトリスガイドラインにある機能の7種。

  | 種類(`RelicKind`) | 効果 | 重ねる |
  | --- | --- | --- |
  | `Srs` | 回転を SRS(壁蹴りあり)にする | 不可 |
  | `LockDown` | 接地後に 0.5 秒の猶予。1つ目はやり直し0回で、2つ目から3回ずつ増える(機会の数は `3 * (n - 1) + 1`。6つ目で機会 16、やり直し 15 回)。やり直しを使い切ったあと接地中に動かすと、すぐ固定される。下へ落ちて最下行を更新すると、やり直しの回数と猶予が戻る(回転・壁蹴りでは戻らない。ガイドラインとの差) | 可(上限 6) |
  | `Hold` | ミノを1つ保持できる | 不可 |
  | `Next` | Next を n 個表示する | 可(上限 6) |
  | `SevenBag` | ミノの順番を7種1巡にする | 不可 |
  | `Ghost` | 着地位置の影を出す | 不可 |
  | `Color` | ミノが種類ごとの色になる | 不可 |

  - 上限(ロックダウンと Next)と、ロックダウンの式の係数(猶予、1つ重ねるごとのやり直しの回数)は `config/relic.toml`。上限は `RelicConfig::limit`、ロックダウンの式は `RelicConfig::lock_down` が、それぞれ1か所だけで持つ。
  - 入手経路は2つ。戦闘に勝つたびに、獲得画面でランダムに1つ提示される(そのラン限り。「取る / 取らない」を選べる)。ラン終了後のショップで、ゴールドで買う(永続。段階5d)。
  - 重ねられないレリックは重複して出ない。永続で持っているレリックは、戦闘では出ない。重ねられるレリックは、永続とラン中の合計が上限まで(永続も重ねて買える)。取れるレリックがなければ、獲得画面を飛ばして次の階へ進む。
  - 「列の追加」「9マスで消える」などの盤面を変える変化は、レリックではなくカード(段階5c)。

### カード(ラン中のみ)

- 戦闘のあとに3枚から1枚を選ぶ。同じカードを重ねるとレベルが上がる。レベルは5段階で、上限に達したカードは候補に出ない。
- 種類:
  - スコア強化: 各スピン、REN、B2B、パーフェクトクリアなど。
  - ルールの数値強化: ロックダウンの回数・猶予時間など。ロックダウンのレリックを重ねる仕組み(段階5b-2)に吸収されたので、段階5cで必要か見直す。
  - 代償つき強化: 回転制限、落下速度アップ、開始時のライン、Hold 禁止などと引き換えに強化する。

### ゴールドとショップ

- 敵を倒すとゴールドが手に入る。敗北すると、カードとラン限りのレリックは失うが、ゴールドは残る。
- ショップはラン終了後だけ開く。

### 敵

- 階が上がるほど、HP、攻撃の頻度、送るライン数が増える。
- ボスはデバフを使う(加速、盤面や Next を隠す、回転制限など)。

### UI

- 全画面推奨。左に自分の盤面、右に敵の画面(上から攻撃バー、敵の見た目、HP バー)。
- 画面の状態(Bevy の States): タイトル → 戦闘 → レリック獲得(`RelicReward`。段階5cでカード選択と統合する予定) → 次の階 / ラン終了 → ショップ → タイトル。

### ルールの差し替え

- 方式の違う規則は、型で差し替える(例: Normal 回転と SRS、全部埋まった行だけ消すか、N マス埋まれば消すか)。3章「ローグライクのルール」の方針に従う。
- カードの数値(ロックダウンの回数・猶予時間、盤面の幅など)は、定数にせず、`Mino`・`Board` などのデータで持つ。
- `tetrogue/src/game/core` は、`tetris_core` の trait を実装し直して作る。`classic/core`(旧 `adapter_bevy/core`)の定数や実装には依存しない。`tetris_core` の trait は、`SpawnService::seven_bag` を `supply` に改名し、`SpawnService` と `HoldService` に `type Board` を足して `next(minos, board)`・`hold(minos, board)` にした。ランのデータ(盤面など)は、`SpawnService` と `HoldService` の引数で渡す。classic の実装は盤面を使わない。

### 実装の構成

Cargo のワークスペースで、3つのクレートに分ける(図は2章)。

```text
crates/tetris_core/   trait(依存なし。`seven_bag` を `supply` に改名し、`SpawnService::next`・`HoldService::hold` に盤面の引数を足した)
crates/classic/       旧実装(core、cui_new、gui、cui_old)。参照用。`cui_old` は残す
tetrogue/             新しいゲーム本体。依存: tetris_core、bevy
```

- `tetrogue` は `classic` に依存しない。依存を宣言しないので、コンパイラが保証する。
- `tetrogue/src/lib.rs` は `pub mod game;` を宣言し、ゲームは `tetrogue/src/game/` の下に置く。
- `tetrogue/src/game/core/` には、models と services だけを置く。

  ```text
  game/core/
    models/    mino.rs, board.rs, score_board.rs(trait を実装するデータ。Component を兼ねる)
    services/  collision, placement, rotation/{normal, srs}, spawn/{random, seven_bag}, …(規則の種類ごとにサブフォルダ)
  ```

  - Bevy の system・Plugin・設定は、core に置かない。重力や固定などの system は、関心事のフォルダ(`mino/`、`board/` など)に置く。
- 関心事のフォルダは、`tetrogue/src/game/` の直下に置く: `mino/`、`board/`、`next/`、`score/`、`hold/`、`run/`、`title/`、`battle/`、`enemy/`、`debuff/`、`card/`、`relic/`、`shop/`。各フォルダは `mod.rs`(宣言だけ)、`plugin.rs`(Plugin)、`component.rs`、`system.rs`、`view.rs`(描画)のうち、必要なものを持つ。`ui/` は作らず、描画は各関心事の `view.rs` に置く。
  - `next/` と `hold/` は、処理(補充、Hold の操作)と、そのルールの値(`SpawnRule`・`NextVisible`、`HoldEnabled`)の置き場。Next と Hold は、3章のとおり `Mino` の状態で表す。
  - `shared/`: 本当に共通のものだけ(設定、`Locked` などの Message と、observer が受ける Event(`BattleWon`・`RunEnded`)、SystemSet、画面の配置 `layout.rs`)。
  - `relic/`(段階5b-2): レリックの適用(`relic_apply_system`)と獲得画面。`run/`(`Relics`)・`mino/`・`next/`・`hold/`・`board/`・`shared/` に依存する。
  - `save/`(段階5a): 保存データ(`save.toml`)。`shared` だけに依存し、`run/`・`title/` が `save/` を読む。`battle/`・`enemy/` は `save/` を見ない(通知の Event だけで繋ぐ)。
- テストは `tetrogue/tests/` に置く。classic のテスト用ヘルパーは再利用しない。
- `classic` には、禁止している `pub(in …)` が残っている(`cui_new`)。いまは保留で、`tetrogue` には写さない。
- 1つのフォルダのファイルが6つ以上になったら、ユーザーに相談する(宣言だけの `mod.rs` は数えない)。
- classic に同じロジックがあれば、それを写して tetrogue の型に合わせる(一から書き直さない)。該当する classic のテストも一緒に移して、同じ動きになることを確かめる。依存(`use`)はしない。

### アーキテクチャの監視

- サブエージェント `architecture-reviewer`(`.claude/agents/architecture-reviewer.md`)が、段階ごとの差分をレビューする。
- 監視の基準は、この文書の3章と9章。複雑化していれば、破壊的変更でも提案する。
- 監視役は提案だけを行い、実装しない。採用するかはユーザーが決める。
- レビューの指摘を受けた修正のコミットも、監視役のレビューに通す。
- 各段階の実装の前に、計画を監視役にレビューさせる。

### 段階2の実装(`game/core`: 古典ルール)

この節は段階2当時の記録。現在の構成は、最新の段階の節を見る。

`tetrogue/src/game/core/` に、`tetris_core` の trait を古典ルールで実装した(models と services だけ。system・Plugin・設定は段階3)。`classic` には依存しない。

```text
game/core/
  models/    mino.rs(Mino, MinoKind, MinoState, Direction, Index), board.rs(Board), score_board.rs(ScoreBoard)
  services/  collision.rs(Collision), placement.rs(Placement), spin.rs(Spin), game_over.rs(GameOver)
             rotation/normal.rs(NormalRotation), spawn/random.rs(RandomSpawn)
```

- **命名:** 差し替えない規則の型には `Rule` などを付けず、`Collision` のように名づける。差し替える規則の型は、`NormalRotation`・`RandomSpawn` のように規則の名前を付ける。
- **古典ルール:** 回転は Normal(壁蹴りなし)。HoldService は作らない(段階5のレリックで追加する)。スピンは Mini を区別しない。ミノの順番は完全ランダム(`supply` が種類を重複ありで引く)。Next は表示しないが、`fill_next`・`next` で内部の待ち行列を保つ。ロックダウンなし(出現時に回数 0・猶予 0 なので、接地すれば `PlacementService::lock` で固定される)。ライン消去は全部埋まった行だけ。
- **データで持つ値:**
  - ロックダウン: `MinoState::Move { count, timer, lock_time, last_rotation, lowest, count_max }`(`lowest`・`count_max` は段階5b-2で足した。下の「最下行の更新」)。`lock_time` は `reset_lock_down` が `timer` に戻す猶予の長さ。出現時の値は `Mino::new` の引数(`MinoState`)で決める。`RandomSpawn::next` は古典ルールなので 0 を入れる。ロックダウンを有効にするときは、`timer` を `lock_time` で始めること(`count > 0` でも `timer` が 0 だと、最初の `tick_lock_down` で固定される)。固定の system は、接地しているかを先に確かめてから `lock` を呼ぶ(`lock` は接地を確かめない)。カードやレリックでの値の変更は、段階3以降の system が `Mino::new` で作り直して行う。
  - 盤面: 幅・行数・隠し行は `Board` のデータ。`Board::new` と `from_rows` は、ミノが出現できない値(幅 4 未満、表示行 0、隠し行 0)を拒否する。出現位置は `MinoKind::spawn_index(&Board)`(列は幅の中央、行は隠し行の最下段)。
  - スコア: `ScoreBoard::default()` が戦闘開始時の初期値。得点表、レベルごとのライン数、ソフトドロップ・ハードドロップの点は定数のまま(ガイドライン準拠)。
- **定数のまま残す値:** 得点表、`GARBAGE`(せり上がりのセルの値)、`NEXT_LEN` と `SUPPLY_LEN`(`spawn/random.rs`)、ミノの形。`NEXT_LEN` は内部の待ち行列の長さで、画面に出す Next の数(レリックやボスで変わる別のデータ。段階3で Component にする)とは別。表示数は `NEXT_LEN` 以下にする。
- **出現位置:** `SpawnService::next` が盤面を受け取り、`MinoKind::spawn_index(board)` で決める。`supply` が返すミノの `index` は仮(原点)で、`next` で置き直される。
- **テスト:** `tetrogue/tests/game/`(入口は `main.rs`、`Cargo.toml` の `[[test]]` で1つの統合テスト `tetrogue` にまとめる)。`src/game/` と同じフォルダ構成(`core/models/`、`core/services/`、`rotation/`、`spawn/`)で、ヘルパーは `tests/game/fixtures.rs` に置く。models と services は `World` を使わずに書く。

### 段階3の実装(古典テトリスが遊べる)

この節は段階3当時の記録。現在の構成は、最新の段階の節を見る。

`cargo run -p tetrogue` で、古典ルールのテトリスが GUI で遊べる(戦闘・敵・カード・レリックはまだない)。`main.rs` が `DefaultPlugins` と `game::Plugin` を起動する。

```text
game/
  plugin.rs     game::Plugin(設定の Resource、Locked、Set の順序、カメラ、UiScale、各 Plugin を束ねる)
  shared/       config.rs(BoardConfig・ControlConfig・HandlingConfig)、message.rs(Locked・LockResult)、schedule.rs(Set・StartupSet。段階4で States もここに置く)、layout.rs(画面の配置)
  board/        component.rs(Defeated・Cell・Display・Textures・…)、system.rs(プレイヤー作成・ブロックアウト)、view.rs(盤面・敵の枠・敗北の覆い)、plugin.rs
  mino/         component.rs(Gravity・SoftDrop・Shift・LockDown・Ghost・Look)、system.rs(操作・重力・固定・ルールの値の追加)、view.rs(操作中のミノ・ゴースト)、plugin.rs
  next/         component.rs(NextVisible・NextPanel)、system.rs(補充・出現)、view.rs(NEXT の枠・Next のミノ)、plugin.rs
  score/        component.rs(Stat・StatText)、view.rs(HUD)、plugin.rs
config/       board.toml・control.toml・handling.toml(`include_str!` で埋め込む)
assets/gui/   block.png(classic からコピーしたファイル。コードの依存ではない)
```

- **描画は各関心事の `view.rs`、画面の配置は `shared/layout.rs`。** 見た目の定数は使う `view.rs` の先頭に置き、複数で使う値(セルの大きさ、z の順、枠の色、設計解像度)だけを `layout.rs` に置く。`mod.rs` は宣言だけで、Plugin は各フォルダの `plugin.rs` に置く。
- **名前:** services の `GameOver`(判定の型)と区別するため、Bevy の Component は `Defeated`(`board/component.rs`)にした。
- **ルールの値の持ち方:** プレイヤーの Entity の Component。`Board`(幅・行数・隠し行)、`ScoreBoard`、`LockDown { count, time }`(出現するミノのロックダウン。古典ルールは 0)、`NextVisible`(画面に出す Next の数。古典ルールは 0。`NEXT_LEN` に切り詰める)。`board::system::setup_system` が作るのは `Board` と `ScoreBoard` だけ。ほかの値の初期値は、その値を持つ関心事の Plugin が、`Board` の追加を見る observer(`On<Add<Board>>`)で付ける(`mino`: `Gravity`・`Shift`・`SoftDrop`・`LockDown`、`next`: `NextVisible`)。`LockDown` のフィールドは private で、`LockDown::new` が「`count > 0` なら `time > 0`」を `assert!` で守る。`spawn_system` は、`RandomSpawn::next` が出したミノの `MinoState::Move` を、`LockDown` の値で作り直す(`timer` は `time` で始める)。カードやレリックは、この Component を書き換える。
- **固定の流れの順序(Update):** `SpawnCheck`(ブロックアウト)→ `Operate`(`shift` → `rotate` → `hard_drop`)→ `OperateCheck` → `Fall`(`soft_drop` → `gravity`)→ `Lock`(接地の確認 → スピン → 固定 → ロックアウト → ライン消去 → `Locked`)→ `Next`(`fill_next` → `next`)→ `FallCheck`(ブロックアウト)→ `Render`(描画)。ロックダウンなしは、`Lock` で接地を確かめて、回数 0 のミノを固定することで実現する。空中のミノは固定しない。
- **Startup の順序:** `Player`(プレイヤーの Entity)→ `Assets`(画像)→ `View`(カメラ、盤面、枠、HUD、ゴースト)。描画の Entity は、プレイヤーの `Board` のデータから作る。
- **描画:** 持続する Entity を起動時に作り、状態が変わったときだけ更新する(`Changed`、`Look`)。world は `Sprite`、HUD は Bevy UI(`ui_node` で world の座標から置く)。背景は黒。設計解像度は 1920x1080(16:9)で、左半分が自分(盤面、HOLD・NEXT の枠、LEVEL・LINES・SCORE)、右半分が敵(いまは枠だけ)。HOLD の枠は、`hold/` を作る段階5まで作らない。NEXT の枠と Next のミノは、`NextVisible` が 0 の間は非表示。
- **z の順(大きいほど手前):** 地 1 < グリッド・枠 2 < 固定ブロック・Next のミノ 3 < ゴースト 4 < 操作中のミノ 5。HUD と敗北の覆いは UI で、最も手前。
- **`Locked`:** 固定のたびに1つ出る(ミノ、マス、消えた行、`LockResult`)。`LockResult::points` は、ドロップの点を含まない固定1回の得点。段階4のダメージは、`ScoreBoard` の `score()` の増分を読む(ドロップの点を含む)。`Locked` は、せり上がりの判定(ライン消去がなかったか)などに使う。
- **依存の向き:** `shared` ← `board` ← `mino` ← `next`。`score` は `core` と `shared` だけに依存する。下の層から上の層を参照しない(board は mino・next を使わず、mino は next を使わない)。そのため、盤面の色 `Display` は `board/component.rs` に置く。ルールの初期値は、値を持つ関心事の Plugin が observer で付ける。`next_system.after(mino_spawn_system)` のように、フォルダをまたいで system を名指しする箇所は、いまは許す。
- **ロックダウンの値を変えるときの注意:** `count > 0` にするなら、`time` も 0 より大きくする(`count > 0` でも `timer = 0` だと、最初の `tick_lock_down` で固定される)。
- **テスト:** `tetrogue/tests/game/` に、`src/game/` と同じ構成(`board/`、`mino/`、`next/`、`score/`、`shared/`、`plugin.rs`)で置く。`MinimalPlugins` と `game::Plugin` を、手で進める時間(`TimeUpdateStrategy`)とキー(`ButtonInput`)で動かし、ウィンドウは開かない。1回の更新の時間は 250 ミリ秒に切り詰められるので、長い時間は `fixtures::wait` で分けて進める。
- **段階4への申し送り(段階4で対応済み。下の「段階4の実装」を参照):**
  - 描画の Entity は、戦闘ごとに作り直す(`OnEnter` / `DespawnOnExit`)。列の増減に備えて、盤面の Entity も同じ。
  - せり上がりは、`Set::Lock` と `Set::Next` の間の新しいセットで行う。
  - `quit_system` は、タイトルを作るときに移す。
  - `EnemyPanel` は `enemy/` に移す。
  - `Textures` は、enemy が使うときに `shared/` に移す。

### ルールの表し方とデータの置き場(段階4.5で決めた方針)

- **ルールの表し方:** ルールの追加は、プレイヤーの Entity の Component の追加・変更・削除で表す。system は最初からすべて登録しておき、Component があるか、値がいくつかで動きを変える。system の停止・再開や、動的な追加はしない。
- **プレイヤーの寿命:** プレイヤーの Entity(`Player`)は、ランの間ずっと残す(戦闘ごとには作り直さない)。ランの最初の戦闘の `OnEnter(Battle)`(`EnterSet::Run`。`EnterSet::Run` のセットに `run_if(not(any_with_component::<Player>))` を付けてあるので、セットの system はすべてランの最初の戦闘にだけ動く)で作り、`DespawnOnExit(InRun)` で消す(`InRun` は `AppState` から計算する ComputedState。`Battle` と `RelicReward` のとき。段階5cでカード選択を統合する)。
  - ランの間ずっと残す値(ルールの値)の既定値(基準値)は、`Player` が追加されたとき(`On<Add<Player>>` の observer)に、各関心事が自分の Component を付ける(`board`: `BoardSize`・`MinoColors`・`ScoreTable`、`mino`: `GravityInterval`・`LockDown`・`RotationRule`・`GhostVisible`、`next`: `NextVisible`・`SpawnRule`、`hold`: `HoldEnabled`、`battle`: `OffsetRate`)。`On<Add<Board>>` のように、戦闘ごとに入れ直す Component を見る observer は作らない(`Add` は初回にしか発火せず、2回目の戦闘から動かないため)。
  - **ルールの値は、戦闘の開始時に作り直す(段階5b-2)。** `OnEnter(Battle)` は `Run → Build → Player → Rule → View` の順(`EnterSet` を `.chain()`)。`EnterSet::Run`: プレイヤーの作成(ランの最初だけ)と、`Relics`(ラン中のレリックの持ち物)の作り直し(永続のレリックから)。`EnterSet::Build`: ルールの値を、基準値(上の既定値)の上に、毎戦闘まるごと書き直して最終の値にする。いまはレリック(`relic_apply_system`)だけで、段階5cでカード、段階5eでデバフを、レリックのあとに足す。`Changed` は使わない。`Rule` 以降の system は、`Build` の最終の値だけを読む。
    - **不変条件:** カード・デバフが修正する Component は、毎戦闘、修正の前に基準値から作り直されていること。作り直さない Component を修正すると、前の戦闘の修正が残る。レリックが持ち主の7つ(`RotationRule`・`SpawnRule`・`HoldEnabled`・`GhostVisible`・`MinoColors`・`LockDown`・`NextVisible`)は、`relic_apply_system` が毎戦闘作り直す。`ScoreTable`・`BoardSize`・`GravityInterval`・`OffsetRate` は、いまは observer が初回だけ基準値を付けるので、5c で修正対象にするときは、作り直す system を `Build` に足す。
    - **持ち主は1つ:** 上の7つの値を書くのは、`Build` の中の1つの系統(レリック → カード → デバフの順の修正)だけ。ほかの system は書かない。
  - 戦闘ごとに作り直すものは、`OnEnter(Battle)` で、プレイヤーの Entity へ insert して置き換える。`EnterSet::Player`: `Board`(`BoardSize` から作る)・`ScoreBoard`・`AttackQueue`・`CountedScore`、前の戦闘の `Defeated` を外す(remove。勝ちと敗北が同じ更新で重なると、勝ちを優先して `Defeated` が付いたまま次の階へ進むため、外さないとすぐ負けになる)。`EnterSet::Rule`: ルールの値から作る戦闘ごとの状態(`Gravity` のタイマー(`GravityInterval` から)・`Shift`・`SoftDrop`)。別の Entity(ミノ、敵、描画)は、`DespawnOnExit(Battle)` で消えて、`EnterSet::Player`・`EnterSet::View` で作り直される。`Messages<Attacked>` と `Messages<Locked>` は、戦闘の開始時に空にする。
- **デバフ(段階5eで実装):** 戦闘の開始時(`EnterSet::Build`。レリックとカードのあと)に、`debuff/` がルールの値を修正する(基準値から作り直したあとに修正するので、前の戦闘に残らない)。デバフの Component を新しく付けるときは、影響を受ける関心事(`mino/`、`next/`、`board/`(盤面を隠すなど))に置き、戦闘の終了時に外す。
- **`OnEnter(初期 State)` は `Startup` より先に動く。画面が読む Resource は、build で入れるか `FromWorld` にする。`Startup` には頼らない。** `Textures` は `FromWorld`(`AssetServer` が必要)、フォントは `Plugin::build` で `Assets<Font>` を差し替える。そのため、`MinimalPlugins` のテストは、`AssetPlugin` と `init_asset::<Image>()`・`init_asset::<Font>()` を足す(`fixtures::title_app`。画像やフォントの読み込みは起きない)。カメラは `Startup` に残す(どの `OnEnter` の system も読まず、UI の描画は最初のフレームまでにカメラを見つけるため)。
- **型に置く関数:** 3章の規則(コンストラクタ、アクセサ、`Mino::cells` のような値から値を求める関数、Component の純粋な状態遷移)に加えて、設定と大きさの検証(`Board::check_size`、`EnemyStats::check`)も型に置いてよい(検証を1か所にまとめるため)。また、IO を持つ保存先のアダプタ(`SaveStore`)は、読み書きのメソッド(`load`・`write`)を型に持つ。
- **3種類のデータの使い分け:**
  - **toml(設定):** ビルド時に `include_str!` で埋め込む、変わらない基準値(`board.toml`・`control.toml`・`handling.toml`・`enemy.toml`・`battle.toml`)。`shared/config.rs` の Resource になる。読み込みで値を確かめる(`parse` が不正な値で panic する)。盤面の大きさは `Board::check_size`(`Board::new`・`BoardSize::new` と共通)、敵は係数が0以下でないことと、`EnemyStats::check`(1階と最初のボスの階で HP が0にならない)を、起動時に確かめる。
  - **保存データ(段階5a):** `save.toml`。ゴールドと永続のレリックを、実行時に読み書きする。
  - **Component:** 戦闘中やラン中に変わる値。初期値は toml から作る。

### 段階4の実装(戦闘が1ランとして遊べる)

タイトル → 戦闘(1階) → 勝てば次の階の戦闘 → … → 負ければラン終了 → タイトル、が遊べる。カード・レリック・ゴールド・ショップ・カード選択は段階5(勝ったら、そのまま次の階へ進む)。

```text
game/
  shared/   schedule.rs に `AppState`(Title・Battle・RunEnd)、`Set`(Battle・Judge を追加)、`EnterSet`(段階4はPlayer・View。段階4.5で Run・Rule を足し、段階5b-2で Build を足して、Run→Build→Player→Rule→View の順になった。`StartupSet` の後継)。message.rs に `Attacked`
  run/      component.rs(Run: 階・倒した数・合計スコア・敗因)、system.rs(ラン終了画面の決定キー)、view.rs(戦闘の上部の帯、ラン終了画面)、plugin.rs
  title/    component.rs(Menu・Choice・MenuItem)、system.rs(menu_system・quit_system)、view.rs(タイトル画面)、plugin.rs
  enemy/    component.rs(Enemy・Health・AttackBar・EnemyStats(能力値の式)・描画の印)、system.rs(敵の作成・攻撃バーの進行)、view.rs(右半分の領域)、plugin.rs
  battle/   component.rs(AttackQueue・Incoming・CountedScore・OffsetRate・ゲージの印)、system.rs(キュー・ダメージと相殺・せり上がり・勝敗)、view.rs(被弾予定のゲージ)、plugin.rs
```

- **States の遷移:** `Title` →(「ラン開始」を決定。`Run::default()` を入れる)→ `Battle` →(敵の HP が 0)→ `Battle`(次の階。同じ State への遷移で、`OnExit`・`OnEnter` が走る)/(プレイヤーが敗北)→ `RunEnd` →(決定キー)→ `Title`。「終了」の決定と終了キー(Esc)は、どの State でも `AppExit`。
  - **Entity の寿命(段階4.5で、プレイヤーはランの間残す方針に変えた。上の「ルールの表し方とデータの置き場」を参照):** 戦闘の Entity(操作中のミノと Next のミノ、敵、盤面・NEXT 枠・ゴースト・HUD・敗北の覆い・敵の領域・ゲージ・上部の帯)は、`OnEnter(Battle)` で作り、`DespawnOnExit(Battle)` で消す。プレイヤーは `DespawnOnExit(InRun)`。盤面の描画は、1つの親の Entity の子にして、まとめて消す。タイトルとラン終了画面は、それぞれ `OnEnter` で作り、`DespawnOnExit` で消す。カメラ(`Camera2d`)・`Textures`・`Run`・設定は、State をまたいで残る。
  - 段階4.5で変更: `mino::rule_system` は `reset_system` に改名した(`board`・`battle` と揃えた)。`Gravity` と `SoftDrop` のフィールドは private にして、`Gravity::new`・`tick`・`seconds`、`SoftDrop::new`・`pressed` を通す。
  - 段階3の `StartupSet` は `EnterSet` に置き換えた。段階4.5で、画像(`Textures`)とフォントは build に移したので、Startup に残るのはカメラだけ。
  - **`OnEnter` の順:** 親の State(`Battle`)の `OnEnter` は、計算された State(`InRun`)の `OnEnter` より先に動く。そのため、最初の戦闘のプレイヤーは `OnEnter(InRun)` では作れず、`OnEnter(Battle)` の先頭(`EnterSet::Run`)で作る。順は `EnterSet::Run`(プレイヤーを作る)→ `Player`(戦闘ごとの値、敵)→ `Rule`(ルールの値から作る状態。段階5で、デバフの付け外し・開始時のラインもここ)→ `View`(描画)。
  - **`InRun` は `ALLOW_SAME_STATE_TRANSITIONS = false`:** ComputedStates は、既定では同じ値への遷移でも `OnExit`・`OnEnter`(と `DespawnOnExit`)が動く。`Battle`(次の階)→ `Battle` で `InRun` の遷移が走ると、プレイヤーが消えるので、止めてある。
  - **描画とルールの値:** ランの間ずっと残る Component を見る描画は、Entity を作るときにも値を読む(戦闘ごとに作り直す枠は、`Changed` を待たない。例: NEXT の枠は、作るときに `NextVisible` を読む)。
  - **`Run` とプレイヤー:** `Run`(Resource)は、進行と記録(階、倒した数、合計スコア、敗因)。プレイヤーの Entity は、ルールの値(`BoardSize` など)と、戦闘ごとの状態。ルールを `Run` に持たせない。
  - `game::Plugin` は `StatesPlugin`(`DefaultPlugins` に含まれる。Cargo の `bevy_state` を有効にしてある)が必要。テストは `MinimalPlugins` に `StatesPlugin` を足す。
- **Update の system の実行順(戦闘中だけ動く。`Set` に `run_if(in_state(Battle))` を付けてある):** `SpawnCheck` → `Operate`(shift → rotate → hard_drop)→ `OperateCheck` → `Fall`(soft_drop → gravity)→ `Lock`(lock → hold。`hold_system` は `.after(lock_system)`)→ `Battle`(敵の `attack_system` → `queue_system` → `damage_system` → `rise_system`)→ `Next`(refill → spawn)→ `FallCheck` → `Judge`(`judge_system`)→ `Render`。タイトルとラン終了の system、`quit_system`、`ui_scale_system` は、`Set` の外(`run_if(in_state(..))` か、State によらず動く)。
- **ダメージ:** `ScoreBoard::score()` の増分(ドロップの点も含む)。`CountedScore`(反映済みのスコア)との差を、毎フレーム `damage_system` が読む。`LockResult::points` は使わない。
- **相殺(`attack_queue`):**
  - 敵の攻撃バー(`AttackBar`)が満ちるたびに `Attacked { lines, delay }` が出る。`queue_system` が、キューの時間を進めてから、末尾に `(ライン数, 残り時間 = delay)` を積む。
  - `damage_system` は、スコアの増分で先頭から打ち消す。**1 ライン = `OffsetRate` = 200 点**(`battle.toml` の `points_per_line`。プレイヤーの Component。1 ラインの消去 100 点の2回ぶん)。端数は、キューに持ち越す(`AttackQueue` の `carry`。キューが空でなければ 200 点未満)。打ち消せなかった残りは、敵の HP へのダメージ。キューが空になったとき(はじめから空の場合を含む)は、端数を足した点数すべてがダメージ。時間が来ていない攻撃も打ち消せる。
  - 同じフレームで、敵を倒した(HP が 0)ときと敗北が重なったら、敵を倒したほうを優先する。
- **せり上がり:**
  - `rise_system` は、そのフレームに「ライン消去のない `Locked`」があったときだけ、時間が来た(残り時間 0)攻撃を取り出し、そのライン数だけ `BoardModel::add_line` で盤面へせり上がらせる(1 回の固定でのライン数に上限はない)。ライン消去のある固定では、せり上がらない(時間が来た攻撃は、次の消去のない固定まで残る)。穴の位置は、`add_line` が行ごとにランダムに決める。
  - せり上がりの前後で `BoardModel::check_top_out` が真(ブロックが最上段に届く、または押し出される)なら、`Defeated`(`DefeatCause::TopOut`)を付ける。せり上がりのあとに出たミノが置けなければ、いつもどおりブロックアウト(`DefeatCause::BlockOut`)。
  - 固定でミノの Entity は消えているので、せり上がりは、次のミノが出る `Set::Next` の前の `Set::Battle` で行う。
- **敗北:** `Defeated` は原因(`DefeatCause`: `BlockOut`・`LockOut`・`TopOut`)を持つ。`judge_system` は `Without<BattleJudged>` のプレイヤーを判定し、勝敗確定時に `BattleJudged` を付けて同じ戦闘での二重発火を防ぐ(`battle::reset_system` で外す)。敗北時は `Run::lost` で敗因とスコアを記録して `RunEnd` へ進む。勝ったときは `Run::won` で、階・倒した数・スコアの合計を進める。次は、取れるレリックがあれば `RelicReward`、なければ `Battle`(段階5b-2。`Relics::candidates` が空かで決める)。
- **能力値の式(`enemy/component.rs` の `EnemyStats::of(&EnemyConfig, floor, boss)`。係数は `enemy.toml` の12個。せり上がりまでの時間も敵の能力値なので `enemy.toml`):** `step = floor - 1`。
  - HP = `(1000 + 300 * step + 20 * step^2)`。ボスは 300%。
  - 攻撃の間隔 = `max(3000ms, (12000ms - 300ms * step))`。ボスは、(12000ms - 300ms * step) を 70% にしてから、下限(3000ms)を適用する。
  - 1回の攻撃のライン数 = `1 + step / 3`。ボスは +1。
  - せり上がりまでの時間 = 6000ms。ボスは 4000ms。
  - ボスは `floor % 10 == 0`(`Run::is_boss`、`BOSS_EVERY`)。ボスのデバフ(加速、画面を隠す、回転制限)は、まだない。`Enemy::is_boss()` を見て足す。
- **画面:** 文字は日本語(Noto Sans JP。`assets/fonts/`。ライセンスは同じフォルダの `OFL.txt`)。build のときに、既定のフォントを差し替える(`shared/layout.rs` の `install_font`。`Plugin::build` で呼ぶ。`include_bytes!` で埋め込む。フォントは日本語のサブセットで、作り方は `assets/fonts/README.md`)ので、各 `Text` は大きさだけを決める(`text_font`)。FLOOR・SCORE・LEVEL・LINES・NEXT・HP は、ゲームの用語として英語のまま。戦闘は、上端に帯(`FLOOR n` と `ボスまでn階` / `ボス戦`)、盤面の左に被弾予定のゲージ(下から、時間が来たライン(赤)、まだのライン(橙)。1 ライン = 盤面の 1 マスの高さ)、右半分に敵の領域(上から、攻撃バー、敵の見た目(プレースホルダーの四角。ボスは赤)と名前、HP バー)。ラン終了画面は、敗因・到達した階・倒した数・合計スコア。メニューとラン終了の決定は `menu_confirm`(Enter。ハードドロップのキーとは別にして、連打で飛ばさない)。
- **依存の向き:** `shared` ← `board` ← `mino` ← `next`。`score` は `core` と `shared` だけ。`run`(`shared`・`board`(`DefeatCause`))← `title`(`run`)。`run` ← `enemy`(`Run` の階とボス)← `battle`(`board`・`run`・`enemy`。`mino`・`next` には依存しない)。下の層から上の層への参照と循環は禁止。`battle` の system を `enemy` の `attack_system` の後ろに置く(`.after(attack_system)`)のように、フォルダをまたいで system を名指しする箇所は許す。
- **`Textures`:** `enemy/` は画像を使わない(プレースホルダーは色つきの四角)ので、`board/component.rs` のまま。enemy が画像を使うときに `shared/` へ移す。
- **テスト:** `tetrogue/tests/game/` に、`src/game/` と同じ構成(`run/`・`title/`・`enemy/`・`battle/` を追加)。`fixtures::title_app()`(`StatesPlugin` 付き、タイトルから)、`app()`(1階の戦闘中)、`battle_app(floor)`、`go`(State を進める)、`tap`(キーを押して離す)、`frame_held`(敗北のあとの盤面を、ラン終了へ進まないまま確かめる)。ランダムな結果(ミノの種類、せり上がりの穴の位置)に左右される検証は、ミノを固定するか、性質(1行に穴が1つ、など)で確かめる。
- **段階5への申し送り:**
  - 勝ったあとのカード選択は、段階5b-2のレリック獲得画面(`RelicReward`)と統合する(`CardSelect` などの State を挟む)。カードは `run/` に置く(レリックの `Relics` と同じ形)。
  - ルールの値(`LockDown`・`NextVisible`・`BoardSize`・`OffsetRate` など)は、プレイヤーの Entity の Component。カードとレリックの効果は、取ったときに持ち物へ記録するだけで、ルールの値は、戦闘の開始時に `EnterSet::Build` で、基準値と持ち物から作り直す(`relic_apply_system` の後ろに、カードとデバフの system を足す。observer の中では上書きしない)。ゴールドの累計は `Profile`(`save.toml`。`save/`)、このランで得た量は `Run.gold_earned`。ラン中のレリックは `Relics`(`run/component.rs` の Resource)。
  - 永続のレリックは、`EnterSet::Run` の `relics_setup_system` が `Profile` から `Relics` を作り直し(ランの最初の戦闘にだけ動く)、`Build` の `relic_apply_system` が効かせる。ランの最初の戦闘から効く(テストあり)。
  - ボスのデバフは、`Enemy::is_boss()` を見て、戦闘の開始時(`EnterSet::Build`)に `debuff/` がルールの値を修正する(`Set::Battle` に system は足さない)。
  - 能力値の式(`enemy.toml`)と `OffsetRate`(`battle.toml`)は、実機で遊んで調整する。

### 段階5aの実装(ゴールドと保存データ)

勝つと、敵に決めたゴールドを得る。ゴールドの累計と最高到達階は `save.toml` に残り、負けても消えない。使い道(永続のレリックの購入)は段階5d。

```text
game/
  save/     component.rs(Profile・VERSION)、store.rs(SaveStore: 保存先のアダプタ)、system.rs(observer)、plugin.rs
  shared/   message.rs に Event の `BattleWon { gold, reached_floor }`・`RunEnded { floor }`
  enemy/    EnemyStats に gold、Reward(倒したときのゴールド)。enemy.toml に base_gold・gold_per_floor・boss_gold_percent
  run/      Run に gold_earned(このランで得た量)。won(score, gold)
```

- **Profile:** `gold`・`best_floor`・`version`(フィールドは private。`earn`・`reach` が新しい値を返す。`earn` は飽和する)。項目が足りない `save.toml` は、足りない項目を既定値で補って読む(`#[serde(default)]`。`deny_unknown_fields` は付けない)。段階5dの永続のレリックは、ここに足す。`Plugin::build` で読んで Resource にする(画面が読む前に済ませる)。
- **ゴールドの式:** `(base_gold + gold_per_floor * step) * percent / 100`(ボスは `boss_gold_percent`、通常は 100。HP と同じく u128 で計算して飽和)。1階は 10、9階は 26、ボスの10階は 84。`enemy_spawn_system` が `Reward` を敵に付け、`judge_system` が読む。`boss_gold_percent` は 0 を拒否する(`base_gold` の 0 は許す)。
- **保存のきっかけ:** `judge_system` が、勝ちで `BattleWon`、負けで `RunEnded` を `commands.trigger` で出す。`save/` の observer(`battle_won_system`・`run_ended_system`)が `Profile` を更新して書く。`Message` にしないのは、`OnEnter(Battle)` で Message を空にするので、読まれる前に消えうるため。勝つたびに書くので、ランの途中で閉じても、それまでのゴールドは残る。到達した階は、勝てば次の階、負ければその階(`Profile::reach` は最高値だけ残す)。`battle/` は `save/` を参照しない(`shared` の Event だけ)。
- **保存先:** `SaveStore`(`File(PathBuf)` か `Memory`)。OS 標準の場所(`directories` クレートの `ProjectDirs::from("", "", "tetrogue")` の `data_dir()/save.toml`)を決めるのは、`main.rs` だけ(`SaveStore::os_default()` を `game::Plugin` の前に入れる)。`SaveStore` がなければ `Memory`(何も書かない)になるので、テストは本物の `save.toml` に触らない。書き込みは、同じフォルダの `save.toml.tmp` に書いて `sync_all` してから `rename` する(途中で落ちても壊れない)。フォルダがなければ作る。書き込みの失敗は、警告を出すだけで、ゲームは止めない(`bevy_log` の `warn!`。`bevy_log` は tetrogue の Cargo.toml だけで有効にする。`main.rs` は、警告が出るように、`DefaultPlugins` のあとに `os_default` を呼ぶ)。
- **`load` の戻り値:** `SaveStore::load` は `(Profile, SaveStore)` を返す。2つ目は、読んだあとに使う保存先で、普通は自分自身。壊れたセーブを `.broken` に退避できなかったときだけ `Memory` になる(元のファイルを、あとの保存で上書きして失う事故を防ぐため。保存先の切り替えを、読み込みの結果として1か所で返す)。読めた `Profile` は、`migrated` で版を今の版にそろえる(版の移行は、この1か所)。書き込みは `SaveStore::save`(失敗は警告だけ)。
- **壊れたセーブ:** 読めない、toml として壊れている、`version` が今の版より新しい、のとき、警告を出し、`save.toml.broken` に退避して、既定の値で始める(上書きで消さない。`.broken` が既にあれば上書きする)。退避に失敗したら、元のファイルを守るため、そのセッションは `SaveStore::Memory` に切り替える。
- **表示:** タイトルの右上に `GOLD n`、右下に `最高到達 FLOOR n`。戦闘の上部の帯の中央に `GOLD n`(累計)。ラン終了画面に `残るもの  +n GOLD`(このランの獲得量)。文字は、フォントのサブセットに入っている字だけを使う(増やすときは、`assets/fonts/README.md` の範囲を確かめる)。
- **テスト:** `tests/game/save/`。`fixtures::title_app()` は `SaveStore` を入れないので `Memory`。ファイルの読み書きは、`std::env::temp_dir()` 配下の一意なフォルダで確かめ、終わりに消す。`title_app_with(Some(SaveStore::File(..)))` で、ファイルへの保存を確かめる。`fixtures::TempDir`(一意な一時フォルダ。Drop で消すので、panic しても残らない)を、ファイルを使うテストが使う。`BattleWon`・`RunEnded` が1回だけ出ることは、テスト内の `add_observer` と Resource のカウンタで確かめる(勝ちと敗北が同じ更新のときは、勝ちだけ出る)。ルートで全メンバーをビルドすると、feature の統合で classic にも `bevy_log` が付く(classic のコードは変わらない)。`frame_held` は勝ちの直後に使わない(`judge_system` がもう一度勝ちと判定して `BattleWon` が二重に出る)。
- **依存の向き:** `shared` ← `save` ← `run`・`title`。`battle`・`enemy` は `save` を見ない。

### 段階5b-1の実装(ルールの仕組み: SRS・7種1巡・Hold・色・ゴースト)

レリックで開放するルールを、先に仕組みとして入れた。既定値は古典ルールのままで、見た目が変わるのは、ゴーストを出さない点と、ミノが同じ灰色になる点だけ。レリック・獲得画面・State の追加・`Profile` の変更は段階5b-2(`RelicKind`・`relic/`・`Relics`・`relic.toml`・`AppState::RelicReward`・帯の表示・永続レリックの適用)。

```text
game/
  core/services/  rotation/srs.rs(SrsRotation)、spawn/seven_bag.rs(SevenBagSpawn)、hold.rs(Hold)。NEXT_LEN は spawn/mod.rs へ移した
  core/models/    mino.rs に MinoState::Hold { locked }
  mino/           component.rs に RotationRule・GhostVisible・LockDown::apply
  next/           component.rs に SpawnRule
  board/          component.rs に MinoColors、Display::of・Display::of_cell
  hold/           component.rs(HoldEnabled・HoldPanel)、system.rs(hold_system・unlock_system・rule_setup_system)、view.rs(HOLD の枠・ホールド中のミノ)、plugin.rs、mod.rs
config/           control.toml に hold = ["ShiftLeft", "KeyC"]
```

- **ルールの Component の一覧(値の Component に揃える。付け外しの印にしない)。** 既定値は、各関心事の `rule_setup_system`(`On<Add<Player>>`)が付ける。フィールドは private で、`new` とアクセサを持つ。

  | Component | 置き場 | 値 | 既定 |
  | --- | --- | --- | --- |
  | `RotationRule` | `mino/` | enum `Normal` / `Srs` | `Normal` |
  | `GhostVisible(bool)` | `mino/` | ゴーストを出すか | 偽 |
  | `LockDown` | `mino/` | 回数と猶予 | 0・0 |
  | `SpawnRule` | `next/` | enum `Random` / `SevenBag` | `Random` |
  | `NextVisible` | `next/` | 表示する Next の数 | 0 |
  | `HoldEnabled(bool)` | `hold/` | ホールドできるか(偽なら HOLD の枠も作らない) | 偽 |
  | `MinoColors(bool)` | `board/` | 種類ごとの色で描くか(偽なら全ミノが同じ灰色) | 偽 |
  | `ScoreTable` | `board/` | 点数表 | 既定定数 |

  段階5b-2で、`relic` が戦闘の開始時(`EnterSet::Build`)に、持っているレリックから、レリックが持ち主の7つの値をまとめて書くようにした(下の「段階5b-2の実装」)。カードやデバフの修正は、同じ `Build` の中で、レリックのあとに足す。ルールの値が戦闘中に変わることはない(描画の Entity と待ち行列は、戦闘の開始時の値で作る。`SpawnRule` を変えたときは、次の戦闘から効く)。
- **`Display::of(kind, &MinoColors)`:** 色の選び方はここ1か所。盤面のセルは `Display::of_cell(cell, &MinoColors)`(せり上がりと空きは設定によらない)。ミノの Entity の `Display` は、出現時に `MinoColors` から決まるので、Next・Hold の描画も同じ色になる。ゴーストも `of` の色を薄くする。色なしの灰色(0.75)は、せり上がり(0.5)より明るい。
- **SRS(`SrsRotation`):** ガイドラインの壁蹴りの表(J・L・S・T・Z 共通と I)を、向きの組(`from`, `to`)ごとに1つの表にした。表は y が上向きなので、ミノの座標(行は下向きに増える)に直すとき、行は `y` を引く。O はその場だけ。180度回転は壁蹴りなし(`NormalRotation` と同じ)。`rotate_system` が `RotationRule` を match して選ぶ。
- **7種1巡(`SevenBagSpawn`):** `supply` が7種の袋(ランダムな鍵の `BTreeMap` で並べ替える。`mut` なし)、`fill_next` は `spawn::fill_with`(`spawn/mod.rs`) で袋ごとに足し、`next` は `RandomSpawn::next` に任せる。待ち行列は袋の連なりなので、先頭から7個ごとに全種がそろう。`refill_system`・`spawn_system` が `SpawnRule` を match して選ぶ。
- **Hold(`Hold`、`MinoState::Hold { locked }`):** 初回は操作中のミノを `Hold { locked: true }` にし、次のミノは Next から出る。ホールド中のミノがあれば入れ替え、出るミノは盤面から決めた出現位置に北向きで置く(`lock_time` などは 0。ルールの値は呼ぶ側が適用する)。`locked` の間は何もしない。固定(`Locked`)のとき `unlock_hold` で解除する。
- **ロックダウンの適用は1か所:** `LockDown::apply(mino)` が、出たミノ(move 状態)を `LockDown` の値で作り直す(`timer` は `time` で始め、`last_rotation` は残す)。Next から出るとき(`spawn_system`)も、Hold から出るとき(`hold_system`)も、これを使う。
- **`hold/` の system:** `hold_system`(`Set::Lock` の中で `lock_system` の後ろ。`control.hold` のキー、`HoldEnabled` が真のとき。ホールドしたら `Shift::cut`(DCD)を呼ぶ。ハードドロップと同時押しなら、`lock_system` がミノを消すので、ホールドは起きない(ハードドロップ優先)。入れ替えて出たミノは、操作と重力のあとに出るので、そのフレームでは動かず、DCD もそのフレームの時間で削られない)、`unlock_system`(`Set::Next`。`Locked` を読む)。`Without<Defeated>`。出たミノのブロックアウトは、`Set::FallCheck` の `defeat_system` が確かめる(`SpawnCheck`・`OperateCheck` も同じ system)。`gravity_system` は `MinoState::Move` が存在するときだけ重力タイマーを進める。
- **点数表(`ScoreTable`):** 基礎点・スピン点・パーフェクトクリア点・コンボ点・B2B 倍率(`b2b_percent`)の6つの値を、`ScoreTable`(`core/models/score_board.rs`。Copy。フィールドは非公開で、`ScoreTable::new` とアクセサ。`Default` は既定定数)にまとめた。`ScoreBoard` は `table: ScoreTable` を持ち(`Default` は `ScoreTable::default()`)、`with_table(table)` で差し替え、`table()` で読む。`Placement::clear` は `table` を丸ごと引き継ぐ。`ScoreBoard` は `spin: Option<MinoKind>` も持つ(`PlacementService::clear` の `spin: Option<&Mino>` から記録する。`check_spin` は bool で、`lock_system` が `is_spin.then_some(&mino)` で渡す)。
  - プレイヤーのルールの値として `ScoreTable` を持つ(`board/` の `rule_setup_system` が、`Player` の追加で既定値を付ける)。得点板を作り直すのは `board/` の `reset_system` なので、ルールの値も `board/` に置く(`BoardSize` と同じ)。`score/` は HUD の描画だけ。`reset_system` が戦闘の開始時に `ScoreBoard::default().with_table(*table)` で作る。点数表を変えるカードは、`ScoreTable` の値を書き換える(段階5c)。
- **消える行(`Board` の `clear_threshold`):** 行が消える条件は盤面のデータで持つ。行の 0 以外のセルの数が `clear_threshold` 以上なら、その行が消える(既定は幅。`Board::new`・`from_rows` が幅にする。`with_clear_threshold` で値から値に変える。範囲は 1 以上、幅以下で、外れたら `assert!`)。判定は `Board::clear_rows`(消える行の番号を返すアクセサ)の1か所だけで、`BoardModel::clear_line`(消去)、`Placement::clear`(ライン数)、`lock_system`(`Locked::rows`)が使う。閾値は `clear_line`・`add_line` で保たれ、`Placement::lock` も引き継ぐ。閾値を変えるカードは段階5c。
- **HOLD の枠(`hold/view.rs`):** 盤面の左、被弾予定のゲージの左に、盤面の上端にそろえて置く(`layout::left_panel`。ゲージの幅は `GAUGE_SPACE`)。`HoldEnabled` が偽なら、`OnEnter(Battle)` の `EnterSet::View` で作らない。枠の見出しの定数(`HEADER` など)と `MINI_CELL` は、`next/` と共有するので `shared/layout.rs` に移した。ホールド中のミノの描画は `hold_mino_system`。`look.update(*mino, 0)` を呼ぶ: `mino_system`・`next_system` と同じ `Look` で変化を見るため。呼ばないと、出現位置から動かさずにホールドして戻したとき、`mino_system` が「前と同じ」と見なして、枠の位置のまま戻らない(テストあり)。
- **ゴースト:** `GhostVisible` が偽なら `ghost_system` が隠す(Entity は作る)。
- **依存の向き:** `shared` ← `board` ← `mino` ← `next`、`mino` ← `hold`(`hold` は `next` を見ない。`next` も `hold` を見ない)。`hold` は `board`(`Player`・`Defeated`)、`mino`(`LockDown`・`Shift`・`Look`・描画の関数)、`core`、`shared` を使う。
- **テスト:** `tests/game/hold/`(`component`・`system`・`view`)と、各関心事のテスト。段階5b-1では `fixtures::battle_app_with_rules(|player| ...)` が、戦闘を作ってから、プレイヤーにルールの Component を入れ、戦闘を作り直した(段階5b-2で、レリックが毎戦闘ルールの値を上書きするようになったので、`battle_app_with_relics`・`battle_app_with` に置き換えた)。描画の Entity と待ち行列は、戦闘の開始時と最初の更新で作られるため。操作だけを確かめるテストは、`insert` や値の書き換えだけでよい。

### 段階5b-2の実装(レリック: 獲得画面・永続の適用)

戦闘に勝つたびに、レリックを1つ提示され(取る / 取らない)、ルールを開放できる。永続のレリック(`Profile.relics`。書くのは段階5d)は、ランの最初の戦闘から効く。

```text
game/
  shared/   config.rs に RelicKind・RelicConfig。schedule.rs に AppState::RelicReward・EnterSet::Build。layout.rs にメニューの色(SELECTED_COLOR・NORMAL_COLOR)
  run/      component.rs に Relics(Resource)、system.rs に relics_setup_system、view.rs に帯の下のレリックの略号(relic_label)
  relic/    component.rs(Offer・Decision・RewardMenu・RewardItem)、system.rs(relic_apply_system・offer_system・reward_system)、view.rs(獲得画面)、plugin.rs、mod.rs
  battle/   system.rs の judge_system が、勝ったあとの遷移先を RelicReward / Battle から選ぶ
  save/     component.rs の Profile に relics(BTreeMap<RelicKind, u32>)
config/     relic.toml、control.toml(menu_up・menu_down から W・S を外した)
```

- **`RelicKind`(`shared/config.rs`、`RelicConfig` の隣):** 7種(`Srs`・`LockDown`・`Hold`・`Next`・`SevenBag`・`Ghost`・`Color`)。`ALL` が画面に出す順。保存名は `#[serde(rename_all = "snake_case")]` で固定した(`lock_down`・`seven_bag` など)。表示用の文字(名前・説明、帯の略号)は shared に置かず、画面側の関数(`relic/view.rs` の `relic_name`・`relic_description`・`relic_change`、`run/view.rs` の `relic_label`)。`RelicKind::LockDown` は、`mino` の `LockDown`(Component)と紛らわしいので、常に `RelicKind::` を付けて書く(`use RelicKind::*` はしない)。
- **`RelicConfig`(`relic.toml`):** `lock_down_max`(6)・`next_max`(6)・`lock_time_ms`(500)・`lock_resets_per_stack`(3)。`parse` が、上限は1以上、`next_max` は `NEXT_LEN` 以下、猶予は 0 より大きく 60000 以下、`lock_resets_per_stack * (lock_down_max - 1) + 1` が `u32` に収まること、を確かめる(外れたら panic)。**上限は `RelicConfig::limit(kind)` だけが返し**(ロックダウンと Next は設定の値、ほかは1)、**ロックダウンの式は `RelicConfig::lock_down(n) -> (u32, Duration)` だけが持つ**(0個なら古典ルールの 0・0、1個以上なら機会 `resets_per_stack * (n - 1) + 1`・猶予 `lock_time_ms`)。`relic_apply_system` と獲得画面の表示が、どちらもこれを使う。数(15、16 など)はコードに書かない。`lock_down` は値(機会の数と猶予)を返し、`LockDown` の Component は `relic_apply_system` が `LockDown::new` で作る(`shared` は `mino` を使わない)。
- **`Relics`(`run/component.rs` の Resource):** ラン中の持ち物(種類ごとの数。永続を含む)。フィールドは private で、`count(kind)`・`add(kind) -> Self`・`candidates(&RelicConfig) -> Vec<RelicKind>`(持っている数が上限未満のもの。`ALL` の順)・`permanent(&Profile, &RelicConfig)`(永続のレリックから作る。上限で切る)。`Run` のフィールドではなく、別の Resource(プレイヤーの Entity にも持たせない。ラン単位の記録)。`Plugin::build` で `init_resource`(空)し、`EnterSet::Run` の `relics_setup_system` が、ランの最初の戦闘で毎回 `Profile` から作り直して上書きする(前のランで取ったものは消える)。**勝ったあとの遷移(獲得画面を出すか)と獲得画面の提示は、どちらも `candidates` を使う**。
- **`relic_apply_system`(`EnterSet::Build`):** `Relics` から、レリックが持ち主の7つの値(`RotationRule`・`SpawnRule`・`HoldEnabled`・`GhostVisible`・`MinoColors`・`LockDown`・`NextVisible`)を、毎戦闘まるごと作り直して insert する。持っていなければ、古典ルールの値(observer の既定値と同じ。テストで固定した)。`ScoreTable`・盤面の閾値・`BoardSize` などには触れない。ルールの値の持ち主はレリックだけで、カード・デバフ(5c・5e)が同じ値を制限・変更するときは、`Build` の中でレリックのあとに、修正する(別の Component を重ねる方針は、`Build` に一本化したので採らない)。
- **獲得画面(`AppState::RelicReward`。`InRun` に含める):**
  - `judge_system` が、勝ったとき、`Relics::candidates` が空なら `Battle`(2回の更新で次の階の戦闘。判定の更新が1回目、遷移の更新が2回目)、空でなければ `RelicReward` へ予約する(`ALLOW_SAME_STATE_TRANSITIONS = false` は残す)。`BattleWon`・`RunEnded`・`BattleJudged` は変えない。勝ちと敗北が同時のときも、勝ちが優先(`Defeated` は、次の戦闘の `EnterSet::Player` で外れる)。
  - `OnEnter(RelicReward)` で、`offer_system` が候補から `rand` で1つ選び、`Offer` と `RewardMenu` を持つ Entity を作り(`DespawnOnExit(RelicReward)`)、`reward_setup_system` がその Entity を画面(UI)にする(`.chain()`)。テストが `Offer` を差し替えられるように、提示は Component に持たせる。
  - 画面(`relic/view.rs`): 見出し「レリック獲得」、名前、説明、変化(例: 「Next 表示 1 → 2」「ロックダウン やり直し 0 → 3 回」。ロックダウンが0個のときは「やり直し なし → 0 回」。重ねられないものは「なし → あり」)、メニュー「取る」「取らない」。メニューの操作と見た目は、title の `Menu` を写した(2択の小さな Component `RewardMenu`。共通化は、3つ目の画面(5c のカード選択)が出てから考える)。
  - `reward_system`: 上下(`menu_up`・`menu_down`)で選び、決定(`menu_confirm`)で、「取る」なら `Relics::add` して、どちらも `Battle` へ進む。`RelicReward → Battle` は `InRun` が変わらないので、プレイヤーの Entity は残り、`EnterSet::Run` は動かない。
  - **メニューのキーは、戦闘の操作のキーと重ならない:** `menu_up`・`menu_down` から `KeyW`・`KeyS` を外した(戦闘のハードドロップとソフトドロップの連打で、獲得画面の選択が動かないため)。重ならないことは、`tests/game/shared/config.rs` で確かめる。
  - 文字は、フォントのサブセットに入っている字だけ(`assets/fonts/README.md`)。
- **帯の表示(`run/view.rs`):** 持っているレリックを略号で、帯の下の1行に出す(SRS、LD×n、HOLD、NEXT×n、7BAG、GHOST、COLOR。持っていなければ行を作らない)。帯の中ではなく別の行にしたのは、最大の「SRS LD×6 HOLD NEXT×6 7BAG GHOST COLOR」が、FLOOR・GOLD・ボスまでの階数とぶつからないようにするため。`run` は `Relics` を読むが、`relic` は見ない(`Relics` が `run/` にあるため、向きは `relic` → `run`)。
- **`Profile.relics`(`save/`):** 永続のレリックの種類ごとの数(`BTreeMap<RelicKind, u32>`、`serde(default)`。toml では最後に置く)。段階5b-2では読むだけ(`relic_count`)。書くのは段階5d。**移行の注意:** `RelicKind` を改名するときは `#[serde(alias = "旧名")]` を足す。消すときは variant を残して `ALL` から外す(variant を消すと、古いセーブの読み込みが失敗する)。知らない variant を含む `save.toml` は、`Profile` 全体が読めず、`.broken` に退避されて既定値で始まる。形式を変えるときは `VERSION` を上げて `migrated` で移行する。
- **Hold の表示:** ホールドが使用済み(`locked`)の間は、HOLD 枠のミノを暗く(`LOCKED_ALPHA`)描く。操作中に戻ったミノの色は、`mino_system` が元に戻す。
- **依存の向き:** `relic` → `run`・`mino`・`next`・`hold`・`board`・`shared`(`save` は見ない。`Profile` を読むのは `run` の `relics_setup_system`)。`run` は `relic` を見ない。`battle`(`judge_system`)は `run`(`Relics`)と `shared`(`RelicConfig`)を読む。
- **テスト:** `tests/game/relic/`(`component`・`system`・`view`)。`fixtures::battle_app_with_relics(&[(RelicKind, u32)])` は、`Relics` を入れて戦闘を作り直す(`go(Battle)`)。`battle_app_with(relics, |player| ...)` は、レリックが持ち主でない値(`ScoreTable`・`GravityInterval` など)も入れる。レリックが持ち主の値を `insert` しても、戦闘の開始時に作り直されるので、持ち物(`Relics`)で表す。`fixtures::win`(獲得画面に入るまで)・`win_and_take`・`win_and_skip`(獲得画面で決めて、次の階の戦闘に入るまで)・`set_offer`(提示の差し替え)・`profile_with_relics`(永続のレリックを持つ `Profile`。`toml` から作る)・`all_but`(1種類だけ取れる持ち物)。
- **ロックダウンの最下行の更新(`MinoState::Move` の `lowest`・`count_max`。段階5b-2、レリックとは別のコミット):** ガイドラインの、ミノが最下行を更新したら(これまでより下の行に着いたら)やり直しが戻る規則を入れた。
  - `MinoState::Move` に、これまでに到達した最下行 `lowest`(`Mino::index` の `i`。下が正)と、`count` の出現時の値 `count_max` を持たせた。`LockDown::apply` が `lowest = index.i`、`count_max = self.count` を入れる(Next から出るときも、Hold から出るときも)。`RandomSpawn::next`・`Hold::hold` が作るミノ(古典ルール)は、`lowest` が出現した行、`count_max` が 0。
  - `MinoModel::fall`・`soft_drop` の共通の実装(`shifted`)が、下へ動いて `index.i > lowest` になったとき、`lowest` を更新し、`count` を `count_max`、`timer` を `lock_time` に戻す。重力(`gravity_system`)にも、ソフトドロップにも、`sdf = 0` の着地までの落下にも効く(どれも `fall` を通る)。`tetris_core` の trait は変えない(`fall`・`soft_drop` の doc に書いた)。
  - ロックダウンなし(回数 0・猶予 0)なら、戻す値が同じなので、何も変わらない(テストで固定した)。ハードドロップは、落としたあとに `lock_down` で `count` を 0 にするので、戻しの影響を受けない。
  - **ガイドラインとの差:** 基準は、ミノの左上の行(`index.i`)。回転(SRS の下向きの壁蹴りを含む)と、左右・上への動きでは、最下行を更新しない(下へ蹴って下の行に着いても、やり直しは戻らない。回転は `index.i` を `Mino::new` で書き換えるだけで、`shifted` を通らないため)。ガイドラインは、どんな動きでも最下行を更新すれば戻す。classic は、最下行で戻さない(6章)ので、最下行を更新しない操作の挙動だけが classic と同じ。
