use bevy::prelude::*;
use brab::evolution::{
    environment::{BrabEnvironment, EnvResult},
    state::BrabState,
};
use nalgebra::{DVector, zero};

#[derive(Component)]
// Relative measures
//               y_self, dx, dy, y_other
struct PongState(f64, f64, f64, f64);
impl BrabState for PongState {
    fn get_sense(&self) -> DVector<f64> {
        DVector::zeros(4)
    }
}

struct PongEnv;
impl BrabEnvironment<PongState> for PongEnv {
    fn step(action: DVector<f64>) -> EnvResult<PongState> {
        EnvResult::EnvStep(PongState(0.0, 0.0, 0.0, 0.0), 0.0, false)
    }

    fn reset() -> EnvResult<PongState> {
        EnvResult::EnvReset(PongState(0.0, 0.0, 0.0, 0.0))
    }
}
