use bevy::prelude::*;
use open_strike::game;

fn main() {
    let mut app = App::new();
    #[cfg(not(feature = "web"))]
    app.add_plugins(DefaultPlugins);
    #[cfg(feature = "web")]
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Open Strike".into(),
            canvas: Some("#bevy".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            resolution: bevy::window::WindowResolution::new(1280.0, 720.0),
            ..default()
        }),
        ..default()
    }));
    app.add_plugins(game::game::GamePlugin).run();
}
