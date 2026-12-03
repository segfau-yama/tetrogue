//! 描画の Entity に付ける、動きを表す汎用の Component。動かす system は `systems/animation.rs`。
mod fade;
mod lifetime;
mod scale;
mod smooth;
mod trauma;
mod velocity;

pub use fade::Fade;
pub use lifetime::Lifetime;
pub use scale::Scale;
pub use smooth::Smooth;
pub use trauma::Trauma;
pub use velocity::Velocity;
