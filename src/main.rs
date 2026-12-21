use crate::{
    pong_core::{AgentAction, PongCorePlugin},
    pong_visuals::PongVisualsPlugin,
};
use bevy::prelude::*;
use brab::evolution::{
    environment::{BrabEnvironment, EnvReset, EnvStep},
    state::State,
};
use brab::{
    evolution::{population::Population, simulator::Simulator},
    network::config::NetworkConfig,
};
use nalgebra::{DVector, dvector};

mod pong_core;
mod pong_visuals;

// BRAB IMPLEMENTATIONS ===========================
// Initialize the environment with the BEVY's APP
// Where all the bevy environment is wrapped by Simulator
pub struct PongEnv {
    app: App,
    steps: usize,
}
impl PongEnv {
    fn new() -> Self {
        let mut app = App::default();
        app.insert_resource(AgentAction(0.)); // this where we tell the bevy's agent how to move
        app.add_plugins((DefaultPlugins, PongCorePlugin));
        app.finish();
        app.cleanup();
        Self { app: app, steps: 0 }
    }
}

impl BrabEnvironment for PongEnv {
    fn step(&mut self, action: DVector<f64>) -> EnvStep {
        // extract action
        let chosen_direction: f32 = action.argmax().0 as f32 - 1.; // choosing the most probable action
        // (if softmax)

        self.app.world_mut().resource_mut::<AgentAction>().0 = chosen_direction; // Agents direction

        // check for last step
        let has_finished = self.steps >= 1_200; // more than 10 steps?? out
        self.steps = if has_finished { 0 } else { self.steps + 1 };

        // initialize new_state and reward
        let new_state = State(dvector![]);
        let reward = 0;

        // update bevy's app + return Step Result to Simulator
        self.app.update();
        EnvStep::EnvOk(new_state, reward, has_finished)
    }

    fn reset(&mut self) -> EnvReset {
        // set the bevy world to the begginig
        EnvReset(State(DVector::zeros(10)))
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("watch") => {
            // Visual mode of pong
            App::default()
                .insert_resource(AgentAction(0.))
                .add_plugins((PongCorePlugin, PongVisualsPlugin))
                .run();
        }
        _ => {
            let nn_config = NetworkConfig::default().with_shape(&[6, 10, 8, 3]);
            let mut sim = Simulator::new(PongEnv::new(), Population::new(nn_config, 5));
            sim.run(10, 5);
        }
    }
}
