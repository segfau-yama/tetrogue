//! 複数のモデルにまたがるルール。
//! 使うモデルの型を各エンジンが `type` で指定し、モデルごとに引数で受け渡す。
//! トレイトは互いに独立していて、使う側が
//! `T: PlacementService + SpawnService + HoldService` のように組み合わせる。
pub mod hold;
pub mod placement;
pub mod rotation;
pub mod score;
pub mod spawn;
pub mod spin;
