//! Defines the [`SimulationConfig`] which can deserialize the configuration file.
//! It holds the configuration for each phase and can be used to build it.
//!
//! Most fields are declared as `Option`s, as the values of the previous phase
//! are used if they are not declared.

use crate::state::{ConditionVariable, StateVariable};
use crate::utils::constants::MIN_ALTITUDE;
use crate::utils::Table;
use crate::vehicle::Engine;
use nalgebra::Vector3;
use serde::{Deserialize, Deserializer};

/// Configurations regarding the [`crate::planet::Planet`].
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "snake_case")]
pub enum PlanetConfig {
    /// Spherical earth model
    /// See [`crate::planet`] for more information.
    #[default]
    Spherical,
    /// 1960 Fisher earth model (includes up to J2)
    /// See [`crate::planet`] for more information.
    Fisher1960,
    /// Smithsonian earth model (includes up to J4)
    /// See [`crate::planet`] for more information.
    Smithsonian,
    /// Use a custom implementation.
    /// See [`crate::planet`] for more information.
    Custom {
        equatorial_radius: f64,
        polar_radius: f64,
        gravitational_parameters: [f64; 4],
        rotation_rate: f64,
    },
}

/// Configurations regarding the [`crate::atmosphere::Atmosphere`].
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtmosphereConfig {
    /// Whether the atmosphere model is enabled.
    pub enabled: Option<bool>,
    /// Static wind vector in inertial frame in m/s.
    pub wind: Option<Vector3<f64>>,
}

/// Configurations regarding the initialization.
/// This will define the starting position, velocity and mass of the vehicle, as
/// well as the launch frame.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InitConfig {
    /// Geodetic latitude in °.
    pub latitude: f64,
    /// Longitude in °.
    pub longitude: f64,
    /// Orientation of the launch frame in ° (changes pitch direction).
    pub azimuth: f64,
    /// Altitude above the surface in m to initialize the vehicle.
    /// The launch frame is not affected.
    pub altitude: f64,
    /// Total mass of the vehicle in kg, including propellant.
    pub mass: f64,
}

/// Configurations regarding the [`crate::vehicle::Vehicle`].
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleConfig {
    /// Propellant of the current stage at the beginning of the phase in kg. It is
    /// part of the total mass.
    pub propellant_mass: Option<f64>,
    /// Mass which is dropped at the beginning of the phase in kg. It is not
    /// inherited by the next phase.
    pub jettison_mass: Option<f64>,
    /// Whether to also drop the propellant which is left from the previous phase.
    /// It is not inherited by the next phase.
    pub jettison_propellant: Option<bool>,
    /// Reference area of the vehicle in m^2. Used for aerodynamic calculations.
    pub reference_area: Option<f64>,
    /// Table used to calculate the drag coefficients.
    pub drag_coeff: Option<Table>,
    /// Table used to calculate the lift coefficients.
    pub lift_coeff: Option<Table>,
    /// Table used to calculate the side-force coefficients.
    pub side_force_coeff: Option<Table>,
    /// Engines of the vehicle.
    /// Either all engines or no engines can be changed. To disable thrust,
    /// remove the engines by setting them to `[]`.
    pub engines: Option<Vec<Engine>>,
}

impl VehicleConfig {
    /// See [`PhaseConfig::validate`].
    fn validate(&self) -> Result<(), &'static str> {
        if self.propellant_mass.is_some_and(|mass| mass < 0.) {
            return Err("`propellant_mass` must not be negative");
        }
        if self.jettison_mass.is_some_and(|mass| mass < 0.) {
            return Err("`jettison_mass` must not be negative");
        }
        if self.reference_area.is_some_and(|area| area < 0.) {
            return Err("`reference_area` must not be negative");
        }
        for engine in self.engines.iter().flatten() {
            if engine.thrust_vac < 0. {
                return Err("`thrust_vac` must not be negative");
            }
            if engine.isp_vac <= 0. {
                return Err("`isp_vac` must be positive");
            }
            if engine.exit_area < 0. {
                return Err("`exit_area` must not be negative");
            }
        }

        Ok(())
    }
}

/// Configuration regarding the [`crate::steering::Steering`].
///
/// The orientation is calculated with cubic polynomials using 4 coefficients
/// and a chosen state variable.
/// The coefficients are stored in ascending order: c1*y + c2*y^2 + c3*y^3
///
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteeringConfig {
    /// State variable (unit X) and coefficients in °/X for the roll axis.
    pub roll: Option<(ConditionVariable, [f64; 3])>,
    /// State variable (unit X) and coefficients in °/X for the yaw axis.
    pub yaw: Option<(ConditionVariable, [f64; 3])>,
    /// State variable (unit X) and coefficients in °/X for the pitch axis.
    pub pitch: Option<(ConditionVariable, [f64; 3])>,
}

/// Deserializes a field which is present in the configuration file, where
/// `null` is a value of its own. Together with `#[serde(default)]`, a missing
/// field is `None` and `null` is `Some(None)`.
fn deserialize_nullable<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<f64>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

/// Configuration of the [`crate::Simulation`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimulationConfig {
    /// Planet configuration. It is a spherical earth if it is not declared.
    pub planet_model: Option<PlanetConfig>,
    /// Initialization configuration.
    pub init: InitConfig,
    /// Configuration of each phase.
    pub phases: Vec<PhaseConfig>,
}

impl SimulationConfig {
    /// Checks the planet and the initialization. The phases are checked by
    /// [`PhaseConfig::validate`].
    ///
    /// # Errors
    /// The function errors with an explanation of the first invalid parameter.
    pub fn validate(&self) -> Result<(), &'static str> {
        if let Some(PlanetConfig::Custom {
            equatorial_radius,
            polar_radius,
            ..
        }) = self.planet_model
        {
            if equatorial_radius <= 0. {
                return Err("`equatorial_radius` must be positive");
            }
            if polar_radius <= 0. {
                return Err("`polar_radius` must be positive");
            }
        }
        if self.init.latitude.abs() > 90. {
            return Err("`latitude` must be between -90° and 90°");
        }
        if self.init.altitude < MIN_ALTITUDE {
            return Err("`altitude` must be at least -1524 m");
        }

        Ok(())
    }
}

/// Configuration of the [`crate::phase::Phase`].
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseConfig {
    /// Vehicle configuration.
    pub vehicle: Option<VehicleConfig>,
    /// Steering configuration.
    pub steering: Option<SteeringConfig>,
    /// Atmosphere configuration.
    pub atmosphere: Option<AtmosphereConfig>,
    /// Maximum allowed acceleration in m/s^2. `Some(None)` (`null` in the
    /// configuration file) switches the limit off.
    #[serde(default, deserialize_with = "deserialize_nullable")]
    pub max_acceleration: Option<Option<f64>>,
    /// Default integrator step size in sec.
    pub stepsize: Option<f64>,
    /// Maximum simulation time in sec. The simulation is aborted if a phase
    /// does not reach its end criterion before.
    pub max_time: Option<f64>,
    /// Maximum altitude in m. The simulation is aborted if the vehicle flies
    /// higher.
    pub max_altitude: Option<f64>,
    /// The variable and its target value to end the phase.
    pub end_criterion: Option<(StateVariable, f64)>,
}

impl PhaseConfig {
    /// Checks that the simulation can handle all specified parameters.
    ///
    /// # Errors
    /// The function errors with an explanation of the first invalid parameter.
    pub fn validate(&self) -> Result<(), &'static str> {
        if let Some(vehicle) = &self.vehicle {
            vehicle.validate()?;
        }
        if self.max_acceleration.flatten().is_some_and(|max| max <= 0.) {
            return Err("`max_acceleration` must be positive, or `null` for no limit");
        }
        if self.stepsize.is_some_and(|stepsize| stepsize <= 0.) {
            return Err("`stepsize` must be positive");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_example() {
        let str = include_str!("../../utils/example.json");

        serde_json::from_str::<SimulationConfig>(str).unwrap();
    }

    #[test]
    fn unavailable_variables_are_rejected() {
        let steering = r#"{"steering": {"pitch": ["throttle", [0, 0, 0]]}}"#;
        let table = r#"{"vehicle": {"drag_coeff": {"vars": [["throttle", [0]]], "data": [0]}}}"#;
        for config in [steering, table] {
            let error = serde_json::from_str::<PhaseConfig>(config).unwrap_err();
            assert!(error.to_string().contains("`throttle`"), "{error}");
        }

        let end_criterion = r#"{"end_criterion": ["throttle", 1]}"#;
        serde_json::from_str::<PhaseConfig>(end_criterion).unwrap();
    }
}
