//! 描画の Entity に付ける Component。見た目(`Display`)、盤面(`Field`・`Cell`)、HUD、ミノの反映済みの印(`Look`)、ゴースト、
//! 動きを表す汎用のもの(`Smooth`・`Lifetime`・`Fade`・`Scale`・`Velocity`・`Trauma`)。動かす system は `systems/animation.rs`。
mod board;
mod display;
mod fade;
mod ghost;
mod hud;
mod lifetime;
mod look;
mod scale;
mod smooth;
mod trauma;
mod velocity;

pub use board::{Cell, Field};
pub use display::Display;
pub use fade::Fade;
pub use ghost::Ghost;
pub use hud::{GameOverCover, ResultLog, ScoreText};
pub use lifetime::Lifetime;
pub use look::Look;
pub use scale::Scale;
pub use smooth::Smooth;
pub use trauma::Trauma;
pub use velocity::Velocity;
