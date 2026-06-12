# 3
## 3.1について
- 3.1はNext ComponentをMino Entityに付与するほうがECS的に正しい気がする
- プログラムの可読性的にStateは最小限に抑えたほうがどのエンティティにコンポーネントが付与されて、削除されるかがわかりやすいと思う

## 3.2について
- 3.2もHold ComponentをMino Entityに付与するほうがECS的に正しい気がする
- keyEventを検知してHold ComponentをMino Entityに付与し、元々Hold Componentがあった場合は削除するといった処理の方が可読性が上がると思う。

## 3.3について
- GravityはComponentとして持たせたほうが良いと思うが、どのEntityに付与するかは未定。盤面が空間として重力を持つという考え方からBoard Entityに付与するのが正しいと思う。

## 3.4について
- ActiveMinoでもいいが、Activeで伝わると思う。また、ActiveのほうがComponentとして再利用がしやすいと思う

# 4
## 4.1について
- 単一責任の原則からPlayerStateEntityは不要だと思う。AttackQueueはEntityとして管理し、Hold, NextもComponentとしてミノに付与して管理するほうがECS的に正しいと思う
- LockDownもComponentにしてミノに付与するのが良いと思う
- Player Componentもミノに付与するのが正しいと思う。Nextから相手のブロックを奪うアイテムなどがあった場合、入れ替えが簡単で汎用性的に良いと思う
- 
## 4.2について

## 4.3について
- AcceptedMoveはいらない。MoveはMoveEventを検知し、更新する
- Minoの生成はMinoKindとDirectionをsystemのクエリで受信し、match文でMinoKindとDirectionから一時的なMatrixを生成する関数を使い回す方法を取りたい。
- Board Entityとの合成はBoardのMatrix Componentを更新する際に行う。
- 合成はMino EntityのPosition Componentと一時的なMatrixを生成する関数を使って位置を確定する。

# 全体
- ComponentとEntityの使い分けはECSの基本原則に従うべき
- Componentへの命名はMatrix, Position, Rotationなど再利用可能な名前にする。ただし、Minoの種類などに関しては、MinoKindのEnumをKind Componentに内蔵することによって再現する
- Component, Systemは単一責任を意識し、分割できそうな場合は分割する

# ネガティブプロンプト
- Componentの命名をMinoMatrixやActiveMino, BoardMatrixなど再利用が難しい名前にする。
- ECSの基本原理から外れ、ComponentをEntityとして扱う
- 同じ働きをするComponentをEntityに付与する。例:ミノの種類を格納するKind Componentとミノの種類に対応する行列を格納するMatrix ComponentをEntityに付与して使用する
-
