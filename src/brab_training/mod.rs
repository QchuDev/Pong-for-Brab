use bevy::prelude::*;
use brab::bevy::{Action, Brain, Observation};

use crate::pong_core::{MatchId, ScoreEvent, Team};

const SCORING_REWARD: f32 = 5.0;
const SCORING_PENALIZE: f32 = -2.5;

pub struct TrainingPlugin;
impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, add_fitness_to_agents)
            .add_observer(update_fitness);
    }
}

#[derive(Component)]
pub struct Fitness(pub f32);

fn add_fitness_to_agents(
    mut commands: Commands,
    agents: Query<Entity, (With<Observation>, With<Brain>, With<Action>)>,
) {
    // adds Fitness to all agents
    for agent_id in agents {
        commands.entity(agent_id).insert(Fitness(0.));
    }
}

fn update_fitness(event: On<ScoreEvent>, agents: Query<(&MatchId, &Team, &mut Fitness)>) {
    for (id, team, mut fitness) in agents {
        // only the agents of the match where the goal happened
        if id.0 != event.match_id {
            continue;
        }
        if event.team == *team {
            // if its the one that made the goal
            fitness.0 += SCORING_REWARD;
        } else {
            // if its the one that received the goal
            fitness.0 += SCORING_PENALIZE;
        }
    }
}

fn track_updates() {}
