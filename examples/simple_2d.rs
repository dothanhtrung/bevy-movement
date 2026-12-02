use bevy::color::palettes::basic::WHITE;
use bevy::prelude::*;
use bevy_movement::linear::follow::FollowTarget;
use bevy_movement::linear::{
    LinearMovement,
    MovementType,
    StepConfig,
};
use bevy_movement::{
    Arrived,
    MovementPluginAnyState,
    NextDes,
};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins,))
        .add_plugins(MovementPluginAnyState::any())
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    let linear_id = commands
        .spawn((
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
            Sprite {
                color: WHITE.into(),
                custom_size: Some(Vec2::new(64., 64.)),
                ..default()
            },
            LinearMovement {
                movement_type: MovementType::Linear(50.),
                ..default()
            },
        ))
        .observe(arrived)
        .id();
    commands.spawn((
        Transform::from_xyz(-128., 0., 0.),
        Sprite {
            color: WHITE.into(),
            custom_size: Some(Vec2::new(64., 64.)),
            ..default()
        },
        LinearMovement {
            movement_type: MovementType::Linear(40.),
            ..default()
        },
        FollowTarget {
            target: linear_id,
            is_chain: false,
        },
    ));
    let stepper_id = commands
        .spawn((
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
            Sprite {
                color: WHITE.into(),
                custom_size: Some(Vec2::new(64., 64.)),
                ..default()
            },
            LinearMovement {
                movement_type: MovementType::Stepper(StepConfig::new(50., 0.25)),
                ..default()
            },
        ))
        .observe(arrived)
        .id();

    commands.spawn(Camera2d);

    commands.trigger(NextDes::new(linear_id, Vec3::ZERO));
    commands.trigger(NextDes::new(stepper_id, Vec3::ZERO));
}

fn arrived(trigger: On<Arrived>, mut commands: Commands) {
    let next_pos = Vec3::new(fastrand::i32(-640..640) as f32, fastrand::i32(-360..360) as f32, 0.);

    // New destination
    commands.trigger(NextDes::new(trigger.entity, next_pos));
}
