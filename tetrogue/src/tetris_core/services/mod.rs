//! 複数のモデルにまたがるルール。
//! 使うモデルの型を各エンジンが `type` で指定し、モデルごとに引数で受け渡す。
//! トレイトは互いに独立していて(スーパートレイトにしない)、
//! 他のトレイトの機能が必要なときは、具象側で組み合わせる。
pub mod collision;
pub mod game_over;
pub mod hold;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
