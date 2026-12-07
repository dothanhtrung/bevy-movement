//! Move object by mouse click with path finding provided by bevy_northstar.
//! You will need to set up your grid with bevy_northstar first.
//! Consider remove northstar support because its coordinate system and grid size is ambious, unstable and hard to use.

use bevy::color::palettes::basic::{
    RED,
    WHITE,
};
use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_movement::MovementPluginAnyState;
use bevy_movement::linear::{
    GridInfo,
    LinearMovement,
    MovementType,
};
use bevy_movement::mouse_control::MouseMovementObject;
use bevy_northstar::CardinalGrid;
use bevy_northstar::components::AgentPos;
use bevy_northstar::plugin::NorthstarPlugin;
use bevy_northstar::prelude::{
    CardinalNeighborhood,
    GridSettingsBuilder,
    Nav,
};

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            name: Some(String::from("bevy")),
            resolution: WindowResolution::new(1280, 720),
            ..default()
        }),
        ..default()
    }));

    // NorthstarPlugin for path finding
    app.add_plugins(NorthstarPlugin::<CardinalNeighborhood>::default());

    app.add_plugins(MovementPluginAnyState::any()) // This plugin
        .add_systems(Startup, setup);

    app.run();
}

fn setup(mut commands: Commands, window: Single<&Window>, mut grid_info: ResMut<GridInfo>) {
    let window_width = window.width();
    let window_height = window.height();

    // Let this plugin know about grid offset and tile size.
    // This offset and tile size should be same with the value you set for Northstar
    let tile_size = Vec3::splat(32.);
    grid_info.tile_size = tile_size;
    grid_info.grid_offset = Vec3::new(-window_width / 2. + 16., -window_height / 2. + 16., 0.0);
    let grid_size = UVec2::new(
        (window_width / tile_size.x) as u32,
        (window_height / tile_size.y) as u32,
    );

    // Obstacle
    info!("grid_size: {:?}", grid_size);
    for i in 0..grid_size.x {
        for j in 0..grid_size.y {
            if i % 2 == 0 && j % 2 == 0 {
                commands.spawn((
                    Sprite {
                        color: WHITE.into(),
                        custom_size: Some(Vec2::new(tile_size.x, tile_size.y)),
                        ..default()
                    },
                    Transform::from_xyz(
                        i as f32 * tile_size.x + grid_info.grid_offset.x,
                        j as f32 * tile_size.y + grid_info.grid_offset.y,
                        0.,
                    ),
                ));
            }
        }
    }

    // Movement object
    commands.spawn((
        AgentPos(UVec3::ZERO),
        Transform::from_translation(grid_info.grid_offset),
        MouseMovementObject::default(), // Move by mouse input
        Sprite {
            color: RED.into(),
            custom_size: Some(Vec2::new(tile_size.x, tile_size.y)),
            ..default()
        },
        LinearMovement {
            movement_type: MovementType::Linear(1000.),
            ..default()
        },
    ));

    // Set up Northstar grid
    let grid_settings = GridSettingsBuilder::new_2d(grid_size.x, grid_size.y)
        .chunk_size(8)
        .build();
    let mut grid = CardinalGrid::new(&grid_settings);
    for x in 0..grid.width() {
        for y in 0..grid.height() {
            // Create some staggered impassable cells.
            if x % 2 == 0 && y % 2 == 0 {
                grid.set_nav(UVec3::new(x, y, 0), Nav::Impassable);
            }
        }
    }
    grid.build();
    commands.spawn(grid);

    commands.spawn(Camera2d);
}
