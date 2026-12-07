use crate::{
    Arrived,
    Destination,
    NextDes,
    linear::LinearMovement,
};
use bevy::{
    ecs::{
        event::EntityEvent,
        observer::On,
    },
    prelude::{
        Commands,
        Component,
        Entity,
        Query,
        Transform,
    },
};

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Clone)]
#[require(LinearMovement)]
pub struct FollowTarget {
    pub target: Entity,
    pub caught_distance: f32,
    pub is_chain: bool,
}

impl FollowTarget {
    pub fn from_target(target: Entity) -> Self {
        Self {
            target,
            caught_distance: 0.,
            is_chain: false,
        }
    }
}

#[derive(EntityEvent)]
pub struct CatchUp {
    pub entity: Entity,
    pub target: Entity,
}

#[derive(EntityEvent)]
pub struct TargetLost {
    pub entity: Entity,
    pub target: Entity,
}

// TODO: Predict the target position
// TODO: Allow to only check the target pos on timer to avoid flooding event
pub(crate) fn following(
    mut commands: Commands,
    query: Query<(Entity, &LinearMovement, &FollowTarget)>,
    targets: Query<&Transform>,
) {
    for (entity, movement, follow) in query.iter() {
        if let Ok(target) = targets.get(follow.target)
            && (movement.des.is_empty() || target.translation != movement.des.last().unwrap().pos)
        {
            commands.trigger(NextDes {
                entity,
                des: Destination::from_pos(target.translation),
                is_chain: follow.is_chain,
            });
        } else {
            commands.trigger(TargetLost {
                entity,
                target: follow.target,
            });
            commands.entity(entity).remove::<FollowTarget>();
        }
    }
}

pub(crate) fn catch_up(
    trigger: On<Arrived>,
    mut commands: Commands,
    query: Query<(Entity, &LinearMovement, &FollowTarget)>,
    transforms: Query<&Transform>,
) {
    let Ok((entity, movement, target)) = query.get(trigger.entity) else {
        return;
    };
    let Ok(main_object) = transforms.get(entity) else {
        return;
    };
    let Ok(target_object) = transforms.get(target.target) else {
        return;
    };

    let distance = main_object.translation.distance(target_object.translation);
    if distance <= movement.epsilon || distance < target.caught_distance {
        commands.trigger(CatchUp {
            entity,
            target: target.target,
        });
    }
}
