//! 3D Virtual Pet Game
//!
//! A 3D virtual pet raising game based on Bevy engine, where players can feed, pet, play with and take care of virtual pets.
use std::f32::consts::PI;

use bevy::{
    animation::AnimationClip,
    asset::AssetEvent,
    camera::{Camera2d, Camera3d},
    input::ButtonInput,
    light::{light_consts::lux::FULL_DAYLIGHT, CascadeShadowConfigBuilder},
    prelude::*,
    reflect::Reflect,
    scene::Scene,
    window::PresentMode,
};
use bevy_ecs::relationship::RelatedSpawnerCommands;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;
// =============================
// Game State Management
// =============================
const CAMERA_FOCAL_POINT: Vec3 = vec3(0.0, 0.3, 0.0);

// Game main state enumeration
#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
enum GameState {
    #[default]
    MainMenu,
    Loading,
    Gameplay,
    Settings,
}

// Menu sub-state enumeration
#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
enum MenuState {
    #[default]
    Main,
    NewGame,
    LoadGame,
    Settings,
}

// =============================
// Core Component Definitions
// =============================

// Pet attributes component
#[derive(Component, Debug, Default, Reflect, PartialEq, Serialize, Deserialize)]
#[reflect(Component, Serialize, Deserialize)]
struct PetStats {
    health: u8,      // Health 0-100
    hunger: u8,      // Hunger 0-100
    mood: u8,        // Mood 0-100
    energy: u8,      // Energy 0-100
    experience: u32, // Experience
    level: u32,      // Level
    affection: u32,  // Affection
}

// Pet behavior state enumeration
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum PetAction {
    Idle,
    Walking,
    Eating,
    Playing,
    Sleeping,
    Interacting,
}

// Pet behavior component
#[derive(Component, Debug)]
struct PetBehavior {
    current_action: PetAction,
    target_position: Option<Vec3>,
    action_timer: Timer,
    next_action_timer: Timer,
}

impl Default for PetBehavior {
    fn default() -> Self {
        Self {
            current_action: PetAction::Idle,
            target_position: None,
            action_timer: Timer::from_seconds(2.0, TimerMode::Once),
            next_action_timer: Timer::from_seconds(3.0, TimerMode::Once),
        }
    }
}

// Pet model component
#[derive(Component, Debug)]
struct PetModel {
    model_handle: Handle<Scene>,
    scale: Vec3,
}

// Animation state component
#[derive(Component, Debug, Default)]
struct PetAnimation {
    current_animation: String,
    animations: Vec<(String, Handle<AnimationClip>)>,
    animation_player: Option<Entity>,
}

// Interaction type enumeration
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum InteractionType {
    Pet,
    Feed,
    Play,
    Command,
}

// UI component markers
#[derive(Component)]
struct PetStatusUI;

#[derive(Component)]
struct InteractionButton(InteractionType);

#[derive(Component)]
struct StatusBar;

#[derive(Component)]
struct ProgressBar;

#[derive(Component)]
struct StatusText;

#[derive(Component)]
struct MoodIndicator;

#[derive(Component)]
struct ExperienceBar;

#[derive(Component)]
struct AffectionText;

// Interaction events
#[derive(Event, Debug, Message)]
struct PetInteractionEvent {
    interaction_type: InteractionType,
    target: Entity,
    position: Option<Vec3>,
}

// Status change events
#[derive(Event, Debug, Message)]
struct PetStatusChangedEvent {
    entity: Entity,
    stats: PetStats,
    old_stats: PetStats,
}

#[derive(Event, Debug, Message)]
struct SaveGameEvent {
    slot: u8,
}

#[derive(Event, Debug, Message)]
struct LoadGameEvent {
    slot: u8,
}

#[derive(Event, Debug, Message)]
struct GameSaveResultEvent {
    success: bool,
    message: String,
}

#[derive(Event, Debug, Message)]
struct GameLoadResultEvent {
    success: bool,
    message: String,
}

// Game time resource
#[derive(Resource, Debug, Default, Reflect, Serialize, Deserialize)]
#[reflect(Resource, Serialize, Deserialize)]
struct GameTime {
    seconds: f64,
    day: u32,
    hour: u8,
    minute: u8,
}

// Item type enumeration
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize, Reflect)]
#[reflect(Serialize, Deserialize)]
enum ItemType {
    Food,
    Toy,
    Medicine,
}

// Item component
#[derive(Component, Debug, Reflect, PartialEq, Serialize, Deserialize)]
#[reflect(Component, Serialize, Deserialize)]
struct Item {
    item_type: ItemType,
    name: String,
    description: String,
    health_effect: i32,
    hunger_effect: i32,
    mood_effect: i32,
    energy_effect: i32,
    quantity: u32,
}

// Inventory resource
#[derive(Resource, Debug, Default, Reflect, Serialize, Deserialize)]
#[reflect(Resource, Serialize, Deserialize)]
struct Inventory {
    items: Vec<Item>,
}

// =============================
// Main Program Entry
// =============================

fn main() {
    App::new()
        // Configure window
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "3D Virtual Pet Game".into(),
                resolution: (1280u32, 720u32).into(),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        // Register reflection types
        .register_type::<PetStats>()
        .register_type::<Item>()
        .register_type::<Inventory>()
        // Initialize states
        .init_state::<GameState>()
        .init_state::<MenuState>()
        // Add core resources
        .insert_resource(Inventory::default())
        .insert_resource(GameTime::default())
        // Add events
        .add_message::<PetInteractionEvent>()
        .add_message::<PetStatusChangedEvent>()
        .add_message::<SaveGameEvent>()
        .add_message::<LoadGameEvent>()
        .add_message::<GameSaveResultEvent>()
        .add_message::<GameLoadResultEvent>()
        // Add systems
        .add_systems(Startup, setup)
        // Main menu systems
        .add_systems(
            OnEnter(GameState::MainMenu),
            (menu::menu_setup, menu::main_menu_setup),
        )
        .add_systems(
            Update,
            (menu::menu_system, menu::menu_interaction).run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(OnExit(GameState::MainMenu), menu::menu_cleanup)
        // Gameplay systems
        .add_systems(OnEnter(GameState::Gameplay), gameplay::game_setup)
        .add_systems(
            Update,
            (
                gameplay::handle_model_loading,
                gameplay::update_game_time,
                gameplay::update_pet_status,
                gameplay::handle_pet_keyboard_input,
                gameplay::move_pet,
                gameplay::handle_status_changes,
                gameplay::handle_pet_interaction,
                // gameplay::pet_raycast_system,
                // gameplay::update_ui_status,
                gameplay::handle_button_interactions,
                gameplay::save_game_system,
                gameplay::load_game_system,
            )
                .run_if(in_state(GameState::Gameplay)),
        )
        // Run application
        .run();
}

// Basic setup
fn setup(mut commands: Commands) {
    // Initialize basic resources and configuration
    info!("Virtual pet game starting...");
}

// =============================
// Main Menu Module
// =============================

mod menu {
    use crate::gameplay::MainCamera;

    use super::*;
    use bevy::app::AppExit;

    // Menu related components
    #[derive(Component)]
    struct MainMenuButton;

    #[derive(Component)]
    pub enum MenuButtonAction {
        NewGame,
        LoadGame,
        Settings,
        Quit,
    }

    // Main menu setup
    pub fn menu_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
        // Load menu background music (to be implemented later)

        // Create camera
        commands.spawn((Camera2d, MainCamera));
    }

    // Main menu UI setup
    pub fn main_menu_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
        // Main menu background
        commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.1, 0.1, 0.2)),
                Name::new("Main Menu Background"),
            ))
            .with_children(|parent| {
                // Game title
                parent.spawn((
                    Text::new("3D Virtual Pet Game"),
                    TextFont {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 48.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    // Style {
                    //     margin: UiRect::bottom(Val::Px(50.0)),
                    //     ..default()
                    // },
                    Name::new("Game Title"),
                ));

                // Button container
                parent
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            // spacing: Val::Px(20.0),
                            ..default()
                        },
                        Name::new("Button Container"),
                    ))
                    .with_children(|parent| {
                        // New game button
                        create_button(
                            parent,
                            &asset_server,
                            "Start New Game",
                            MenuButtonAction::NewGame,
                        );

                        // Load game button
                        create_button(
                            parent,
                            &asset_server,
                            "Load Game",
                            MenuButtonAction::LoadGame,
                        );

                        // Settings button
                        create_button(
                            parent,
                            &asset_server,
                            "Settings",
                            MenuButtonAction::Settings,
                        );

                        // Quit button
                        create_button(parent, &asset_server, "Quit Game", MenuButtonAction::Quit);
                    });
            });
    }

    // Helper function to create buttons
    fn create_button(
        parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
        asset_server: &Res<AssetServer>,
        text: &str,
        action: MenuButtonAction,
    ) {
        parent
            .spawn((
                Button,
                Node {
                    width: px(250.0),
                    height: px(60.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderRadius::all(Val::Px(4.0)),
                BackgroundColor(Color::srgb(0.3, 0.3, 0.5)),
                action,
                Name::new(format!("{} Button", text)),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new(text.to_string()),
                    TextFont {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                ));
            });
    }

    // Menu system - Handle button interaction effects
    pub fn menu_system(
        mut interaction_query: Query<
            (&Interaction, &mut BackgroundColor),
            (Changed<Interaction>, With<Button>),
        >,
    ) {
        for (interaction, mut background_color) in &mut interaction_query {
            match interaction {
                Interaction::Pressed => {
                    *background_color = Color::srgb(0.5, 0.5, 0.7).into();
                }
                Interaction::Hovered => {
                    *background_color = Color::srgb(0.4, 0.4, 0.6).into();
                }
                Interaction::None => {
                    *background_color = Color::srgb(0.3, 0.3, 0.5).into();
                }
            }
        }
    }

    // Menu interaction - Handle button click events
    pub fn menu_interaction(
        mut interaction_query: Query<
            (&Interaction, &MenuButtonAction),
            (Changed<Interaction>, With<Button>, With<MenuButtonAction>),
        >,
        mut app_exit: MessageWriter<AppExit>,
        mut game_state: ResMut<NextState<GameState>>,
        mut menu_state: ResMut<NextState<MenuState>>,
    ) {
        for (interaction, action) in &mut interaction_query {
            if *interaction == Interaction::Pressed {
                match action {
                    MenuButtonAction::NewGame => {
                        info!("Starting new game");
                        menu_state.set(MenuState::NewGame);
                        game_state.set(GameState::Gameplay);
                    }
                    MenuButtonAction::LoadGame => {
                        info!("Loading game");
                        menu_state.set(MenuState::LoadGame);
                    }
                    MenuButtonAction::Settings => {
                        info!("Opening settings");
                        menu_state.set(MenuState::Settings);
                        game_state.set(GameState::Settings);
                    }
                    MenuButtonAction::Quit => {
                        info!("Exiting game");
                        // app_exit.send(AppExit::Success);
                    }
                }
            }
        }
    }

    // Menu cleanup
    pub fn menu_cleanup(
        mut commands: Commands,
        mut camera_query: Query<&mut Camera, With<MainCamera>>,
    ) {
        // Despawn all 2D cameras when exiting the main menu

        if let Ok(mut camera) = camera_query.single_mut() {
            camera.is_active = !camera.is_active;
        }
    }
}

// =============================
// Gameplay module (placeholder)
// =============================

// Save data structure
#[derive(Debug, Default, Reflect, Serialize, Deserialize)]
#[reflect(Serialize, Deserialize)]
struct GameSaveData {
    version: String,
    save_time: String,
    game_time: GameTime,
    pet_stats: PetStats,
    inventory: Inventory,
}

mod gameplay {
    use super::*;
    use bevy::gltf::Gltf;

    // Status configuration constants
    const HUNGER_DECAY_RATE: u8 = 2; // Hunger decrease per minute
    const ENERGY_DECAY_RATE: u8 = 3; // Energy decrease per minute
    const MOOD_DECAY_RATE: u8 = 1; // Mood decrease per minute
    const HUNGER_HEALTH_IMPACT: u8 = 5; // Hunger health impact threshold
    const ENERGY_HEALTH_IMPACT: u8 = 10; // Energy health impact threshold
    const MOOD_HEALTH_IMPACT: u8 = 15; // Mood health impact threshold

    // Game settings
    pub fn game_setup(
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut windows: Query<&mut Window>,
    ) {
        info!("Setting up game scene...");

        // Configure mouse cursor
        if let Ok(mut window) = windows.single_mut() {
            // window.cursor.icon = CursorIcon::Hand;
        }
        let camera_entity = commands
            .spawn((
                Camera3d::default(),
                Transform::from_xyz(0.7, 0.7, 1.0).looking_at(CAMERA_FOCAL_POINT, Vec3::Y),
            ))
            .insert(EnvironmentMapLight {
                diffuse_map: asset_server.load("environment_maps/pisa_diffuse_rgb9e5_zstd.ktx2"),
                specular_map: asset_server.load("environment_maps/pisa_specular_rgb9e5_zstd.ktx2"),
                intensity: 150.0,
                ..default()
            })
            .id();
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
            MeshMaterial3d(materials.add(Color::srgb(0.1, 0.2, 0.1))),
        ));
        commands.spawn((
            DirectionalLight {
                illuminance: FULL_DAYLIGHT,
                shadows_enabled: true,
                ..default()
            },
            Transform::from_rotation(Quat::from_euler(EulerRot::ZYX, 0.0, PI * -0.15, PI * -0.15)),
            CascadeShadowConfigBuilder {
                maximum_distance: 30.0,
                first_cascade_far_bound: 0.9,
                ..default()
            }
            .build(),
        ));

        // Try to load pet 3D model, use placeholder if failed
        if let Err(err) = load_pet_model(&mut commands, &asset_server) {
            warn!(
                "Failed to load pet model: {:?}, using placeholder model",
                err
            );
            spawn_placeholder_pet(&mut commands, &asset_server);
        }

        // Add interaction resources
        commands.init_resource::<InteractionResources>();

        // Set up UI
        setup_game_ui(&mut commands, camera_entity);
    }

    // Set up game UI
    fn setup_game_ui(commands: &mut Commands, camera_entity: Entity) {
        // Create root UI node
        commands
            .spawn((
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                UiTargetCamera(camera_entity),
                // NodeInsets {
                //     padding: UiRect::all(Val::Px(10.0)),
                //     ..default()
                // },
                PetStatusUI,
            ))
            .with_children(|parent| {
                // Top status bar
                parent
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(200.0),
                            flex_direction: FlexDirection::Column,
                            // gap: px(10.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(10.0)),
                        // NodeInsets {
                        //     padding: UiRect::all(Val::Px(15.0)),
                        //     ..default()
                        // },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                        StatusBar,
                    ))
                    .with_children(|parent| {
                        // Status title
                        parent.spawn((
                            Text::new("Pet Status"),
                            TextFont {
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        ));

                        // Hunger
                        create_status_bar(parent, "Hunger", 0.0);

                        // Mood
                        create_status_bar(parent, "Mood", 0.0);

                        // Health
                        create_status_bar(parent, "Health", 0.0);

                        // Energy
                        create_status_bar(parent, "Energy", 0.0);

                        // Experience
                        create_experience_bar(parent, "Experience", 0.0, 0);

                        // Affection
                        parent.spawn((
                            Text::new("Affection: 0"),
                            TextFont {
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 1.0, 1.0)),
                            AffectionText,
                        ));
                    });

                // Bottom interaction buttons
                parent
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(100.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            flex_direction: FlexDirection::Row,
                            // gap: px(20.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(10.0)),
                        // NodeInsets {
                        //     padding: UiRect::all(Val::Px(15.0)),
                        //     margin: UiRect::top(Val::Auto),
                        //     ..default()
                        // },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                    ))
                    .with_children(|parent| {
                        // Pet button
                        create_interaction_button(parent, "Pet", InteractionType::Pet);

                        // Feed button
                        create_interaction_button(parent, "Feed", InteractionType::Feed);

                        // Play button
                        create_interaction_button(parent, "Play", InteractionType::Play);

                        // Command button
                        create_interaction_button(parent, "Command", InteractionType::Command);
                    });
            });
    }

    // Create status bar
    fn create_status_bar(
        parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
        label: &str,
        value: f32,
    ) {
        parent
            .spawn((
                Node {
                    width: percent(100.0),
                    height: px(30.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    // gap: px(10.0),
                    ..default()
                },
                StatusBar,
            ))
            .with_children(|parent| {
                // Label
                parent.spawn((
                    Text::new(format!("{}:", label)),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                ));

                // Progress bar background
                parent
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(20.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(10.0)),
                        BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                    ))
                    .with_children(|parent| {
                        // Progress bar fill
                        parent.spawn((
                            Node {
                                width: percent(value * 100.0),
                                height: percent(100.0),
                                ..default()
                            },
                            BackgroundColor(
                                if label.contains("Health") || label.contains("Hunger") {
                                    if value < 0.3 {
                                        Color::srgb(1.0, 0.0, 0.0)
                                    } else if value < 0.7 {
                                        Color::srgb(1.0, 1.0, 0.0)
                                    } else {
                                        Color::srgb(0.0, 1.0, 0.0)
                                    }
                                } else if label.contains("Mood") {
                                    if value < 0.3 {
                                        Color::srgb(0.5, 0.0, 0.5)
                                    } else if value < 0.7 {
                                        Color::srgb(0.0, 0.0, 1.0)
                                    } else {
                                        Color::srgb(0.0, 1.0, 0.0)
                                    }
                                } else {
                                    Color::srgb(0.0, 1.0, 1.0)
                                },
                            ),
                            ProgressBar,
                        ));
                    });

                // Value
                parent.spawn((
                    Text::new(format!("{:.0}%", value * 100.0)),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    StatusText,
                ));
            });
    }

    // Create experience bar
    fn create_experience_bar(
        parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
        label: &str,
        value: f32,
        level: u32,
    ) {
        parent
            .spawn((Node {
                width: percent(100.0),
                height: px(30.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                // gap: px(10.0),
                ..default()
            },))
            .with_children(|parent| {
                // Label
                parent.spawn((
                    Text::new(format!("{} (Level {}):", label, level)),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                ));

                // Progress bar background
                parent
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(20.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(10.0)),
                        BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                    ))
                    .with_children(|parent| {
                        // Progress bar fill
                        parent.spawn((
                            Node {
                                width: percent(value * 100.0),
                                height: percent(100.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.8, 0.0)),
                            ProgressBar,
                            ExperienceBar,
                        ));
                    });

                // Value
                parent.spawn((
                    Text::new(format!("{:.0}%", value * 100.0)),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    StatusText,
                ));
            });
    }

    // Create interaction button
    fn create_interaction_button(
        parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
        label: &str,
        interaction_type: InteractionType,
    ) {
        parent
            .spawn((
                Button,
                Node {
                    width: px(100.0),
                    height: px(50.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderRadius::all(Val::Px(25.0)),
                BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                InteractionButton(interaction_type),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new(label),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                ));
            });
    }

    // Main camera marker component
    #[derive(Component)]
    pub struct MainCamera;

    // Interactable component
    #[derive(Component, Default)]
    pub struct Interactable {
        hovered: bool,
        interact_range: f32,
    }

    // Load pet 3D model
    fn load_pet_model(
        commands: &mut Commands,
        asset_server: &Res<AssetServer>,
    ) -> Result<(), String> {
        // Try to load GLTF model
        // Note: In actual use, place pet model files in the assets directory
        let pet_gltf_handle = asset_server.load("models/pet/pet.gltf");

        // Create model loading request resource
        commands.spawn(
            (PetModelLoading {
                gltf_handle: pet_gltf_handle,
                scale: Vec3::splat(0.2),
            }),
        );

        Ok(())
    }

    // Pet model loading component
    #[derive(Component)]
    pub struct PetModelLoading {
        gltf_handle: Handle<Gltf>,
        scale: Vec3,
    }

    // System to handle model loading completion
    pub fn handle_model_loading(
        mut commands: Commands,
        mut gltf_events: MessageReader<AssetEvent<Gltf>>,
        gltf_assets: Res<Assets<Gltf>>,
        mut loading_models: Query<(Entity, &PetModelLoading)>,
        animations: Res<Assets<AnimationClip>>,
        mut scene_spawner: ResMut<SceneSpawner>,
    ) {
        // Check if asset events occurred
        let mut changed_assets = Vec::new();
        for event in gltf_events.read() {
            if let AssetEvent::LoadedWithDependencies { id } = event {
                changed_assets.push(id.clone());
            }
        }

        // Process loaded models
        for (entity, loading) in &mut loading_models {
            // Check if model is loaded
            if let Some(gltf) = gltf_assets.get(&loading.gltf_handle) {
                // Create pet entity and components
                info!("Pet model loaded, spawning pet entity");
                let pet_entity = commands
                    .spawn((
                        Transform {
                            translation: Vec3::ZERO,
                            rotation: Quat::IDENTITY,
                            scale: loading.scale,
                        },
                        GlobalTransform::default(),
                        PetStats {
                            health: 100,
                            hunger: 70,
                            mood: 80,
                            energy: 100,
                            experience: 0,
                            level: 1,
                            affection: 0,
                        },
                        PetBehavior::default(),
                        PetAnimation {
                            current_animation: "idle".to_string(),
                            // Extract animations from GLTF
                            animations: gltf
                                .animations
                                .iter()
                                .enumerate()
                                .map(|(i, clip)| (format!("animation_{}", i), clip.clone()))
                                .collect(),
                            animation_player: None,
                        },
                        PetModel {
                            model_handle: gltf.scenes[0].clone(),
                            scale: loading.scale,
                        },
                        Name::new("Virtual Pet"),
                    ))
                    .id();

                // Create animation player
                let animation_player = commands.spawn(AnimationPlayer::default()).id();

                scene_spawner.spawn_as_child(gltf.scenes[0].clone(), pet_entity);

                commands.entity(pet_entity).add_child(animation_player);

                // Update pet animation component, associate with animation player
                commands.entity(pet_entity).insert(PetAnimation {
                    current_animation: "idle".to_string(),
                    animations: gltf
                        .animations
                        .iter()
                        .enumerate()
                        .map(|(i, clip)| (format!("animation_{}", i), clip.clone()))
                        .collect(),
                    animation_player: Some(animation_player),
                });

                // Play default animation if available
                if let Some(animation) = gltf.animations.first() {
                    if let Ok(mut player) = commands.get_entity(animation_player) {
                        player.insert(AnimationPlayer::default());
                        // 播放动画
                        // player.insert(animation.clone()); // 或者用 AnimationPlayer::play(animation.clone())
                    }
                }

                // Remove loading component
                commands.entity(entity).despawn();
            }
        }
    }

    // Spawn placeholder pet (cube)
    fn spawn_placeholder_pet(mut commands: &mut Commands, asset_server: &Res<AssetServer>) {
        commands.spawn((
            // Mesh3d::from(shape::Cube {
            //     size: 0.5,
            // }),
            MeshMaterial3d(asset_server.add(StandardMaterial {
                base_color: Color::srgb(0.8, 0.3, 0.3),
                ..default()
            })),
            Transform::from_xyz(0.0, 0.25, 0.0),
            PetStats {
                health: 100,
                hunger: 70,
                mood: 80,
                energy: 100,
                experience: 0,
                level: 1,
                affection: 0,
            },
            PetBehavior::default(),
            PetAnimation::default(),
            Name::new("Virtual Pet"),
        ));
    }

    // Update game time
    pub fn update_game_time(mut game_time: ResMut<GameTime>, time: Res<Time>) {
        // Increase game time (1 second equals 1 minute in-game)
        game_time.seconds += time.delta_secs() as f64;

        // Update in-game minutes, hours and days
        let total_minutes = game_time.seconds as u32;
        game_time.minute = (total_minutes % 60) as u8;
        game_time.hour = ((total_minutes / 60) % 24) as u8;
        game_time.day = total_minutes / (60 * 24);

        // Log status every minute
        if game_time.minute % 1 == 0 && game_time.seconds % 1.0 < time.delta_secs() as f64 {
            debug!(
                "Game time: Day {} {}:{}, elapsed {} minutes",
                game_time.day, game_time.hour, game_time.minute, total_minutes
            );
        }
    }

    // Handle keyboard input for pet movement
    pub fn handle_pet_keyboard_input(
        keyboard_input: Res<ButtonInput<KeyCode>>,
        mut pet_query: Query<&mut PetBehavior>,
    ) {
        // Only process keyboard input for the pet if there's exactly one pet
        if let Ok(mut behavior) = pet_query.single_mut() {
            let mut move_direction = Vec3::ZERO;

            // Check WSAD keys
            if keyboard_input.pressed(KeyCode::KeyW) {
                move_direction.z -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::KeyS) {
                move_direction.z += 1.0;
            }
            if keyboard_input.pressed(KeyCode::KeyA) {
                move_direction.x -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::KeyD) {
                move_direction.x += 1.0;
            }

            // Normalize direction vector if any keys are pressed
            if move_direction != Vec3::ZERO {
                move_direction = move_direction.normalize();

                // Set target position based on current position and direction
                behavior.current_action = PetAction::Walking;
                behavior.action_timer.reset();
                behavior.target_position = Some(move_direction);
            } else if behavior.current_action == PetAction::Walking {
                // If no keys are pressed and pet was walking, set to idle
                behavior.current_action = PetAction::Idle;
                behavior.target_position = None;
            }
        }
    }

    // Move pet based on keyboard input
    pub fn move_pet(
        mut pet_query: Query<(&mut Transform, &mut PetBehavior, &mut PetAnimation)>,
        time: Res<Time>,
    ) {
        // Movement speed
        const MOVEMENT_SPEED: f32 = 0.5;

        if let Ok((mut transform, mut behavior, mut animation)) = pet_query.single_mut() {
            match behavior.current_action {
                PetAction::Walking => {
                    // If we have a movement direction
                    if let Some(direction) = behavior.target_position.as_ref() {
                        // Update position based on direction and speed
                        transform.translation += *direction * MOVEMENT_SPEED * time.delta_secs();

                        // Keep pet at a consistent Y position (ground level)
                        transform.translation.y = 0.3; // Adjust this value based on your pet's scale

                        // Make pet face the movement direction
                        if *direction != Vec3::ZERO {
                            let forward = -(*direction);
                            let rotation = Quat::from_rotation_arc(Vec3::Z, forward.normalize());
                            transform.rotation = rotation;
                        }

                        // Set walking animation
                        if animation.current_animation != "walk" {
                            animation.current_animation = "walk".to_string();
                        }
                    }
                }
                PetAction::Idle => {
                    // Set idle animation when not moving
                    if animation.current_animation != "idle" {
                        animation.current_animation = "idle".to_string();
                    }
                }
                _ => {
                    // For other actions (eating, playing, etc.), we'll let the existing code handle animations
                }
            }
        }
    }

    // Update pet status
    pub fn update_pet_status(
        mut query: Query<(Entity, &mut PetStats, &PetBehavior)>,
        game_time: Res<GameTime>,
        time: Res<Time>,
        mut commands: Commands,
    ) {
        // Update status every minute (using frame time simulation, actual projects may need more precise timing)
        if time.delta_secs() > 0.0 {
            for (entity, mut stats, behavior) in &mut query {
                let old_stats = PetStats {
                    health: stats.health,
                    hunger: stats.hunger,
                    mood: stats.mood,
                    energy: stats.energy,
                    experience: stats.experience,
                    affection: stats.affection,
                    ..*stats
                };

                // Adjust status decay rate based on current action
                let decay_multiplier = match behavior.current_action {
                    PetAction::Sleeping => 0.2, // Slow decay while sleeping
                    PetAction::Playing => 1.5,  // Accelerate decay while playing
                    PetAction::Eating => 0.5,   // Slow decay while eating
                    _ => 1.0,                   // Normal decay for other actions
                };

                // Natural hunger decay
                stats.hunger = stats.hunger.saturating_sub(
                    (HUNGER_DECAY_RATE as f32 * decay_multiplier * time.delta_secs()) as u8,
                );

                // Natural energy decay
                stats.energy = stats.energy.saturating_sub(
                    (ENERGY_DECAY_RATE as f32 * decay_multiplier * time.delta_secs()) as u8,
                );

                // Natural mood decay
                stats.mood = stats.mood.saturating_sub(
                    (MOOD_DECAY_RATE as f32 * decay_multiplier * time.delta_secs()) as u8,
                );

                // Status recovery for special actions
                match behavior.current_action {
                    PetAction::Sleeping => {
                        // Recover energy while sleeping
                        stats.energy = stats.energy.saturating_add((ENERGY_DECAY_RATE * 2) as u8);
                        if stats.energy > 90 {
                            stats.energy = 100;
                        }
                    }
                    PetAction::Eating => {
                        // Increase hunger while eating (simplified handling here)
                        stats.hunger = stats.hunger.saturating_add(10);
                        if stats.hunger > 90 {
                            stats.hunger = 100;
                        }
                    }
                    _ => {}
                }

                // Interaction between statuses
                // Hunger affects health
                if stats.hunger < HUNGER_HEALTH_IMPACT {
                    stats.health = stats.health.saturating_sub(1);
                }

                // Low energy affects health
                if stats.energy < ENERGY_HEALTH_IMPACT {
                    stats.health = stats.health.saturating_sub(1);
                }

                // Low mood affects health
                if stats.mood < MOOD_HEALTH_IMPACT {
                    stats.health = stats.health.saturating_sub(1);
                }

                // Natural health recovery (if other statuses are good)
                if stats.hunger > 50 && stats.energy > 50 && stats.mood > 50 {
                    stats.health = stats.health.saturating_add(1);
                    if stats.health > 100 {
                        stats.health = 100;
                    }
                }

                // Prevent value overflow
                stats.health = stats.health.min(100);
                stats.hunger = stats.hunger.min(100);
                stats.mood = stats.mood.min(100);
                stats.energy = stats.energy.min(100);

                // Send status change event if status changed
                // if old_stats != *stats {
                //     commands.spawn(PetStatusChangedEvent {
                //         entity,
                //         stats: PetStats {
                //             health: stats.health,
                //             hunger: stats.hunger,
                //             mood: stats.mood,
                //             energy: stats.energy,
                //             experience: stats.experience,
                //             affection: stats.affection,
                //             ..*stats
                //         },
                //         old_stats,
                //     });
                // }
            }
        }
    }

    // Handle pet status changes
    pub fn handle_status_changes(
        mut status_events: MessageReader<PetStatusChangedEvent>,
        mut behavior_query: Query<&mut PetBehavior>,
        mut animation_query: Query<&mut PetAnimation>,
    ) {
        // for event in &status_events {
        //     // Log status changes
        //     debug!("Pet status changed: Health={}, Hunger={}, Mood={}, Energy={}",
        //         event.stats.health, event.stats.hunger, event.stats.mood, event.stats.energy);

        //     // Update behavior based on status
        //     if let Ok(mut behavior) = behavior_query.get_mut(event.entity) {
        //         // Change behavior when status reaches critical value
        //         if event.stats.health < 20 {
        //             behavior.current_action = PetAction::Idle; // Health too low, becoming weak
        //             debug!("Pet health is critical!");
        //         } else if event.stats.hunger < 20 {
        //             behavior.current_action = PetAction::Idle; // Looking for food when hungry
        //             debug!("Pet is hungry, needs to eat!");
        //         } else if event.stats.energy < 20 {
        //             behavior.current_action = PetAction::Sleeping; // Sleeping when low energy
        //             debug!("Pet is tired, needs rest!");
        //         } else if event.stats.mood < 20 {
        //             behavior.current_action = PetAction::Idle; // Feeling down
        //             debug!("Pet is in a bad mood, needs interaction!");
        //         } else if event.stats.energy > 80 && event.stats.hunger > 50 && event.stats.mood > 50 {
        //             // Random activities when status is good
        //             if random::<f32>() < 0.1 { // 10% chance to change behavior
        //                 match random::<u8>() % 3 {
        //                     0 => behavior.current_action = PetAction::Walking,
        //                     1 => behavior.current_action = PetAction::Playing,
        //                     _ => behavior.current_action = PetAction::Idle,
        //                 }
        //             }
        //         }
        //     }

        //     // Update animation based on behavior
        //     if let Ok(mut animation) = animation_query.get_mut(event.entity) {
        //         let desired_animation = match behavior_query.get(event.entity) {
        //             Ok(behavior) => match behavior.current_action {
        //                 PetAction::Idle => "idle",
        //                 PetAction::Walking => "walk",
        //                 PetAction::Eating => "eat",
        //                 PetAction::Playing => "play",
        //                 PetAction::Sleeping => "sleep",
        //                 PetAction::Interacting => "interact",
        //             },
        //             Err(_) => "idle",
        //         };

        //         // Switch animation if needed
        //         if animation.current_animation != desired_animation {
        //             animation.current_animation = desired_animation.to_string();
        //             debug!("Switching to animation: {}", desired_animation);

        //             // Actual animation switching code will be implemented later
        //         }
        //     }

        //     // Handle special status
        //     if event.stats.health == 0 {
        //         debug!("Pet is in critical condition, needs emergency treatment!");
        //         // Game over or special event handling can be added here
        //     }
        // }
    }

    // Interaction resources
    #[derive(Resource, Default)]
    pub struct InteractionResources {
        last_hovered_entity: Option<Entity>,
        interaction_cooldown: Timer,
    }

    // Raycasting system - Handle mouse clicks and hover
    pub fn pet_raycast_system(
        windows: Query<&Window>,
        camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
        mut commands: Commands,
        mut interaction_events: MessageWriter<PetInteractionEvent>,
        mut interaction_resources: ResMut<InteractionResources>,
        time: Res<Time>,
        meshes: Query<(Entity, &GlobalTransform), Or<(With<PetStats>, With<Interactable>)>>,
        mouse_button_input: Res<ButtonInput<MouseButton>>,
    ) {
        // Update cooldown
        interaction_resources
            .interaction_cooldown
            .tick(time.delta());

        // Get main window
        let window = match windows.single() {
            Ok(window) => window,
            Err(_) => return,
        };

        // Get camera
        let (camera, camera_transform) = match camera_q.single() {
            Ok((camera, transform)) => (camera, transform),
            Err(_) => return,
        };

        // Get mouse position
        // if let Some(cursor_position) = window.cursor_position() {
        //     // Create ray from camera
        //     if let Some(ray) = camera.viewport_to_world(camera_transform, cursor_position) {
        //         let ray_direction = ray.direction;
        //         let ray_origin = ray.origin;

        //         // Find closest interactive entity
        //         let mut closest_hit: Option<(Entity, f32)> = None;

        //         for (entity, transform) in &meshes {
        //             // Simplified sphere collision detection
        //             let sphere_radius = 0.5; // Assumed radius, adjust based on actual model
        //             let sphere_center = transform.translation();

        //             // Calculate closest point from ray to sphere
        //             let to_sphere = sphere_center - ray_origin;
        //             let t = to_sphere.dot(ray_direction);

        //             // If ray is pointing towards sphere
        //             if t > 0.0 {
        //                 // Calculate squared distance from closest point to sphere center
        //                 let closest_point = ray_origin + ray_direction * t;
        //                 let distance_squared = (closest_point - sphere_center).length_squared();

        //                 // If distance is less than sphere radius, collision occurs
        //                 if distance_squared <= sphere_radius * sphere_radius {
        //                     // Record closest collision
        //                     let distance = (ray_origin - sphere_center).length();
        //                     if let Some((_, current_distance)) = closest_hit {
        //                         if distance < current_distance {
        //                             closest_hit = Some((entity, distance));
        //                         }
        //                     } else {
        //                         closest_hit = Some((entity, distance));
        //                     }
        //                 }
        //             }
        //         }

        //         // Handle mouse click
        //         if mouse_button_input.just_pressed(MouseButton::Left) && !interaction_resources.interaction_cooldown.is_finished() {
        //             if let Some((entity, _)) = closest_hit {
        //                 // Send interaction event
        //                 // Use direct event sending method
        //                 // commands.spawn(PetInteractionEvent {
        //                 //     interaction_type: InteractionType::Pet,
        //                 //     target: entity,
        //                 //     position: Some(ray_origin + ray_direction * 100.0), // Assumed interaction point
        //                 // });

        //                 // Set interaction cooldown
        //                 interaction_resources.interaction_cooldown = Timer::from_seconds(0.3, TimerMode::Once);
        //             }
        //         }

        //         // Handle hover effects
        //         // If there's a new hovered entity
        //         if let Some((entity, _)) = closest_hit {
        //             if interaction_resources.last_hovered_entity != Some(entity) {
        //                 // Reset previously hovered entity
        //                 if let Some(last_entity) = interaction_resources.last_hovered_entity {
        //                     // Visual feedback can be added here, like restoring normal color
        //                 }

        //                 // Set new hovered entity
        //                 interaction_resources.last_hovered_entity = Some(entity);

        //                 // Visual feedback can be added here, like highlighting
        //             }
        //         } else if interaction_resources.last_hovered_entity.is_some() {
        //             // If no entity is hovered, reset previous hover state
        //             // Visual feedback can be added here, like restoring normal color
        //             interaction_resources.last_hovered_entity = None;
        //         }
        //     }
        // }
    }

    // Handle pet interaction
    pub fn handle_pet_interaction(
        mut interaction_events: MessageReader<PetInteractionEvent>,
        mut pet_query: Query<(&mut PetStats, &mut PetBehavior, &mut PetAnimation)>,
        mut status_events: MessageWriter<PetStatusChangedEvent>,
    ) {
        // for event in &interaction_events {
        //     // Check if target is a pet
        //     if let Ok((mut stats, mut behavior, mut animation)) = pet_query.get_mut(event.target) {
        //         let old_stats = stats.clone();

        //         // Process based on interaction type
        //         match event.interaction_type {
        //             InteractionType::Pet => {
        //                 // Pet the pet, increase mood and affection
        //                 stats.mood = stats.mood.saturating_add(10);
        //                 stats.mood = stats.mood.min(100);
        //                 stats.affection = stats.affection.saturating_add(1);

        //                 // Temporarily change behavior to interacting
        //                 behavior.current_action = PetAction::Interacting;
        //                 behavior.action_timer = Timer::from_seconds(2.0, TimerMode::Once);

        //                 // Switch to interaction animation
        //                 animation.current_animation = "interact".to_string();

        //                 info!("You petted the pet! Mood +10, Affection +1");
        //             },
        //             InteractionType::Feed => {
        //                 // Feed, increase hunger and a little mood
        //                 stats.hunger = stats.hunger.saturating_add(30);
        //                 stats.hunger = stats.hunger.min(100);
        //                 stats.mood = stats.mood.saturating_add(5);
        //                 stats.mood = stats.mood.min(100);

        //                 // Change behavior to eating
        //                 behavior.current_action = PetAction::Eating;
        //                 behavior.action_timer = Timer::from_seconds(3.0, TimerMode::Once);

        //                 // Switch to eating animation
        //                 animation.current_animation = "eat".to_string();

        //                 info!("You fed the pet! Hunger +30, Mood +5");
        //             },
        //             InteractionType::Play => {
        //                 // Play, increase mood but consume energy
        //                 stats.mood = stats.mood.saturating_add(15);
        //                 stats.mood = stats.mood.min(100);
        //                 stats.energy = stats.energy.saturating_sub(10);
        //                 stats.experience += 5;

        //                 // Change behavior to playing
        //                 behavior.current_action = PetAction::Playing;
        //                 behavior.action_timer = Timer::from_seconds(4.0, TimerMode::Once);

        //                 // Switch to playing animation
        //                 animation.current_animation = "play".to_string();

        //                 info!("You played with the pet! Mood +15, Energy -10, Experience +5");
        //             },
        //             InteractionType::Command => {
        //                 // Command (like sit, lie down, etc.)
        //                 // Different behaviors can be implemented based on specific command types
        //                 info!("You gave a command!");
        //             },
        //         }

        //         // // Use direct event sending method
        //         // commands.spawn(PetStatusChangedEvent {
        //         //     entity: event.target,
        //         //     stats: PetStats {
        //         //         health: stats.health,
        //         //         hunger: stats.hunger,
        //         //         mood: stats.mood,
        //         //         energy: stats.energy,
        //         //         experience: stats.experience,
        //         //         affection: stats.affection,
        //         //         ..*stats
        //         //     },
        //         //     old_stats,
        //         // });
        //     }
        // }
    }

    // Update UI status display
    // pub fn update_ui_status(
    //     pet_query: Query<&PetStats>,
    //     mut status_bars: Query<&mut Style, With<ProgressBar>>,
    //     mut status_texts: Query<&mut Text, With<StatusText>>,
    //     mut affection_texts: Query<&mut Text, With<AffectionText>>,
    //     mut experience_bars: Query<&mut Style, With<ExperienceBar>>,
    //     status_text_query: Query<&Text, (With<StatusText>, Without<AffectionText>)>,
    // ) {
    //     if let Ok(pet_stats) = pet_query.single() {
    //         // Calculate percentage values for each status
    //         let hunger_percent = pet_stats.hunger as f32 / 100.0;
    //         let mood_percent = pet_stats.mood as f32 / 100.0;
    //         let health_percent = pet_stats.health as f32 / 100.0;
    //         let energy_percent = pet_stats.energy as f32 / 100.0;
    //         let experience_percent = (pet_stats.experience % 100) as f32 / 100.0;
    //         let level = pet_stats.experience / 100;

    //         // Update progress bar styles
    //         let mut status_values = vec![hunger_percent, mood_percent, health_percent, energy_percent];

    //         // Collect all progress bars
    //         let mut all_bars: Vec<_> = status_bars.iter_mut().collect();

    //         // Ensure enough progress bars
    //         for (i, bar) in all_bars.iter_mut().enumerate() {
    //             if i < status_values.len() {
    //                 bar.width = Val::Percent(status_values[i] * 100.0);
    //             } else if i == status_values.len() {
    //                 // Experience bar
    //                 bar.width = Val::Percent(experience_percent * 100.0);
    //             }
    //         }

    //         // Update text display
    //         let status_text_values = vec![hunger_percent, mood_percent, health_percent, energy_percent, experience_percent];
    //         let mut text_iter = status_texts.iter_mut();

    //         for value in status_text_values {
    //             if let Some(mut text) = text_iter.next() {
    //                 // text.0 = vec![TextSpan::new(format!("{:.0}%", value * 100.0))];
    //             }
    //         }

    //         // Update affection text
    //         if let Ok(mut affection_text) = affection_texts.single_mut() {
    //             // affection_text.0 = vec![TextSpan::new(format!("Affection: {}", pet_stats.affection))];
    //         }

    //         // Update level text (next to experience bar)
    //         let status_texts: Vec<_> = status_text_query.iter().collect();
    //         if status_texts.len() >= 5 {
    //             // Find text related to experience bar (assuming it's the 5th one)
    //             // Note: A more precise matching method is needed here, this is just simplified handling
    //             // In practice, entity relationships or specific markers should be used to find the correct text
    //         }
    //     }
    // }

    // Handle button interaction
    pub fn handle_button_interactions(
        mut interaction_query: Query<(&InteractionButton, &Interaction, &mut BackgroundColor)>,
        _pet_query: Query<Entity, With<PetStats>>,
        _commands: Commands,
    ) {
        for (_button, interaction, mut background_color) in &mut interaction_query {
            // Button visual feedback
            match *interaction {
                Interaction::Hovered => {
                    *background_color = Color::srgb(0.5, 0.5, 0.5).into();
                }
                Interaction::Pressed => {
                    *background_color = Color::srgb(0.8, 0.8, 0.8).into();

                    // // Send interaction event
                    // if let Ok(pet_entity) = pet_query.single() {
                    //     commands.spawn(PetInteractionEvent {
                    //         interaction_type: button.0,
                    //         target: pet_entity,
                    //         position: None, // UI interaction doesn't need position
                    //     });
                    // }
                }
                Interaction::None => {
                    *background_color = Color::srgb(0.5, 0.5, 0.5).into();
                }
            }
        }
    }

    // Save game system
    pub fn save_game_system(
        _save_events: MessageReader<SaveGameEvent>,
        _result_events: MessageWriter<GameSaveResultEvent>,
        _game_time: Res<GameTime>,
        _pet_query: Query<&PetStats>,
        _inventory: Res<Inventory>,
    ) {
        // for event in save_events.iter() {
        //     match save_game(event.slot, &game_time, &pet_query, &inventory) {
        //         Ok(message) => {
        //             result_events.send(GameSaveResultEvent {
        //                 success: true,
        //                 message,
        //             });
        //         },
        //         Err(error) => {
        //             result_events.send(GameSaveResultEvent {
        //                 success: false,
        //                 message: error.to_string(),
        //             });
        //         },
        //     }
        // }
    }

    // Load game system
    pub fn load_game_system(
        _load_events: MessageReader<LoadGameEvent>,
        _result_events: MessageWriter<GameLoadResultEvent>,
        _game_time: Res<GameTime>,
        _pet_query: Query<&PetStats>,
        _inventory: Res<Inventory>,
    ) {
        // for event in &load_events {
        // match load_game(event.slot, &mut game_time, &mut pet_query, &mut inventory) {
        //     Ok(message) => {
        //         result_events.send(GameLoadResultEvent {
        //             success: true,
        //             message,
        //         });
        //     },
        //     Err(error) => {
        //         result_events.send(GameLoadResultEvent {
        //             success: false,
        //             message: error.to_string(),
        //         });
        //     },
        // }
        // }
    }

    // Save game implementation
    fn save_game(
        slot: u8,
        _game_time: &GameTime,
        _pet_query: &Query<&PetStats>,
        _inventory: &Inventory,
    ) -> Result<String, std::io::Error> {
        // Get pet status
        // let pet_stats = if let Ok(stats) = pet_query.single() {
        //     stats.clone()
        // } else {
        //     PetStats::default()
        // };

        // // Create save data
        // let save_data = GameSaveData {
        //     version: "1.0.0".to_string(),
        //     save_time: SystemTime::now()
        //         .duration_since(SystemTime::UNIX_EPOCH)?
        //         .as_secs().to_string(),
        //     game_time: game_time.clone(),
        //     pet_stats,
        //     inventory: inventory.clone(),
        // };

        // // Serialize data
        // let json_data = serde_json::to_string_pretty(&save_data)?;

        // // Ensure save directory exists
        // let save_dir = PathBuf::from("saves");
        // create_dir_all(&save_dir)?;

        // // Write to file
        // let save_path = save_dir.join(format!("save_slot_{}.json", slot));
        // std::fs::write(&save_path, json_data)?;

        Ok(format!("Game saved to slot {}!", slot))
    }

    // Load game implementation
    fn load_game(
        slot: u8,
        game_time: &mut GameTime,
        pet_query: &mut Query<&mut PetStats>,
        inventory: &mut Inventory,
    ) -> Result<String, std::io::Error> {
        // Read save file
        let save_path = PathBuf::from("saves").join(format!("save_slot_{}.json", slot));

        if !save_path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Save slot {} does not exist", slot),
            ));
        }

        let json_data = std::fs::read_to_string(save_path)?;

        // Deserialize data
        let save_data: GameSaveData = serde_json::from_str(&json_data)?;

        // Update game state
        *game_time = save_data.game_time;
        *inventory = save_data.inventory;

        // Update pet status
        if let Ok(mut pet_stats) = pet_query.single_mut() {
            *pet_stats = save_data.pet_stats;
        }

        Ok(format!("Game loaded from slot {}!", slot))
    }
}

// =============================
// Utility functions
// =============================

// Limit value within 0-100 range
fn clamp_to_range(value: i32) -> u8 {
    if value < 0 {
        0
    } else if value > 100 {
        100
    } else {
        value as u8
    }
}
