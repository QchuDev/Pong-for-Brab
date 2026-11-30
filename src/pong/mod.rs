use crate::consts::*;
use crate::pong::{
    ball::BallPlugin, bot::BotPlugin, pad::PadPlugin, player::PlayerPlugin, points::PointsPlugin,
};
use avian2d::prelude::*;
use bevy::prelude::*;
mod audio;
mod ball;
mod bot;
mod pad;
mod player;
mod points;

// The PongPlugin
pub struct PongPlugin;
impl Plugin for PongPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_scene)
            .insert_resource(Gravity::ZERO) // this should be inserted at PongPlugin
            .add_plugins((
                BallPlugin, // ball + pad + points + physics= PongPlugin
                PadPlugin,
                PointsPlugin,
                PhysicsPlugins::default(),
                PlayerPlugin, // player + agent + bot= PlayersPlugin
                BotPlugin,
            ));
    }
}

fn setup_scene(mut commands: Commands) {
    commands.spawn(Camera2d);
    //setup walls
    commands.spawn((
        RigidBody::Static,
        Transform::from_xyz(0.0, SCREEN_HEIGHT as f32 * 0.5, 0.0),
        Collider::rectangle(SCREEN_WIDTH as f32, 10.0),
        Friction::ZERO,
        CollisionEventsEnabled,
    ));
    commands.spawn((
        RigidBody::Static,
        Transform::from_xyz(0.0, -(SCREEN_HEIGHT as f32 * 0.5), 0.0),
        Collider::rectangle(SCREEN_WIDTH as f32, 10.0),
        Friction::ZERO,
        CollisionEventsEnabled,
    ));
}
