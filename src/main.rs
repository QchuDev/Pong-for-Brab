use crate::{
    brab_training::TrainingPlugin, pong_core::PongCorePlugin, pong_visuals::PongVisualsPlugin,
};
use bevy::prelude::*;

mod brab_training;
mod pong_core;
mod pong_visuals;

fn main() {
    match std::env::args().nth(1).as_deref() {
        // Visual mode of pong
        Some("watch") => {
            App::default()
                .add_plugins((PongCorePlugin, TrainingPlugin, PongVisualsPlugin))
                .run();
        }
        // Headless
        _ => {
            App::default()
                .add_plugins((PongCorePlugin, TrainingPlugin))
                .run();
        }
    }
}
