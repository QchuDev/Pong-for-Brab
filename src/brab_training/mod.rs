use bevy::prelude::*;
use brab::bevy::{Action, Brain, Observation};

pub struct TrainingPlugin;
impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, add_fitness);
    }
}

#[derive(Component)]
struct Fitness(f32);

fn add_fitness(
    mut commands: Commands,
    agents: Query<Entity, (With<Observation>, With<Brain>, With<Action>)>,
) {
    for agent_id in agents {
        commands.entity(agent_id).insert(Fitness(0.));
    }
}
