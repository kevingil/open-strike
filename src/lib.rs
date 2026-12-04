#[cfg(all(target_arch = "wasm32", feature = "dynamic_bevy"))]
compile_error!(
    "wasm32 cannot link bevy_dylib. Build the browser client with --no-default-features --features web."
);

pub mod game;
