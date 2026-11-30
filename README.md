# 行いたいリファクタリング。どちらかにしたい
## 目的
最終的に作りたいのはローグライクテトリス。最初は通常のルールだが、SRSの追加や、ミノの追加、Tスピンのスコアアップなどでスコアが大きくなるのを楽しむゲーム。
ルールの追加をsystemの開始、停止で表すか、Componentの着脱で表すか検討中
## 案A
1. systemsで使うcore/servicesの定義をnormal_rotationやsuper_rotationのように複数のルールに対応できるように作りたい。BevyServicesを廃止したい
```rust
// 現状のコード
impl RotationService for BevyServices {}
```

```rust
// 行いたい実装
impl RotationService for BevyNormalRotationService {}
impl RotationService for BevySuperRotationService {}
```

2. BevyNormalRotationService, BevySuperRotationServiceを呼び出すsystemは停止、再起動などを行い、ルールの変更に対応できるようにする

## 案B
1. SRSを表すcomponentと通常の回転を表すコンポーネントを付け外しして、ルールの変更に対応できるようにする

