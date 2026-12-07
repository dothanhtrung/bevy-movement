pub mod circle;
pub mod follow;

use crate::linear::circle::{
    CircleMovement,
    circle_travel,
};
use crate::linear::follow::{
    catch_up,
    following,
};
use crate::{
    Arrived,
    Destination,
    NextDes,
};
#[cfg(feature = "collider_2d")]
use avian2d::prelude::{
    LinearVelocity,
    PhysicsSchedulePlugin,
};
#[cfg(feature = "collider_3d")]
use avian3d::prelude::{
    LinearVelocity,
    PhysicsSchedulePlugin,
};
use bevy::app::App;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::query::{
    With,
    Without,
};
#[cfg(feature = "experimental_path_finding")]
use bevy::prelude::Resource;
use bevy::prelude::{
    Commands,
    Component,
    Entity,
    IntoScheduleConfigs,
    On,
    Plugin,
    Query,
    Res,
    States,
    Time,
    Transform,
    Update,
    Vec3,
    Vec3Swizzles,
    in_state,
};
use bevy::time::{
    Timer,
    TimerMode,
};
use bevy_auto_timer::{
    AutoTimer,
    AutoTimerFinished,
    AutoTimerPlugin,
};
#[cfg(feature = "experimental_path_finding")]
use bevy_northstar::prelude::{
    AgentPos,
    NextPos,
};
use std::time::Duration;

pub(crate) struct LinearMovementPlugin<T>
where
    T: States,
{
    pub states: Vec<T>,
}

impl<T> LinearMovementPlugin<T>
where
    T: States,
{
    pub(crate) fn new(states: Vec<T>) -> Self {
        Self { states }
    }
}

impl<T> Plugin for LinearMovementPlugin<T>
where
    T: States,
{
    fn build(&self, app: &mut App) {
        #[cfg(any(feature = "collider_2d", feature = "collider_3d"))]
        if !app.is_plugin_added::<PhysicsSchedulePlugin>() {
            panic!("LinearMovementPlugin with 'physic' feature requires avian PhysicsPlugins. Add it first!");
        }

        if !app.is_plugin_added::<AutoTimerPlugin>() {
            app.add_plugins(AutoTimerPlugin);
        }

        let common_systems = (circle_travel, check_arrived, straight_travel, stepper_check, following);
        #[cfg(feature = "experimental_path_finding")]
        let path_finding_systems = (update_travel_stop,);

        #[cfg(feature = "experimental_path_finding")]
        app.insert_resource(GridInfo::default());

        app.add_observer(next_des).add_observer(catch_up);

        if self.states.is_empty() {
            app.add_systems(Update, common_systems);
            #[cfg(feature = "experimental_path_finding")]
            app.add_systems(Update, path_finding_systems);
        } else {
            for state in &self.states {
                app.add_systems(Update, common_systems.run_if(in_state(state.clone())));
                #[cfg(feature = "experimental_path_finding")]
                app.add_systems(Update, path_finding_systems.run_if(in_state(state.clone())));
            }
        }
    }
}

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Clone, PartialEq, Default)]
pub struct StepConfig {
    pub speed: f32,
    /// Time to take one step in second
    pub step_timer: f32,
    /// Time to stay still between 2 steps in second
    pub still_timer: f32,
    pub is_stepping: bool,
}

impl StepConfig {
    pub fn new(speed: f32, timer: f32) -> Self {
        Self {
            speed,
            step_timer: timer,
            still_timer: timer,
            is_stepping: true,
        }
    }

    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn with_step_timer(mut self, timer: f32) -> Self {
        self.step_timer = timer;
        self
    }

    pub fn with_still_timer(mut self, timer: f32) -> Self {
        self.still_timer = timer;
        self
    }
}

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Clone, PartialEq)]
pub enum MovementType {
    Linear(f32),
    Stepper(StepConfig),
}

#[derive(Component)]
struct StepperTimer;

#[derive(Component, Default)]
pub(crate) struct MovementBuilder;

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Clone)]
#[require(MovementBuilder)]
pub struct LinearMovement {
    pub movement_type: MovementType,

    pub des: Vec<Destination>,

    /// Repeat destination
    pub is_repeated: bool,

    pub is_freezed: bool,

    pub is_stopped: bool,

    /// Minimal distance to consider object is arrived
    pub epsilon: f32,

    pub offset: Vec3,
}

impl Default for LinearMovement {
    fn default() -> Self {
        Self {
            movement_type: MovementType::Linear(0.),
            des: Vec::new(),
            is_repeated: false,
            is_freezed: false,
            is_stopped: false,
            epsilon: 1e-4,
            offset: Vec3::ZERO,
        }
    }
}

impl LinearMovement {
    pub fn freeze(&mut self) {
        self.is_freezed = true;
    }

    pub fn go(&mut self) {
        self.is_freezed = false;
    }

    /// Stop current movement
    pub fn stop(&mut self) {
        self.des = Vec::new();
        self.is_stopped = true;
    }

    pub fn speed(&self) -> f32 {
        match &self.movement_type {
            MovementType::Linear(_speed) => *_speed,
            MovementType::Stepper(step_config) => {
                if !step_config.is_stepping {
                    0.
                } else {
                    step_config.speed
                }
            }
        }
    }
}

#[cfg(feature = "experimental_path_finding")]
#[derive(Resource, Default)]
pub struct GridInfo {
    pub tile_size: Vec3,
    pub grid_offset: Vec3,
}

fn stepper_check(
    mut commands: Commands,
    query: Query<(Entity, Option<&LinearMovement>, Option<&CircleMovement>), With<MovementBuilder>>,
) {
    for (e, straight_movement, circle_movement) in query.iter() {
        let config = if let Some(movement) = straight_movement {
            if let MovementType::Stepper(config) = &movement.movement_type { Some(config) } else { None }
        } else if let Some(movement) = circle_movement {
            if let MovementType::Stepper(config) = &movement.movement_type { Some(config) } else { None }
        } else {
            None
        };

        if let Some(config) = config {
            let timer_sec = if config.is_stepping { config.step_timer } else { config.still_timer };
            commands.entity(e).remove::<MovementBuilder>();
            commands.entity(e).with_children(|p| {
                p.spawn((
                    StepperTimer,
                    AutoTimer::default().with_timer(0, Timer::from_seconds(timer_sec, TimerMode::Once)),
                ))
                .observe(on_step_timer_finished);
            });
        }
    }
}

fn on_step_timer_finished(
    trigger: On<AutoTimerFinished>,
    mut movements: Query<(Option<&mut LinearMovement>, Option<&mut CircleMovement>), Without<MovementBuilder>>,
    mut timer: Query<(&ChildOf, &mut AutoTimer), With<StepperTimer>>,
) {
    if let Ok((parent, mut timer)) = timer.get_mut(trigger.entity) {
        let Some(timer) = timer.timers.get_mut(&0) else {
            return;
        };
        timer.pause();
        if let Ok((straight_movement, circle_movement)) = movements.get_mut(parent.0) {
            if let Some(mut movement) = straight_movement {
                if let MovementType::Stepper(config) = &mut movement.movement_type {
                    if config.is_stepping {
                        config.is_stepping = false;
                        timer.set_duration(Duration::from_secs_f32(config.still_timer));
                    } else {
                        config.is_stepping = true;
                        timer.set_duration(Duration::from_secs_f32(config.step_timer));
                    }

                    timer.reset();
                    timer.unpause();
                }
            }
            if let Some(mut movement) = circle_movement {
                if let MovementType::Stepper(config) = &mut movement.movement_type {
                    if config.is_stepping {
                        config.is_stepping = false;
                        timer.set_duration(Duration::from_secs_f32(config.still_timer));
                    } else {
                        config.is_stepping = true;
                        timer.set_duration(Duration::from_secs_f32(config.step_timer));
                    }

                    timer.reset();
                    timer.unpause();
                }
            }
        }
    }
}

// Travel without collider
#[cfg(not(any(feature = "collider_2d", feature = "collider_3d")))]
fn straight_travel(time: Res<Time>, mut query: Query<(&mut Transform, &LinearMovement)>) {
    for (mut transform, movement) in query.iter_mut() {
        if movement.des.is_empty() || movement.is_freezed {
            continue;
        }

        let des = movement.des.first().unwrap();
        let velocity = if let Some(custom_v) = des.custom_velocity { custom_v } else { movement.speed() };

        let v = velocity * time.delta_secs();
        let next_stop = movement.des.first().unwrap().pos + movement.offset;

        if cfg!(feature = "2d") {
            let xy = transform.translation.xy().move_towards(next_stop.xy(), v);
            transform.translation.x = xy.x;
            transform.translation.y = xy.y;
        } else {
            let xyz = transform.translation.move_towards(next_stop, v);
            transform.translation = xyz;
        }
    }
}

// Travel with collider
#[cfg(any(feature = "collider_2d", feature = "collider_3d"))]
fn straight_travel(mut query: Query<(&mut Transform, &mut LinearMovement, &mut LinearVelocity)>, time: Res<Time>) {
    for (mut transform, mut movement, mut velocity) in query.iter_mut() {
        if movement.is_stopped {
            *velocity = LinearVelocity::ZERO;
            movement.is_stopped = false;
            continue;
        }
        if movement.des.is_empty() || movement.is_freezed {
            continue;
        }

        let des = movement.des.first().unwrap();
        let flat_vel = if let Some(custom_v) = des.custom_velocity { custom_v } else { movement.speed() };
        let next_stop = movement.des.first().unwrap().pos + movement.offset;
        #[cfg(feature = "collider_3d")]
        let direction = next_stop - transform.translation;
        #[cfg(feature = "collider_2d")]
        let direction = next_stop.xy() - transform.translation.xy();

        let len = direction.length();
        if len <= flat_vel * time.delta_secs() {
            *velocity = LinearVelocity::ZERO;
            // FIXME: If the destination is closer than the distance object can travel in 1 tick,
            //        the object will go through the collider when enable physic
            transform.translation = next_stop;
        } else {
            **velocity = direction / len * flat_vel;
        }
    }
}

fn check_arrived(
    mut commands: Commands,
    #[cfg(not(feature = "experimental_path_finding"))] mut query: Query<(
        &Transform,
        &mut LinearMovement,
        Entity,
        Entity,
        Entity,
    )>,
    #[cfg(feature = "experimental_path_finding")] mut query: Query<(
        &Transform,
        &mut LinearMovement,
        Entity,
        &mut AgentPos,
        &NextPos,
    )>,
) {
    for (transform, mut movement, e, mut _agent_pos, _next_pos) in query.iter_mut() {
        if movement.des.is_empty() || movement.is_freezed {
            continue;
        }
        let next_stop = movement.des.first().unwrap().pos + movement.offset;
        let mut arrived = false;
        if cfg!(feature = "2d") {
            if transform.translation.xy().distance(next_stop.xy()) <= movement.epsilon {
                arrived = true;
            }
        } else {
            if transform.translation.distance(next_stop) <= movement.epsilon {
                arrived = true;
            }
        }

        if arrived {
            commands.trigger(Arrived {
                entity: e,
                pos: next_stop,
            });
            if movement.is_repeated {
                let first_des = movement.as_ref().des.first().unwrap().clone();
                movement.des.push(first_des);
            }
            movement.des.remove(0);

            #[cfg(feature = "experimental_path_finding")]
            {
                _agent_pos.0 = _next_pos.0;
                commands.entity(e).remove::<NextPos>();
            }
        }
    }
}

#[cfg(feature = "experimental_path_finding")]
fn update_travel_stop(mut query: Query<(&NextPos, &mut LinearMovement)>, grid_info: Res<GridInfo>) {
    for (next_pos, mut movement) in query.iter_mut() {
        let next_pos_f = next_pos.0.as_vec3() * grid_info.tile_size + grid_info.grid_offset;
        if let Some(des) = movement.des.first() {
            if next_pos_f != des.pos {
                movement.des = vec![Destination::from_pos(next_pos_f)];
            }
        } else {
            movement.des = vec![Destination::from_pos(next_pos_f)];
        }
    }
}

fn next_des(trigger: On<NextDes>, mut query: Query<&mut LinearMovement>) {
    if let Ok(mut movement) = query.get_mut(trigger.entity) {
        if !trigger.is_chain {
            movement.des.clear();
        }
        movement.des.push(trigger.des.clone());
    }
}
