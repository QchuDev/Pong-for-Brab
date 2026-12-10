use avian2d::dynamics::rigid_body::LinearVelocity;
use bevy::prelude::*;

use crate::pong::{ball::Ball, pad::PadInput};

pub struct BotPlugin;
impl Plugin for BotPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, follow_input);
    }
}

#[derive(Component)]
pub struct Bot;

fn follow_input(
    bot: Single<(&Transform, &mut PadInput), (With<Bot>, Without<Ball>)>,
    ball: Single<(&Transform, &mut LinearVelocity), With<Ball>>,
) {
    // Follower bot
    let (ball_transform, _ball_vel) = ball.into_inner();
    let (bot_transform, mut pad_input) = bot.into_inner();

    let y_diff = (ball_transform.translation.y - bot_transform.translation.y).clamp(-1.0, 1.0);
    pad_input.0 = y_diff;
}
