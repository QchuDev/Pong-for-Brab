use crate::{
    pong_core::{Agent, AgentAction, Ball, MatchScore, PlayerInput, PongCorePlugin},
    pong_visuals::PongVisualsPlugin,
};
use avian2d::{dynamics::rigid_body::LinearVelocity, physics_transform::Position};
use bevy::prelude::*;
use brab::{
    evolution::{
        environment::{BrabEnvironment, EnvReset, EnvStep},
        state::State,
    },
    network::neural_functions::ReLu,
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
    steps: u32,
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
        self.app.update();

        let world = self.app.world_mut();

        // extract action
        let chosen_direction: f32 = action.argmax().0 as f32 - 1.;

        world.resource_mut::<AgentAction>().0 = chosen_direction; // Agents direction

        // check for last step
        let has_finished = self.steps >= 3_600; // more than 10 steps?? out
        self.steps = if has_finished { 0 } else { self.steps + 1 };

        // RIVAl POSIITION
        let Ok(rival_pos) = world
            .query_filtered::<&Position, (With<PlayerInput>, Without<Agent>)>()
            .single(world)
            .map(|p| p.0)
        else {
            return EnvStep::EnvError("ball_pos not found".to_string());
        };

        // AGENT POSIITION
        let Ok(agent_pos) = world
            .query_filtered::<&Position, With<Agent>>()
            .single(world)
            .map(|p| p.0)
        else {
            return EnvStep::EnvError("ball_pos not found".to_string());
        };

        // BALL POSIITION
        let Ok(ball_pos) = world
            .query_filtered::<&Position, With<Ball>>()
            .single(world)
            .map(|p| p.0)
        else {
            return EnvStep::EnvError("ball_pos not found".to_string());
        };

        // BALL VELOCITY
        let Ok(ball_vel) = world
            .query_filtered::<&LinearVelocity, With<Ball>>()
            .single(world)
            .map(|p| p.0)
        else {
            return EnvStep::EnvError("ball_vel not found".to_string());
        };

        // initialize new_state and reward
        let new_state = State(dvector![
            // agent state
            agent_pos.y as f64,
            // rival state
            rival_pos.x as f64,
            rival_pos.y as f64,
            // ball state
            ball_pos.x as f64,
            ball_pos.y as f64,
            ball_vel.x as f64,
            ball_vel.y as f64,
        ]);

        // reward = points difference
        let points_on_favor = self.app.world().resource::<MatchScore>().1 as i32;
        let points_againts = self.app.world().resource::<MatchScore>().0 as i32;
        let reward = (points_on_favor - points_againts).max(0) as u32;

        // update bevy's app + return Step Result to Simulator
        EnvStep::EnvOk(new_state, reward, has_finished)
    }

    fn reset(&mut self) -> EnvReset {
        // set the bevy world to the begginig
        EnvReset(State(dvector![]))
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
            let nn_config = NetworkConfig::default()
                .with_shape(&[7, 8, 3])
                .with_activation(ReLu);
            let mut sim = Simulator::new(PongEnv::new(), Population::new(nn_config, 5));
            let results = sim.run(3, 1);
            println!("{:#?}", results); // TODO: how do I tell the simulation which agents to Save?
        }
    }
}
