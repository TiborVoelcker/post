//! Defines the [`PhaseConfig`] which can deserialize the configuration file.
//! It holds the configuration for each phase and can be used to build it.
//!
//! Most fields are declared as `Option`s, as the values of the previous phase
//! are used if they are not declared.

use crate::state::{ConditionVariable, StateVariable};
use crate::utils::constants::MIN_ALTITUDE;
use nalgebra::Vector3;
use serde::{Deserialize, Deserializer};

pub use crate::utils::{Interpolator, Table, TableData, TableInitError};
pub use crate::vehicle::Engine;

/// Configurations regarding the planet.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "snake_case")]
pub enum PlanetConfig {
    /// Spherical earth model
    #[default]
    Spherical,
    /// 1960 Fisher earth model (includes up to J2)
    Fisher1960,
    /// Smithsonian earth model (includes up to J4)
    Smithsonian,
    /// Use a custom implementation.
    Custom {
        /// Equatorial radius in m.
        equatorial_radius: f64,
        /// Polar radius in m.
        polar_radius: f64,
        /// Gravitational constant in m^3/s^2, followed by the gravitational
        /// harmonics J2 to J4.
        gravitational_parameters: [f64; 4],
        /// Rotation rate in rad/s.
        rotation_rate: f64,
    },
}

/// Configurations regarding the atmosphere.
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtmosphereConfig {
    /// Whether the atmosphere model is enabled.
    pub enabled: Option<bool>,
    /// Static wind vector in inertial frame in m/s.
    pub wind: Option<Vector3<f64>>,
}

/// Configurations regarding the initialization.
/// This will define the starting position and velocity of the vehicle, as well
/// as the launch frame.
#[derive(Debug, Clone, Deserialize)]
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
}

/// Configurations regarding the vehicle.
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleConfig {
    /// Total mass at the beginning of the phase in kg, including propellant.
    pub mass: Option<f64>,
    /// Propellant of the current stage at the beginning of the phase in kg. It is
    /// part of the total mass.
    pub propellant_mass: Option<f64>,
    /// Mass which is dropped at the beginning of the phase in kg. It is not
    /// inherited by the next phase, and ignored if `mass` is declared.
    pub jettison_mass: Option<f64>,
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

/// Configuration regarding the steering.
///
/// The orientation is calculated with cubic polynomials using 4 coefficients
/// and a chosen state variable.
/// The coefficients are stored in ascending order: c1*y + c2*y^2 + c3*y^3
///
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteeringConfig {
    /// State variable (unit X) and coefficients in °/X for the roll axis.
    pub roll: Option<(ConditionVariable, [f64; 3])>,
    /// State variable (unit X) and coefficients in °/X for the yaw axis.
    pub yaw: Option<(ConditionVariable, [f64; 3])>,
    /// State variable (unit X) and coefficients in °/X for the pitch axis.
    pub pitch: Option<(ConditionVariable, [f64; 3])>,
}

/// Defines when a phase ends: `variable` must be within `tolerance` of `target`.
///
/// It is an array in the configuration file: `["altitude", 100000, 1]`.
#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(expecting = "an array of variable, target and optional tolerance")]
pub struct EndCriterion {
    /// The variable to check.
    pub variable: StateVariable,
    /// Target value of the variable.
    pub target: f64,
    /// Allowed difference to the target value, in the unit of the variable.
    #[serde(default = "default_tolerance")]
    pub tolerance: f64,
}

/// Tolerance of an [`EndCriterion`] which does not specify it, from
/// [4, p. 6.A.6.6].
pub fn default_tolerance() -> f64 {
    1e-6
}

/// Deserializes a field which is present in the configuration file, where
/// `null` is a value of its own. Together with `#[serde(default)]`, a missing
/// field is `None` and `null` is `Some(None)`.
fn deserialize_nullable<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<f64>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

/// Configuration of a phase.
/// The fields are `Option`s, as the values of the previous phase are used if
/// they are not declared.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseConfig {
    /// Initialization configuration.
    pub init: Option<InitConfig>,
    /// Vehicle configuration.
    pub vehicle: Option<VehicleConfig>,
    /// Steering configuration.
    pub steering: Option<SteeringConfig>,
    /// Planet configuration.
    pub planet_model: Option<PlanetConfig>,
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
    /// The criterion to end the phase.
    pub end_criterion: Option<EndCriterion>,
}

impl PhaseConfig {
    /// Checks that the simulation can handle all specified parameters.
    ///
    /// # Errors
    /// The function errors with an explanation of the first invalid parameter.
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if let Some(init) = &self.init {
            if init.latitude.abs() > 90. {
                return Err("`latitude` must be between -90° and 90°");
            }
            if init.altitude < MIN_ALTITUDE {
                return Err("`altitude` must be at least -1524 m");
            }
        }
        if let Some(vehicle) = &self.vehicle {
            vehicle.validate()?;
        }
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
        if self.max_acceleration.flatten().is_some_and(|max| max <= 0.) {
            return Err("`max_acceleration` must be positive, or `null` for no limit");
        }
        if self.stepsize.is_some_and(|stepsize| stepsize <= 0.) {
            return Err("`stepsize` must be positive");
        }
        if self.end_criterion.is_some_and(|end| end.tolerance <= 0.) {
            return Err("the tolerance of `end_criterion` must be positive");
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

        serde_json::from_str::<Vec<PhaseConfig>>(str).unwrap();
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
