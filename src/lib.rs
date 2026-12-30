
use bevy::prelude::*;

#[bevy_main]
pub fn main() {
    run();
}

const BG: Color = Color::srgb(0.055, 0.075, 0.065);
const PANEL: Color = Color::srgb(0.10, 0.14, 0.12);
const BTN: Color = Color::srgb(0.18, 0.25, 0.20);
const ACTIVE: Color = Color::srgb(0.30, 0.42, 0.25);

#[derive(Resource, Default)]
struct GameData {
    wood: u32,
    stone: u32,
    berries: u32,
    apples: u32,
    meat: u32,
    wooden_axe: bool,
    wooden_pickaxe: bool,
    stone_axe: bool,
    stone_pickaxe: bool,
    sword: bool,
    walls: u32,
    floors: u32,
    inventory_open: bool,
    tab: MenuTab,
    message: String,
    hotbar: [Option<&'static str>; 5],
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum MenuTab {
    #[default]
    Crafting,
    Build,
    Tools,
}

#[derive(Component)]
struct InfoText;

#[derive(Component)]
struct MessageText;

#[derive(Component)]
struct HotbarText;

#[derive(Component)]
struct ActionButton(Action);

#[derive(Clone, Copy)]
enum Action {
    GatherWood,
    GatherStone,
    GatherBerry,
    GatherApple,
    OpenCrafting,
    OpenBuild,
    OpenTools,
    Close,
    CraftAxe,
    CraftPickaxe,
    CraftStoneAxe,
    CraftStonePickaxe,
    CraftSword,
    BuildWall,
    BuildFloor,
}

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "WILD FOREST".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<GameData>()
        .add_systems(Startup, setup)
        .add_systems(Update, (
            button_system,
            refresh_ui,
            camera_controls,
        ))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut data: ResMut<GameData>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 7.0, 12.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Mesh3d(meshes.add(
            Plane3d::default().mesh().size(60.0, 60.0)
        )),
        MeshMaterial3d(materials.add(
            Color::srgb(0.16, 0.30, 0.16)
        )),
        Transform::default(),
    ));

    for (x, z) in [
        (-5., -3.),
        (-3., -6.),
        (4., -4.),
        (6., 2.),
        (-6., 4.),
        (2., 5.),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.65, 3.0, 0.65))),
            MeshMaterial3d(materials.add(
                Color::srgb(0.28, 0.16, 0.08)
            )),
            Transform::from_xyz(x, 1.5, z),
        ));

        commands.spawn((
            Mesh3d(meshes.add(
                Sphere::new(1.55).mesh().ico(2).unwrap()
            )),
            MeshMaterial3d(materials.add(
                Color::srgb(0.08, 0.34, 0.13)
            )),
            Transform::from_xyz(x, 3.2, z),
        ));
    }

    for (x, z) in [
        (-2., 1.),
        (3., -1.),
        (0., -5.),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 0.7, 1.0))),
            MeshMaterial3d(materials.add(
                Color::srgb(0.35, 0.36, 0.37)
            )),
            Transform::from_xyz(x, 0.35, z),
        ));
    }

    data.hotbar[0] = Some("Stone");

    build_ui(&mut commands, &data);
}

fn build_ui(commands: &mut Commands, data: &GameData) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(14.0)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    )).with_children(|root| {

        root.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        }).with_children(|top| {
            top.spawn((
                Text::new("WILD FOREST"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            spawn_button(
                top,
                "MENU",
                Action::OpenCrafting,
            );
        });

        root.spawn(Node {
            width: Val::Px(460.0),
            max_width: Val::Percent(95.0),
            padding: UiRect::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        })
        .insert(BackgroundColor(PANEL))
        .with_children(|panel| {

            panel.spawn((
                Text::new("RESOURCES"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.9, 0.8)),
            ));

            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                InfoText,
            ));

            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.8, 0.45)),
                MessageText,
            ));

            panel.spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            }).with_children(|row| {
                spawn_button(row, "+ Gather wood", Action::GatherWood);
                spawn_button(row, "+ Gather stone", Action::GatherStone);
                spawn_button(row, "+ Berry", Action::GatherBerry);
                spawn_button(row, "+ Apple", Action::GatherApple);
            });

            panel.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                ..default()
            }).with_children(|row| {
                spawn_button(row, "CRAFTING", Action::OpenCrafting);
                spawn_button(row, "BUILD", Action::OpenBuild);
                spawn_button(row, "TOOLS", Action::OpenTools);
                spawn_button(row, "CLOSE", Action::Close);
            });

            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                HotbarText,
            ));

            panel.spawn((
                Text::new("CRAFTING / BUILD / TOOLS"),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.95, 0.7)),
            ));

            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            panel.spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            }).with_children(|row| {
                spawn_button(row, "Wooden axe: 3 wood", Action::CraftAxe);
                spawn_button(row, "Wooden pickaxe: 3 wood", Action::CraftPickaxe);
                spawn_button(row, "Stone axe: 2 wood + 3 stone", Action::CraftStoneAxe);
                spawn_button(row, "Stone pickaxe: 2 wood + 4 stone", Action::CraftStonePickaxe);
                spawn_button(row, "Sword: 2 wood + 3 stone", Action::CraftSword);
                spawn_button(row, "Build wall: 4 wood", Action::BuildWall);
                spawn_button(row, "Build floor: 3 wood", Action::BuildFloor);
            });
        });

        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(5.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        })
        .insert(BackgroundColor(Color::srgba(0.02, 0.03, 0.02, 0.85)))
        .with_children(|bar| {
            for i in 0..5 {
                bar.spawn((
                    Node {
                        width: Val::Px(70.0),
                        height: Val::Px(58.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(
                        if i == 0 { ACTIVE } else { BTN }
                    ),
                )).with_children(|slot| {
                    let item = data.hotbar[i].unwrap_or("Empty");

                    slot.spawn((
                        Text::new(format!("{}\n{}", i + 1, item)),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });
    });
}

fn spawn_button(
    parent: &mut ChildBuilder,
    label: &str,
    action: Action,
) {
    parent.spawn((
        Button,
        Node {
            padding: UiRect::axes(
                Val::Px(10.0),
                Val::Px(8.0),
            ),
            ..default()
        },
        BackgroundColor(BTN),
        ActionButton(action),
    )).with_children(|b| {
        b.spawn((
            Text::new(label),
            TextFont {
                font_size: 13.0,
                ..default()
            },
            TextColor(Color::WHITE),
        ));
    });
}

fn button_system(
    mut q: Query<
        (&Interaction, &ActionButton, &mut BackgroundColor),
        Changed<Interaction>
    >,
    mut data: ResMut<GameData>,
) {
    for (interaction, button, mut color) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(ACTIVE);

                match button.0 {
                    Action::GatherWood => {
                        data.wood += 1;
                        data.message = "You collected 1 wood.".into();
                    }

                    Action::GatherStone => {
                        data.stone += 1;
                        data.message = "You collected 1 stone.".into();
                    }

                    Action::GatherBerry => {
                        data.berries += 1;
                        data.message = "You collected 1 berry.".into();
                    }

                    Action::GatherApple => {
                        data.apples += 1;
                        data.message = "Lucky find: 1 apple!".into();
                    }

                    Action::OpenCrafting => {
                        data.inventory_open = true;
                        data.tab = MenuTab::Crafting;
                        data.message = "Crafting recipes.".into();
                    }

                    Action::OpenBuild => {
                        data.inventory_open = true;
                        data.tab = MenuTab::Build;
                        data.message = "Choose a building piece.".into();
                    }

                    Action::OpenTools => {
                        data.inventory_open = true;
                        data.tab = MenuTab::Tools;
                        data.message = "Available tools.".into();
                    }

                    Action::Close => {
                        data.inventory_open = false;
                        data.message = "Menu closed.".into();
                    }

                    Action::CraftAxe => {
                        if data.wood >= 3 {
                            data.wood -= 3;
                            data.wooden_axe = true;
                            data.message = "Crafted wooden axe!".into();
                            add_hotbar(&mut data, "Wood Axe");
                        } else {
                            data.message = "Need 3 wood.".into();
                        }
                    }

                    Action::CraftPickaxe => {
                        if data.wood >= 3 {
                            data.wood -= 3;
                            data.wooden_pickaxe = true;
                            data.message = "Crafted wooden pickaxe!".into();
                            add_hotbar(&mut data, "Wood Pick");
                        } else {
                            data.message = "Need 3 wood.".into();
                        }
                    }

                    Action::CraftStoneAxe => {
                        if data.wooden_axe && data.wood >= 2 && data.stone >= 3 {
                            data.wood -= 2;
                            data.stone -= 3;
                            data.stone_axe = true;
                            data.message = "Crafted stone axe!".into();
                            add_hotbar(&mut data, "Stone Axe");
                        } else {
                            data.message = "Requires wooden axe, 2 wood and 3 stone.".into();
                        }
                    }

                    Action::CraftStonePickaxe => {
                        if data.wooden_pickaxe && data.wood >= 2 && data.stone >= 4 {
                            data.wood -= 2;
                            data.stone -= 4;
                            data.stone_pickaxe = true;
                            data.message = "Crafted stone pickaxe!".into();
                            add_hotbar(&mut data, "Stone Pick");
                        } else {
                            data.message = "Requires wooden pickaxe, 2 wood and 4 stone.".into();
                        }
                    }

                    Action::CraftSword => {
                        if data.wood >= 2 && data.stone >= 3 {
                            data.wood -= 2;
                            data.stone -= 3;
                            data.sword = true;
                            data.message = "Crafted stone sword!".into();
                            add_hotbar(&mut data, "Stone Sword");
                        } else {
                            data.message = "Need 2 wood and 3 stone.".into();
                        }
                    }

                    Action::BuildWall => {
                        if data.wood >= 4 {
                            data.wood -= 4;
                            data.walls += 1;
                            data.message = "Wall added to inventory.".into();
                            add_hotbar(&mut data, "Wall");
                        } else {
                            data.message = "Need 4 wood.".into();
                        }
                    }

                    Action::BuildFloor => {
                        if data.wood >= 3 {
                            data.wood -= 3;
                            data.floors += 1;
                            data.message = "Floor added to inventory.".into();
                            add_hotbar(&mut data, "Floor");
                        } else {
                            data.message = "Need 3 wood.".into();
                        }
                    }
                }
            }

            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.25, 0.34, 0.27));
            }

            Interaction::None => {
                *color = BackgroundColor(BTN);
            }
        }
    }
}

fn add_hotbar(data: &mut GameData, item: &'static str) {
    if let Some(slot) = data.hotbar.iter_mut().find(|s| s.is_none()) {
        *slot = Some(item);
    } else {
        data.message.push_str(" Hotbar full.");
    }
}

fn refresh_ui(
    data: Res<GameData>,
    mut info: Query<&mut Text, With<InfoText>>,
    mut msg: Query<&mut Text, With<MessageText>>,
    mut hotbar: Query<&mut Text, With<HotbarText>>,
) {
    if !data.is_changed() {
        return;
    }

    for mut t in &mut info {
        **t = format!(
            "Wood: {} | Stone: {} | Berries: {} | Apples: {} | Meat: {}\nWalls: {} | Floors: {}",
            data.wood,
            data.stone,
            data.berries,
            data.apples,
            data.meat,
            data.walls,
            data.floors,
        ).into();
    }

    for mut t in &mut msg {
        **t = data.message.clone().into();
    }

    for mut t in &mut hotbar {
        **t = format!(
            "HOTBAR  {} | {} | {} | {} | {}",
            slot(&data, 0),
            slot(&data, 1),
            slot(&data, 2),
            slot(&data, 3),
            slot(&data, 4),
        ).into();
    }
}

fn slot(data: &GameData, i: usize) -> &str {
    data.hotbar[i].unwrap_or("Empty")
}

fn camera_controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
    time: Res<Time>,
) {
    let Ok(mut t) = camera.get_single_mut() else {
        return;
    };

    let mut dir = Vec3::ZERO;

    if keys.pressed(KeyCode::KeyW) {
        dir.z -= 1.0;
    }

    if keys.pressed(KeyCode::KeyS) {
        dir.z += 1.0;
    }

    if keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }

    if keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }

    t.translation += dir.normalize_or_zero() * time.delta_secs() * 4.0;
}
