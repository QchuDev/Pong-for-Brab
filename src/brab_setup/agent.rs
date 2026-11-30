use bevy::prelude::*;
use brab::{self, network::NeuralNetwork};

#[derive(Component)]
struct Environment;

#[derive(Component)]
struct Agent {
    id: u32,
    score: f32,
    brain: NeuralNetwork<'static>,
}

fn spawn_agent() {}
fn take_action() {}
