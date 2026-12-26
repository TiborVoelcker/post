//! Defines the [`Simulation`] struct which handles the simulation.
//! Each simulation is split into multiple phases, which are sections of the
//! simulation between two events.
//! At each event, the configuration parameters can be changed. They are stored
//! in one [`PhaseConfig`] per phase.
//!
//! - [`config`] contains everything which can be configured.
//! - [`state`] contains everything which can be read during and after a flight.
//! - The private module `phase` contains the equations of motion. It is the best
//!   place to start reading the code.

mod atmosphere;
pub mod config;
mod error;
mod example_data;
mod integration;
mod phase;
mod planet;
pub mod state;
mod steering;
mod transformations;
mod utils;
mod vehicle;

pub use error::{PhaseError, SimulationError};

use config::PhaseConfig;
use phase::Phase;
use state::State;
use std::{error::Error, fs::File, io::BufReader, path::Path};

/// Represents the simulation.
///
/// # Examples
/// Change the vehicle and the steering of a configuration file, and find the
/// maximum dynamic pressure of the flight:
/// ```
/// use sim::config::SteeringConfig;
/// use sim::state::ConditionVariable;
/// use sim::Simulation;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mut simulation = Simulation::from_file("../utils/example.json")?;
///
/// let vehicle = simulation.config[0].vehicle.as_mut().unwrap();
/// vehicle.mass = Some(1.83e6);
/// simulation.config[1].steering = Some(SteeringConfig {
///     pitch: Some((ConditionVariable::TimeSinceEvent, [-0.41, 0., 0.])),
///     ..Default::default()
/// });
///
/// let mut last_phase = 0;
/// let mut max_dynamic_pressure: f64 = 0.;
/// let final_state = simulation.run(|phase, state| {
///     last_phase = phase;
///     max_dynamic_pressure = max_dynamic_pressure.max(state.conditions.dynamic_pressure);
/// })?;
///
/// assert_eq!(last_phase, simulation.config.len());
/// println!("Maximum dynamic pressure: {max_dynamic_pressure} Pa");
/// println!("Final altitude: {} m", final_state.conditions.altitude);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Default, Clone)]
pub struct Simulation {
    /// An array of each phase configuration.
    pub config: Vec<PhaseConfig>,
}

impl Simulation {
    /// Creates the simulation from a filepath of the configuration file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let config = serde_json::from_reader(reader)?;

        Ok(Self { config })
    }

    /// Runs the simulation and returns the final state. Each phase continues
    /// from the end of the previous one.
    ///
    /// After each time step, `on_step` is called with the number of the phase
    /// (starting at 1) and the current state. It is not called for the state at
    /// the beginning of a phase.
    ///
    /// # Errors
    /// The function errors if a phase could not be simulated, or if there is no
    /// phase.
    pub fn run(&self, mut on_step: impl FnMut(usize, &State)) -> Result<State, SimulationError> {
        let mut prev_phase = None;
        for (i, config) in self.config.iter().enumerate() {
            let number = i + 1;
            let to_simulation_error = |reason| SimulationError {
                phase: number,
                reason,
            };
            let mut phase = Phase::new(prev_phase.as_ref(), config).map_err(to_simulation_error)?;
            phase
                .run(|state| on_step(number, state))
                .map_err(to_simulation_error)?;

            prev_phase = Some(phase);
        }

        match prev_phase {
            Some(phase) => Ok(phase.state),
            None => Err(SimulationError {
                phase: 1,
                reason: PhaseError::MissingInit,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::example_data::DATA_POINTS;
    use approx::assert_relative_eq;

    use super::*;

    #[test]
    fn full_test() {
        const TARGET_ALT: f64 = 9.25997640e4;
        const TARGET_VEL: f64 = 7.87999440e3;

        let str = include_str!("../../utils/example.json");

        let config: Vec<PhaseConfig> = serde_json::from_str(str).unwrap();

        let sim = Simulation { config };
        let state = sim.run(|_, _| ()).unwrap();

        assert_relative_eq!(state.conditions.altitude, TARGET_ALT, max_relative = 0.0001);
        assert_relative_eq!(
            state.primary.velocity.norm(),
            TARGET_VEL,
            max_relative = 0.00001
        );
        assert_relative_eq!(
            state.primary.time,
            DATA_POINTS[3].time,
            max_relative = 0.00002
        );
        assert_relative_eq!(
            state.primary.mass,
            DATA_POINTS[3].mass,
            max_relative = 0.00001
        );
    }
}
