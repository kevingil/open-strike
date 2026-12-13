use super::{
    scene_definition::menu_scene,
    start_button::{self, StartButtonMaterial},
    style::*,
    MenuPage, MenuTab,
};
use crate::game::{
    config::{GameConfig, GameMode, MapId},
    hub::{HubClient, HubForms, HubHealth, HubSession},
    GameState,
};
use bevy::prelude::*;
pub struct PlayTabPlugin;
#[derive(Component)]
pub(super) struct StartGameButton;
#[derive(Component)]
struct MapCard(MapId);
#[derive(Component)]
struct MapSelectedBadge(MapId);
#[derive(Component)]
struct MatchDetails;
#[derive(Resource, Default)]
struct StartPending(bool);
#[derive(Component)]
struct ModeButton(GameMode);
#[derive(Component, PartialEq, Eq)]
enum FindMatch {
    Casual,
    Ranked,
}
#[derive(Component)]
struct OnlineStatus;
impl Plugin for PlayTabPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            start_button::animate.run_if(in_state(GameState::MainMenu)),
        )
        .init_resource::<StartPending>()
        .add_systems(OnExit(MenuTab::Play), cancel_search)
        .add_plugins(UiMaterialPlugin::<StartButtonMaterial>::default())
        .add_systems(Startup, setup)
        .add_systems(
            OnEnter(GameState::MainMenu),
            |mut pending: ResMut<StartPending>| pending.0 = false,
        )
        .add_systems(
            Update,
            (
                interact,
                selected_cards,
                details,
                online_buttons,
                online_status,
            )
                .run_if(in_state(GameState::MainMenu).and(in_state(MenuTab::Play))),
        );
    }
}
fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut button_materials: ResMut<Assets<StartButtonMaterial>>,
) {
    commands
        .spawn((
            MenuPage(MenuTab::Play),
            Node {
                padding: UiRect::ZERO,
                row_gap: Val::Px(0.),
                ..page()
            },
            BackgroundColor(BACKDROP),
            GlobalZIndex(150),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    min_height: Val::Px(58.),
                    flex_wrap: FlexWrap::Wrap,
                    flex_shrink: 0.,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::bottom(Val::Px(1.)),
                    ..default()
                },
                BorderColor(Color::srgba(1., 1., 1., 0.14)),
            ))
            .with_children(|modes| {
                for (mode, text) in [
                    (GameMode::TeamDeathmatch, "TEAM DEATHMATCH"),
                    (GameMode::Deathmatch, "FREE FOR ALL"),
                    (GameMode::ArmsRace, "ARMS RACE"),
                    (GameMode::Defusal, "DEFUSAL"),
                    (GameMode::Rescue, "RESCUE"),
                    (GameMode::Wingman, "WINGMAN"),
                    (GameMode::Casual, "CASUAL"),
                    (GameMode::Competitive, "COMPETITIVE"),
                ] {
                    modes
                        .spawn((
                            ModeButton(mode),
                            Button,
                            Node {
                                padding: UiRect::axes(Val::VMin(1.8), Val::Px(11.)),
                                ..button()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor(Color::NONE),
                        ))
                        .with_child(label(text, 15., WHITE));
                }
            });
            root.spawn(Node {
                width: Val::Percent(100.),
                flex_grow: 1.,
                min_height: Val::Px(0.),
                column_gap: Val::VMin(2.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                for map in MapId::PLAYABLE {
                    map_card(row, &server, map);
                }
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    flex_shrink: 0.,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(1.5),
                    padding: UiRect::axes(Val::VMin(4.), Val::Px(16.)),
                    border: UiRect::top(Val::Px(1.)),
                    ..default()
                },
                BorderColor(Color::srgba(1., 1., 1., 0.14)),
            ))
            .with_children(|footer| {
                footer
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.,
                        row_gap: Val::Px(5.),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn((MatchDetails, label("", 16., WHITE)));
                        info.spawn((OnlineStatus, label("", 13., MUTED)));
                    });
                for (kind, title) in [
                    (FindMatch::Casual, "CASUAL ONLINE"),
                    (FindMatch::Ranked, "RANKED"),
                ] {
                    footer
                        .spawn((
                            Button,
                            kind,
                            Node {
                                height: Val::Px(52.),
                                width: Val::VMin(20.),
                                min_width: Val::Px(126.),
                                padding: UiRect::axes(Val::Px(8.), Val::Px(10.)),
                                border: UiRect::all(Val::Px(1.)),
                                ..button()
                            },
                            BorderColor(MUTED.with_alpha(0.35)),
                            BackgroundColor(GLASS),
                        ))
                        .with_child(label(title, 16., WHITE));
                }
                footer
                    .spawn((
                        StartGameButton,
                        Button,
                        Node {
                            width: Val::VMin(30.),
                            max_width: Val::Percent(100.),
                            height: Val::Px(52.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        MaterialNode(button_materials.add(StartButtonMaterial::default())),
                        BoxShadow::new(
                            start_button::LABEL_COLOR.with_alpha(0.),
                            Val::Px(0.),
                            Val::Px(0.),
                            Val::Px(1.),
                            Val::Px(9.),
                        ),
                    ))
                    .with_children(|button| {
                        button
                            .spawn(label("PLAY LOCAL", 19., start_button::LABEL_COLOR))
                            .remove::<TextShadow>();
                    });
            });
        });
}

fn map_card(row: &mut ChildSpawnerCommands, server: &AssetServer, map: MapId) {
    let scene = menu_scene(&map);
    row.spawn((
        MapCard(map),
        Button,
        Node {
            width: Val::VMin(31.),
            height: Val::VMin(55.),
            max_height: Val::Percent(94.),
            max_width: Val::Percent(100.),
            justify_self: JustifySelf::Center,
            border: UiRect::all(Val::Px(2.)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::End,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor(Color::NONE),
    ))
    .with_children(|card| {
        card.spawn((
            ImageNode::new(server.load(scene.thumbnail)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ));
        card.spawn((
            MapSelectedBadge(map),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.),
                right: Val::Px(10.),
                padding: UiRect::all(Val::Px(8.)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(SELECTED),
        ))
        .with_child(label("SELECTED", 11., WHITE));
        card.spawn((
            Node {
                padding: UiRect::all(Val::Px(18.)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.),
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|name| {
            name.spawn(label(map.name().to_uppercase(), 28., WHITE));
            let district = match map {
                MapId::Inferno => "BELL QUARTER",
                MapId::Solstice => "DESERT COURT",
                MapId::Dust2 => "OLD TOWN",
                MapId::Mirage => "MARKET DISTRICT",
                MapId::Warehouse => "TRAINING RANGE",
            };
            name.spawn(label(district, 12., ICE));
        });
    });
}

fn details(config: Res<GameConfig>, mut labels: Query<&mut Text, With<MatchDetails>>) {
    if !config.is_changed() {
        return;
    }
    let time = config
        .match_settings
        .time_limit
        .map(|v| format!("{} min", v.as_secs() / 60))
        .unwrap_or("Unlimited time".into());
    let score = config
        .match_settings
        .score_limit
        .map(|v| format!("First to {v} kills"))
        .unwrap_or("No score limit".into());
    let size = config.mode.team_size();
    let format = match config.mode {
        GameMode::ArmsRace => format!(
            "Free for all   /   {} stages   /   {time}",
            crate::game::matchplay::ARMS_RACE_LIMIT
        ),
        GameMode::Deathmatch => format!("Up to 8 players   /   {time}   /   {score}"),
        GameMode::TeamDeathmatch => format!("3v3   /   {time}   /   {score}"),
        _ => format!("{size}v{size}   /   Elimination rounds"),
    };
    for mut text in &mut labels {
        if config.mode == GameMode::Competitive {
            **text = format!("{}   /   5v5   /   First to 7, win by 2", config.map.name());
            continue;
        }
        **text = format!(
            "{}   /   {format}   /   {} bots",
            config.map.name(),
            config.bot_difficulty.name()
        );
    }
}
fn interact(
    mut config: ResMut<GameConfig>,
    mut pending: ResMut<StartPending>,
    mut next: ResMut<NextState<GameState>>,
    mut modes: Query<(
        &Interaction,
        &ModeButton,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    forms: Res<HubForms>,
    cards: Query<(&Interaction, &MapCard), Changed<Interaction>>,
    buttons: Query<&Interaction, (Changed<Interaction>, With<StartGameButton>)>,
) {
    if pending.0 || forms.busy {
        return;
    }
    for (interaction, mode, _, _) in &mut modes {
        if *interaction == Interaction::Pressed && config.mode != mode.0 {
            config.mode = mode.0.clone();
        }
    }
    for (interaction, mode, mut bg, mut border) in &mut modes {
        let active = config.mode == mode.0;
        bg.0 = if active {
            GLASS_SELECTED
        } else if *interaction == Interaction::Hovered {
            PANEL
        } else {
            Color::NONE
        };
        border.0 = if active { ACCENT } else { Color::NONE };
    }
    for (interaction, card) in &cards {
        if *interaction == Interaction::Pressed {
            config.map = card.0;
        }
    }
    if config.mode.scored()
        && MapId::PLAYABLE.contains(&config.map)
        && buttons.iter().any(|i| *i == Interaction::Pressed)
    {
        pending.0 = true;
        next.set(GameState::Loading);
    }
}

fn selected_cards(
    config: Res<GameConfig>,
    time: Res<Time>,
    mut cards: Query<(&MapCard, &Interaction, &mut BorderColor, &mut Node)>,
    mut badges: Query<(&MapSelectedBadge, &mut Node), Without<MapCard>>,
) {
    let ease = 1. - (-15. * time.delta_secs()).exp();
    for (card, interaction, mut border, mut node) in &mut cards {
        let hovered = *interaction != Interaction::None;
        let color = if card.0 == config.map {
            ACCENT
        } else if hovered {
            WHITE
        } else {
            MUTED.with_alpha(0.22)
        };
        border.0 = border.0.mix(&color, ease);
        let offset = if let Val::Px(v) = node.top { v } else { 0. };
        let to = if hovered { -8. } else { 0. };
        node.top = Val::Px(offset + (to - offset) * ease);
    }
    for (badge, mut node) in &mut badges {
        node.display = if badge.0 == config.map {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn cancel_search(client: Option<ResMut<HubClient>>, mut forms: ResMut<HubForms>) {
    if let Some(mut client) = client {
        client.cancel_ranked(&mut forms);
    }
}

fn online_buttons(
    client: Option<ResMut<HubClient>>,
    session: Res<HubSession>,
    health: Res<HubHealth>,
    mut forms: ResMut<HubForms>,
    config: Res<GameConfig>,
    time: Res<Time<Real>>,
    buttons: Query<(&Interaction, &FindMatch), Changed<Interaction>>,
) {
    let Some(mut client) = client else { return };
    for (interaction, kind) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if *kind == FindMatch::Ranked && forms.ranked.as_ref().is_some_and(|q| !q.assigned) {
            client.cancel_ranked(&mut forms);
            return;
        }
        if (*kind == FindMatch::Ranked) != (config.mode == GameMode::Competitive)
            || !config.mode.online()
            || !session.logged_in()
            || !health.online
            || forms.busy
        {
            continue;
        }
        forms.busy = true;
        forms.error = None;
        forms.version += 1;
        match kind {
            FindMatch::Casual => client.find_match(config.mode.clone(), config.map),
            FindMatch::Ranked => {
                forms.ranked =
                    Some(client.start_ranked(&config.mode, config.map, time.elapsed_secs_f64()))
            }
        }
    }
}
fn online_status(
    config: Res<GameConfig>,
    session: Res<HubSession>,
    health: Res<HubHealth>,
    forms: Res<HubForms>,
    mut status: Query<&mut Text, With<OnlineStatus>>,
    time: Res<Time<Real>>,
    mut buttons: Query<(
        &FindMatch,
        &Interaction,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Node,
    )>,
    mut labels: Query<(&mut TextColor, &mut Text), Without<OnlineStatus>>,
) {
    let ready = config.mode.online() && session.logged_in() && health.online && !forms.busy;
    let message = if !config.mode.online() {
        match config.mode {
            GameMode::ArmsRace => "Advance with each elimination. Melee eliminations set your opponent back one stage.",
            GameMode::Rescue => "Guard the crew or escort them to the exit. Follow the gold radar marker.",
            GameMode::Wingman => "Win five rounds at a single site. Teams switch sides after four rounds.",
            _ => "Stand inside an uncontested site to establish or reclaim a link.",
        }.into()
    } else if matches!(*session, HubSession::NoHub) {
        "Set a hub address to play online".to_string()
    } else if !health.online {
        "HUB OFFLINE".to_string()
    } else if let Some(search) = &forms.ranked {
        let secs = (time.elapsed_secs_f64() - search.started) as u64;
        if search.assigned {
            "Ranked match found • Starting server…".into()
        } else {
            format!(
                "Ranked 5v5   /   {} queued   /   {:02}:{:02}   /   Map by vote",
                search.queued,
                secs / 60,
                secs % 60
            )
        }
    } else if forms.busy {
        "Finding a match…".to_string()
    } else if !session.logged_in() {
        "Sign in from the sidebar to play online".to_string()
    } else if let Some(error) = &forms.error {
        error.clone()
    } else if config.mode == GameMode::Competitive {
        "Ranked 5v5   /   Plant or defuse   /   Ten players required".into()
    } else {
        String::new()
    };
    for mut text in &mut status {
        if **text != message {
            **text = message.clone();
        }
    }
    for (kind, interaction, children, mut background, mut border, mut node) in &mut buttons {
        let ranked = *kind == FindMatch::Ranked;
        let cancel = ranked && forms.ranked.as_ref().is_some_and(|q| !q.assigned);
        let ready = ready || cancel;
        border.0 = if cancel {
            ACCENT
        } else if ranked && ready {
            ICE
        } else {
            MUTED.with_alpha(0.35)
        };
        node.display = if config.mode.online() && ranked == (config.mode == GameMode::Competitive) {
            Display::Flex
        } else {
            Display::None
        };
        *background = BackgroundColor(Color::srgba(
            1.,
            1.,
            1.,
            if ready && *interaction == Interaction::Hovered {
                0.22
            } else {
                0.05
            },
        ));
        for child in children.iter() {
            if let Ok((mut color, mut label)) = labels.get_mut(child) {
                let title = if cancel {
                    "CANCEL"
                } else if ranked {
                    "RANKED"
                } else {
                    "CASUAL ONLINE"
                };
                if label.as_str() != title {
                    **label = title.into();
                }
                *color = TextColor(if !ready {
                    MUTED.with_alpha(0.5)
                } else if cancel {
                    ACCENT
                } else if ranked {
                    ICE
                } else {
                    WHITE
                });
            }
        }
    }
}
