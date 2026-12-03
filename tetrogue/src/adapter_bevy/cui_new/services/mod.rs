//! `adapter_bevy::core::services` の型を Cui の型で使えるようにした services。
mod collision;
mod cui_services;
mod game_over;
mod gravity;
mod hold;
mod minos;
mod placement;
mod rotation;
mod spawn;
mod spin;
mod turn;

pub use cui_services::CuiServices;
pub use gravity::fall;
pub use minos::{join, split};
pub use rotation::{CuiRotationService, RotationRuleService};
pub use turn::{Turn, finish_turn};
