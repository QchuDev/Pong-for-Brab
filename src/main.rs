use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};
mod consts;

mod pong;
use pong::*;
mod brab_setup;
use crate::consts::*;
use brab_setup::*;

fn main() {
    App::default()
        .insert_resource(Time::<Fixed>::from_hz(120.0))
        .insert_resource(ClearColor(Color::srgba(0.2, 0.2, 0.2, 1.0)))
        .add_plugins((
            // TODO: i want to run it headless too >:(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "testing".into(),
                        resolution: WindowResolution::new(SCREEN_WIDTH, SCREEN_HEIGHT),
                        present_mode: PresentMode::AutoVsync,
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: "assets/".into(),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            PongPlugin,
            AgentPlugin,
        ))
        .run();
}
