//! `adapter_bevy::core::services` の型を Cui の型で使えるようにした services。
mod cui_services;
mod gravity;
mod hold;
mod placement;
mod rotation;
mod spawn;
mod turn;

pub use cui_services::CuiServices;
pub use gravity::fall;
pub use rotation::{CuiRotationService, RotationRuleService};
pub use turn::finish_turn;
