// player.rs
use bevy::prelude::*;

use crate::pong::pad::PadInput;

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, set_input);
    }
}

#[derive(Component)]
pub struct Player; // Moved from main.rs to here

// Control de players pad
pub fn set_input(player: Single<&mut PadInput, With<Player>>, input: Res<ButtonInput<KeyCode>>) {
    let mut y_dir = 0.0;

    if input.pressed(KeyCode::KeyK) {
        y_dir += 1.0;
    }

    if input.pressed(KeyCode::KeyJ) {
        y_dir -= 1.0;
    }

    let mut pad_input = player.into_inner();
    pad_input.0 = y_dir;
}
