//! 枠を描く `Material2d`。見た目だけで、ゲームの状態には触れない。
//! 調整値は `view::effect`、シェーダーは `assets/shaders/` にある。
mod frame;

pub use frame::FrameMaterial;
