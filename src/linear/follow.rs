use crate::{
    Destination,
    NextDes,
    linear::LinearMovement,
};
use bevy::prelude::{
    Commands,
    Component,
    Entity,
    Query,
    Transform,
};

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Clone)]
#[require(LinearMovement)]
pub struct FollowTarget {
    pub target: Entity,
    pub is_chain: bool,
}

impl FollowTarget {
    pub fn from_target(target: Entity) -> Self {
        Self {
            target,
            is_chain: false,
        }
    }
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
        }
    }
}
