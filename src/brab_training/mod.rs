use bevy::prelude::*;
use brab::bevy::{
    algorithms::neuroevo::{NeuroEvo, NextGeneration},
    fitness::{Fitness, add_fitness_to_agents},
};

use crate::pong_core::{MatchId, ScoreEvent, Team};

#[derive(Resource)]
pub struct GenerationTime(Timer);

const SCORING_REWARD: f32 = 10.0;
const SCORING_PENALIZE: f32 = -2.5;

#[derive(Component)]
pub struct GenerationsTracker(pub usize);

pub struct TrainingPlugin;
impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GenerationTime(Timer::from_seconds(
            10.,
            TimerMode::Repeating,
        )))
        .add_systems(Startup, add_generation_tracker)
        .add_systems(PostStartup, add_fitness_to_agents)
        .add_systems(Update, end_generation)
        .add_observer(update_fitness)
        .add_observer(update_print_tracker)
        .add_plugins(NeuroEvo { best: 10 }); // taking the best 10 of the generation
    }
}

fn add_generation_tracker(mut commands: Commands) {
    commands.spawn((
        GenerationsTracker(0),
        Transform::from_translation(vec3(-5., -5., 0.)),
    ));
}

/// Update the fitness of agents after scoring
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

/// Trigger end of generation and reset of matches
fn end_generation(time: Res<Time>, mut commands: Commands, mut gen_timer: ResMut<GenerationTime>) {
    // Update timer & trigger NextGeneration
    gen_timer.0.tick(time.delta());
    if gen_timer.0.is_finished() {
        commands.trigger(NextGeneration);
    }
}

fn update_print_tracker(_: On<NextGeneration>, mut tracker: Single<&mut GenerationsTracker>) {
    tracker.0 += 1;
    println!("Generations:  {}", tracker.into_inner().0);
}
