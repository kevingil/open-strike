pub mod animation;
pub mod player;
pub mod player_model;
pub mod player_shooting;
pub mod skins;

pub mod input;

pub mod movement;

pub mod presentation;

#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub mod contact_diagnostics;
