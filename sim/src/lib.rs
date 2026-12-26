//! Defines the [`Simulation`] struct which handles the simulation.
//! Each simulation is split into multiple [`Phase`]s, which are sections of
//! the simulation between two events.
//! At each event, the configuration parameters can be changed which are loaded
//! by the [`Simulation`] struct.
//! The configuration is stored in the [`PhaseConfig`].

mod atmosphere;
mod config;
mod error;
mod example_data;
mod integration;
mod phase;
mod planet;
mod state;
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
#[derive(Debug, Default)]
pub struct Simulation {
    /// An array of each phase configuration.
    config: Vec<PhaseConfig>,
}

impl Simulation {
    /// Creates the simulation from a filepath of the configuration file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let config: Vec<PhaseConfig> = serde_json::from_reader(reader)?;
        if config.is_empty() {
            return Err("The configuration must contain at least one phase.".into());
        }

        Ok(Self { config })
    }

    /// Runs the simulation. It will create each phase from the previous phase
    /// and its configuration with [`Phase::new`] and run it with
    /// [`Phase::run`].
    ///
    /// # Errors
    /// The function errors if a phase could not be simulated.
    pub fn run(&self) -> Result<State, SimulationError> {
        let mut prev_phase = None;
        let mut phase = Phase::default();
        for (i, config) in self.config.iter().enumerate() {
            println!("Starting Phase {}", i + 1);
            let to_simulation_error = |reason| SimulationError {
                phase: i + 1,
                reason,
            };
            phase = Phase::new(prev_phase, config).map_err(to_simulation_error)?;
            phase.run().map_err(to_simulation_error)?;

            prev_phase = Some(&phase);
        }

        Ok(phase.state)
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
        let state = sim.run().unwrap();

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
