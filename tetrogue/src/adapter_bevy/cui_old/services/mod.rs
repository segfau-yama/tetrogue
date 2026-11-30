//! `adapter_bevy::core::services` の型を Cui の型で使えるようにした services。
mod cui_services;
mod hold;
mod placement;
mod spawn;
mod turn;

pub use cui_services::CuiServices;
pub use turn::finish_turn;
