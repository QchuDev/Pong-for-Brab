use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct PlayerAction(pub i8); // -1, 0, 1

// PlayerInput { dir } 
// Human, Agent or Bot { match_id }
// GameManager { match_id, players_scores, ball}
// Pad + Ball <-- { match_id }

// fn map { match_id } <-- spawns all stuff


pub struct PongCorePlugin;
impl Plugin for PongCorePlugin {
    fn build(&self, app: &mut App) {
        println!("Pong's Core Plugin enabled");
    }
}
