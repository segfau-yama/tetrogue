//! 複数のデータ型にまたがるルール。
//! 使うデータ型を各エンジンが `type` で指定し、データ型ごとに引数で受け渡す。
//! トレイトは互いに独立していて(スーパートレイトにしない)、
//! 他のトレイトの機能が必要なときは、具象側で組み合わせる。
pub mod collision;
pub mod game_over;
pub mod hold;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
pub mod supply;
