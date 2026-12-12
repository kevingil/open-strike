pub mod config;
pub mod cursor;
pub mod equipment;
mod finishes;
pub mod game;
pub mod level;
pub mod map;
pub mod math;
pub mod player;
pub mod shooting;
pub mod ui;
pub mod window;

pub use config::GameConfig;
pub use game::GameState;
pub use map::MapSystemPlugin;

pub mod bots;
pub mod matchplay;
pub mod weapons;

pub mod assets;

#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub mod debug;
pub mod hub;
pub mod local;
pub mod net;
#[cfg(any(debug_assertions, feature = "dev-tools", feature = "web"))]
pub mod probe;

/// Compile out diagnostic overrides in shipping builds.
pub(crate) fn dev_flag(name: &str) -> bool {
    cfg!(any(debug_assertions, feature = "dev-tools")) && std::env::var_os(name).is_some()
}
pub mod sound_library;
