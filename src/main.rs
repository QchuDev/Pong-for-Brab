use bevy::prelude::*;
use brab::evolution::{environment::{BrabEnvironment, EnvReset, EnvStep}, state::State};
use nalgebra::{DVector, dvector};
use brab::{evolution::{population::Population, simulator::Simulator}, network::config::NetworkConfig};

use crate::pong::{PlayerAction, PongCorePlugin};

mod pong;

// CONSTANTS ======================
pub const SCREEN_WIDTH: u32 = 800;
pub const SCREEN_HEIGHT: u32 = 600;
// Pong
pub const PLAYER_SPEED: f32 = 200.0; // pixels per second 
pub const BALL_SIZE: f32 = 6.0;
pub const BALL_MIN_SPEED_X: f32 = 220.0;
pub const BALL_WAIT: f32 = 2.0;
// Files 
pub const BALL_HIT_MP3: &str = "sounds/hit.mp3";
pub const GOAL_MP3: &str = "sounds/goal.mp3";

// BRAB IMPLEMENTATIONS ===========================
// Initialize the environment with the BEVY's APP
// Where all the bevy environment is wrapped by Simulator
pub struct PongEnv {
    app: App,
}
impl PongEnv {
    fn new() -> Self {
        let mut app = App::default();
        app.insert_resource(PlayerAction(0)); // this where we tell the bevy's agent how to move
        app.add_plugins((MinimalPlugins, PongCorePlugin));
        app.finish();
        app.cleanup();
        Self {
            app: app, 
        }
    }
}

impl BrabEnvironment for PongEnv {
    fn step(&mut self, action: DVector<f64>) -> EnvStep {
        let new_state = State(dvector![]);
        let reward = 0;
        let has_finished = true; // NOTE: change this to false, true avoids inf loop
 
        // Agents chooses from 3 diferent options
        // - Down, Stay and Up (0 ,0 ,0)
        //
        // AgentInput(i8) <--- -1, 0, 1
        // Passing the action to the bevy engine as a resource
        // direct transformation from index to direction
 
        let chosen_direction: i8 = action.argmax().0 as i8 - 1;
        self.app.world_mut().resource_mut::<PlayerAction>().0 = chosen_direction; // Agents direction


        self.app.update();
        EnvStep::EnvOk(new_state, reward, has_finished)
    }

    fn reset(&mut self) -> EnvReset {
        EnvReset(State(DVector::zeros(10)))
    }

}

fn main() {
    let nn_config = NetworkConfig::default().with_shape(&[6, 10, 8, 3]);
    let mut sim = Simulator::new(PongEnv::new(), Population::new(nn_config, 5));
    sim.run(10, 5);
}
