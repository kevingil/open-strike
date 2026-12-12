use super::{start_button::StartButtonMaterial, style::*, MenuPage, MenuTab};
use crate::game::hub::{HubHealth, HubSession};
use crate::game::{
    config::{GameConfig, GameMode, MapId},
    GameState,
};
use bevy::prelude::*;
pub struct HomeTabPlugin;
#[derive(Component)]
struct ProfileName;
#[derive(Component)]
struct HomeMatch;
#[derive(Component)]
struct ProfileLine;
impl Plugin for HomeTabPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (profile_labels, match_label))
            .add_systems(
                Update,
                actions.run_if(in_state(GameState::MainMenu).and(in_state(MenuTab::Home))),
            );
    }
}
fn match_label(config: Res<GameConfig>, mut labels: Query<&mut Text, With<HomeMatch>>) {
    if config.is_changed() {
        for mut text in &mut labels {
            **text = format!("{}   /   {}", config.map.name(), config.mode.name()).to_uppercase();
        }
    }
}

fn profile_labels(
    session: Res<HubSession>,
    health: Res<HubHealth>,
    mut names: Query<&mut Text, (With<ProfileName>, Without<ProfileLine>)>,
    mut lines: Query<&mut Text, (With<ProfileLine>, Without<ProfileName>)>,
) {
    if !session.is_changed() && !health.is_changed() {
        return;
    }
    let (name, line) = match &*session {
        HubSession::LoggedIn(account) => (
            account.username.to_uppercase(),
            if health.hub_name.is_empty() {
                "ONLINE".to_string()
            } else {
                health.hub_name.to_uppercase()
            },
        ),
        HubSession::Offline(Some(account)) => {
            (account.username.to_uppercase(), "HUB OFFLINE".into())
        }
        _ => ("LOCAL PLAYER".into(), "OFFLINE".into()),
    };
    for mut text in &mut names {
        **text = name.clone();
    }
    for mut text in &mut lines {
        **text = line.clone();
    }
}

#[derive(Component, PartialEq)]
enum Shortcut {
    Play,
    Practice,
}

fn actions(
    mut tab: ResMut<NextState<MenuTab>>,
    mut next: ResMut<NextState<GameState>>,
    mut config: ResMut<GameConfig>,
    mut buttons: Query<
        (&Interaction, &Shortcut, Option<&mut BackgroundColor>),
        Changed<Interaction>,
    >,
) {
    for (interaction, shortcut, background) in &mut buttons {
        if let Some(mut bg) = background {
            bg.0 = if *interaction == Interaction::None {
                GLASS
            } else {
                SELECTED
            };
        }
        if *interaction == Interaction::Pressed {
            match shortcut {
                Shortcut::Play => tab.set(MenuTab::Play),
                Shortcut::Practice => {
                    config.mode = GameMode::Freemode;
                    config.map = MapId::Warehouse;
                    next.set(GameState::Loading);
                }
            }
        }
    }
}

fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StartButtonMaterial>>,
) {
    commands
        .spawn((
            MenuPage(MenuTab::Home),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Vw(6.),
                top: Val::Px(HEADER),
                bottom: Val::Px(0.),
                width: Val::VMin(54.),
                max_width: Val::Vw(42.),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::bottom(Val::Vh(5.)),
                ..default()
            },
            GlobalZIndex(100),
        ))
        .with_children(|root| {
            root.spawn((
                HomeMatch,
                label("", 15., WHITE),
                Node {
                    margin: UiRect::bottom(Val::VMin(2.)),
                    padding: UiRect::left(Val::Px(11.)),
                    border: UiRect::left(Val::Px(3.)),
                    ..default()
                },
                BorderColor(ICE),
            ));
            let action = Node {
                width: Val::Percent(82.),
                height: Val::VMin(8.6),
                min_height: Val::Px(42.),
                padding: UiRect::horizontal(Val::VMin(3.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            };
            root.spawn((
                Button,
                Shortcut::Play,
                action.clone(),
                MaterialNode(materials.add(StartButtonMaterial::default())),
                BoxShadow::new(
                    ACCENT.with_alpha(0.),
                    Val::Px(0.),
                    Val::Px(0.),
                    Val::Px(1.),
                    Val::Px(12.),
                ),
            ))
            .with_children(|play| {
                play.spawn(label("PLAY", 23., INK)).remove::<TextShadow>();
                play.spawn((
                    ImageNode {
                        color: INK,
                        ..ImageNode::new(server.load("generated/ui/forward.png"))
                    },
                    Node {
                        width: Val::Px(35.),
                        height: Val::Px(20.),
                        ..default()
                    },
                ));
            });
            root.spawn((
                Button,
                Shortcut::Practice,
                Node {
                    height: Val::VMin(6.6),
                    margin: UiRect::top(Val::VMin(1.6)),
                    border: UiRect::all(Val::Px(1.)),
                    ..action
                },
                BackgroundColor(GLASS),
                BorderColor(MUTED.with_alpha(0.44)),
            ))
            .with_children(|practice| {
                practice.spawn(label("PRACTICE", 17., WHITE));
                practice.spawn(label("SOLO", 12., ICE));
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Vh(5.),
                    padding: UiRect::left(Val::Px(14.)),
                    border: UiRect::left(Val::Px(3.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.),
                    ..default()
                },
                BorderColor(ACCENT),
            ))
            .with_children(|identity| {
                identity.spawn((ProfileName, label("LOCAL PLAYER", 17., WHITE)));
                identity.spawn((ProfileLine, label("OFFLINE", 12., MUTED)));
            });
        });
}
