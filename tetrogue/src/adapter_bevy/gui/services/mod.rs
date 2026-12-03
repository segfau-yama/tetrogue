//! `adapter_bevy::core::services` の型を Gui の型で使えるようにした services。
mod gravity;
mod gui_services;
mod hold;
mod rotation;
pub mod stats;
mod turn;

pub use gravity::fall;
pub use gui_services::GuiServices;
pub use rotation::{GuiRotationService, RotationRuleService};
#[cfg(test)]
pub use stats::lock_result;
pub use turn::{FinishedTurn, finish_turn};
