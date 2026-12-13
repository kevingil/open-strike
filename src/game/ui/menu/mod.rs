use crate::game::{
    config::{GameConfig, GameMode, MapId},
    GameState,
};
use bevy::prelude::*;
#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub mod debug_widgets;
#[cfg(any(debug_assertions, feature = "dev-tools"))]
mod diagnostics;
pub mod friends_drawer;
mod glass;
pub mod home_scene;
pub mod home_tab;
pub mod inventory_tab;
mod loadout_scene;
pub mod loadout_tab;
pub mod nav_bar;
pub mod play_tab;
pub mod scene_definition;
pub mod settings_tab;
mod start_button;
pub mod style;
pub mod text_field;
#[derive(States, Default, Clone, Eq, PartialEq, Debug, Hash)]
pub enum MenuTab {
    #[default]
    Home,
    Inventory,
    Play,
    LoadOut,
    Settings,
}
pub use crate::game::config::{PlayerLoadout, PlayerSettings, WeaponId};
#[derive(Component)]
pub(super) struct MenuPage(pub MenuTab);
pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(any(debug_assertions, feature = "dev-tools"))]
        diagnostics::install(app);
        app.init_state::<MenuTab>()
            .add_systems(OnEnter(GameState::MainMenu), reset_menu)
            .add_systems(Update, (show_pages, style::apply_fonts))
            .add_plugins((
                glass::MenuGlassPlugin,
                nav_bar::NavBarPlugin,
                home_scene::HomeScenePlugin,
                home_tab::HomeTabPlugin,
                play_tab::PlayTabPlugin,
                inventory_tab::InventoryTabPlugin,
                loadout_tab::LoadoutTabPlugin,
                text_field::TextFieldPlugin,
                friends_drawer::FriendsDrawerPlugin,
                settings_tab::SettingsTabPlugin,
            ));
    }
}
fn reset_menu(mut config: ResMut<GameConfig>, mut next: ResMut<NextState<MenuTab>>) {
    if !config.mode.scored() || !MapId::PLAYABLE.contains(&config.map) {
        config.mode = GameMode::TeamDeathmatch;
        config.map = GameConfig::default().map;
    }
    next.set(MenuTab::Home);
}
fn show_pages(
    state: Res<State<GameState>>,
    tab: Res<State<MenuTab>>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut pages: Query<(&MenuPage, &mut Node)>,
) {
    if state.is_changed() || tab.is_changed() {
        *elapsed = 0.;
    }
    *elapsed = (*elapsed + time.delta_secs()).min(0.32);
    let slide = (1. - *elapsed / 0.32).powi(3);
    for (page, mut node) in &mut pages {
        node.display = if *state.get() == GameState::MainMenu && page.0 == *tab.get() {
            node.margin.left = Val::Px(-32. * slide);
            Display::Flex
        } else {
            Display::None
        };
    }
}
