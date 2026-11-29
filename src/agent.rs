use bevy::prelude::*;
use brab::{self, network::NeuralNetwork};

// for every X ticks we will ask the agent to take a decision

#[derive(Component)]
struct Episode {
    id: i32,
    score: f32,
    network: NeuralNetwork<'static>,
}

#[derive(Component)]
struct Agent;

struct AgentPlugin;
impl Plugin for AgentPlugin {
    fn build(&self, app: &mut App) {}
}

fn spawn_agent() {}
fn take_action() {}
