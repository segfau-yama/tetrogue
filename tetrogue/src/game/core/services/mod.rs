//! サービスはルール。サブフォルダには、規則の種類で差し替えるルール(rotation、spawn)と、1つのデータ型で完結する動き(logic)を置く。
//! 差し替えない規則の型は `Collision` のように、差し替える規則の型は `NormalRotation` のように名づける。
//! `logic` の型は、データ型の名前に `Service` を付けて名づける(`MinoService`・`BoardService`・`ScoreBoardService`)。付けないとデータ型と名前がぶつかるため。
pub mod collision;
pub mod game_over;
pub mod hold;
pub mod logic;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
