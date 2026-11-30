//! `adapter_bevy::core::services` の型を Gui の型で使えるようにした services。
mod gravity;
mod gui_services;
mod hold;
mod placement;
mod rotation;
mod spawn;
pub mod stats;
mod turn;

pub use gravity::fall;
pub use gui_services::GuiServices;
pub use rotation::{GuiRotationService, RotationRuleService};
pub use stats::lock_result;
pub use turn::finish_turn;
