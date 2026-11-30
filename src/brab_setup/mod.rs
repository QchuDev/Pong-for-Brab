use bevy::prelude::*;

mod agent;
use crate::brab_setup::agent::*;

pub struct AgentPlugin;
impl Plugin for AgentPlugin {
    fn build(&self, app: &mut App) {}
}
