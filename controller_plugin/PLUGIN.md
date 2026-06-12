# ControllerPlugin
## 仕様
## 処理順番
### Startup
- 引数からController Resourceを受け取る
- Control構造体の要素は以下の通りの役割を持つ
    - input: キー入力の可否
    - keys: KeyCodeの配列
    - das: delayed auto shift(先行入力なしの場合のキー入力待機時間)
    - arr: auto repeat rate(das後のキー入力待機時間)
    - dcd: das cut delay(dasをカットする時間。tetris world ruleを参照)
    ```rust
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Control {
        preinput: bool,
        input: bool,
        keys: Vec<KeyCode>,
        das: Timer,
        arr: Timer,
        dcd: Timer,
    }
    ```
- Controller Resourceの例は以下の通り
    ```rust
    #[derive(Resource)]
    enum Controller {
        Left(Control),
        Right(Control),
        SoftDrop(Control),
        HardDrop(Control),
        RotateCw(KControl),
        RotateCcw(Control),
        RotateHalf(Control),
        Hold(Control),
        Quit(Control),
    }
    ```
### Update
#### input_system
- Controller Resourceを元に入力処理を行う。
    - `MessageReader<KeyboardInput>`を受け取りinput.key_codeとControllerのキー入力を比較して、操作を判別する
    - DCDのタイマーはplugin呼び出し先のsystemで管理する
    - DCDのタイマーがis_finishになった場合は、preinputをtrueにする
    - 対応するキー入力がjust_pressedかつDCDのis_finishがfalseの場合、DASのTimerを開始する。
    - 対応するキー入力がjust_pressedかつDCDのis_finishがtrueの場合、ARRのTimerを開始する。
    - DASのis_finishがtrueの場合、ARRのTimerを開始する。
    - 対応するキー入力がjust_releasedの場合、全てのTimerをresetし、inputをfalseにする。
    - DAS, ARRのタイマーが起動中はinputをtrueにする。
## 参考
- https://docs.rs/bevy/latest/bevy/index.html
- https://bevy-cheatbook.github.io/introduction.html

## 追記
- 複雑化しないように徐々に実装する。
- コードや構造が難読化した場合報告する。
