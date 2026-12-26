//! Defines the errors which can stop a simulation.

use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// Reason why a phase could not be simulated.
#[derive(Debug, PartialEq)]
pub enum PhaseError {
    /// The first phase has no `init` configuration.
    MissingInit,
    /// The maximum simulation time in sec passed before the phase ended.
    MaxTimeReached { max_time: f64 },
    /// The end criterion was crossed, but the state which reaches its target
    /// value could not be found.
    TargetNotFound,
    /// The vehicle fell below the minimum altitude. Contains the altitude in m.
    BelowMinAltitude { altitude: f64 },
    /// The vehicle has no mass left, as the engines burned all of it.
    NoMass,
}

impl Display for PhaseError {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Self::MissingInit => write!(f, "The first phase must include \"init\"."),
            Self::MaxTimeReached { max_time } => write!(
                f,
                "The end criterion was not reached before \"max_time\" ({max_time} s). \
                Check whether the vehicle can reach the \"end_criterion\"."
            ),
            Self::TargetNotFound => write!(
                f,
                "The end criterion was crossed, but its exact time could not be found. \
                Check the \"end_criterion\" or reduce the \"stepsize\"."
            ),
            Self::BelowMinAltitude { altitude } => write!(
                f,
                "The vehicle crashed (altitude of {altitude:.0} m). \
                Check the thrust, mass and steering or reduce the \"stepsize\"."
            ),
            Self::NoMass => write!(
                f,
                "The vehicle has no mass left. The engines also burn without propellant, \
                so check the \"end_criterion\"."
            ),
        }
    }
}

impl Error for PhaseError {}

/// A phase which could not be simulated.
#[derive(Debug)]
pub struct SimulationError {
    /// Number of the phase, starting at 1.
    pub phase: usize,
    /// Reason why the phase could not be simulated.
    pub reason: PhaseError,
}

impl Display for SimulationError {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "Phase {}: {}", self.phase, self.reason)
    }
}

impl Error for SimulationError {}
