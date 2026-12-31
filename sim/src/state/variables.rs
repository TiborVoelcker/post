//! Defines the variables which can be named in the configuration file.
//!
//! They are split like the [`State`]: The steering is calculated from the flight
//! conditions, so it only accepts a [`ConditionVariable`]. Tables are read once
//! the attitude is known, so they accept a [`TableVariable`]. The end criterion
//! accepts any [`StateVariable`].

use super::{Attitude, Dynamics, FlightConditions, PrimaryState, State};
use serde::{de::DeserializeOwned, Deserialize};

/// A variable of the [`PrimaryState`] or the [`FlightConditions`].
#[derive(Debug, Default, Copy, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ConditionVariable {
    /// Simulation time
    #[default]
    Time,
    /// Time since the last event
    TimeSinceEvent,
    /// Inertial position (X)
    Position1,
    /// Inertial position (Y)
    Position2,
    /// Inertial position (Z)
    Position3,
    /// Distance from earth center
    PositionNorm,
    /// Earth-relative position (X)
    PositionPlanet1,
    /// Earth-relative position (Y)
    PositionPlanet2,
    /// Earth-relative position (Z)
    PositionPlanet3,
    /// Height above surface
    Altitude,
    /// Used for the atmospheric model
    AltitudeGeopotential,
    /// Inertial velocity (X)
    Velocity1,
    /// Inertial velocity (Y)
    Velocity2,
    /// Inertial velocity (Z)
    Velocity3,
    /// Total inertial velocity
    VelocityNorm,
    /// Inertial flight path angle
    FlightPathAngle,
    /// Earth-relative velocity (X)
    VelocityPlanet1,
    /// Earth-relative velocity (Y)
    VelocityPlanet2,
    /// Earth-relative velocity (Z)
    VelocityPlanet3,
    /// Total earth-relative velocity
    VelocityPlanetNorm,
    /// Earth-relative flight path angle
    FlightPathAnglePlanet,
    /// Atmosphere-relative velocity (X)
    VelocityAtmosphere1,
    /// Atmosphere-relative velocity (Y)
    VelocityAtmosphere2,
    /// Atmosphere-relative velocity (Z)
    VelocityAtmosphere3,
    /// Total atmosphere-relative velocity
    VelocityAtmosphereNorm,
    /// Atmosphere-relative flight path angle
    FlightPathAngleAtmosphere,
    /// Acceleration due to gravity (X)
    GravityAcceleration1,
    /// Acceleration due to gravity (Y)
    GravityAcceleration2,
    /// Acceleration due to gravity (Z)
    GravityAcceleration3,
    /// Total acceleration due to gravity
    GravityAccelerationNorm,
    /// Total vehicle mass
    Mass,
    /// Propellant mass
    PropellantMass,
    /// Atmosphere temperature
    Temperature,
    /// Atmosphere pressure
    Pressure,
    /// Atmosphere density
    Density,
    /// Vehicle mach number
    MachNumber,
    /// Dynamic pressure
    DynamicPressure,
}

impl ConditionVariable {
    /// Retrieves the value of the variable.
    pub(crate) fn get_value(&self, primary: &PrimaryState, conditions: &FlightConditions) -> f64 {
        match self {
            Self::Time => primary.time,
            Self::TimeSinceEvent => primary.time_since_event,
            Self::Position1 => primary.position[0],
            Self::Position2 => primary.position[1],
            Self::Position3 => primary.position[2],
            Self::PositionNorm => primary.position.norm(),
            Self::PositionPlanet1 => conditions.position_planet[0],
            Self::PositionPlanet2 => conditions.position_planet[1],
            Self::PositionPlanet3 => conditions.position_planet[2],
            Self::Altitude => conditions.altitude,
            Self::AltitudeGeopotential => conditions.altitude_geopotential,
            Self::Velocity1 => primary.velocity[0],
            Self::Velocity2 => primary.velocity[1],
            Self::Velocity3 => primary.velocity[2],
            Self::VelocityNorm => primary.velocity.norm(),
            Self::FlightPathAngle => conditions.flight_path_angle,
            Self::VelocityPlanet1 => conditions.velocity_planet[0],
            Self::VelocityPlanet2 => conditions.velocity_planet[1],
            Self::VelocityPlanet3 => conditions.velocity_planet[2],
            Self::VelocityPlanetNorm => conditions.velocity_planet.norm(),
            Self::FlightPathAnglePlanet => conditions.flight_path_angle_planet,
            Self::VelocityAtmosphere1 => conditions.velocity_atmosphere[0],
            Self::VelocityAtmosphere2 => conditions.velocity_atmosphere[1],
            Self::VelocityAtmosphere3 => conditions.velocity_atmosphere[2],
            Self::VelocityAtmosphereNorm => conditions.velocity_atmosphere.norm(),
            Self::FlightPathAngleAtmosphere => conditions.flight_path_angle_atmosphere,
            Self::GravityAcceleration1 => conditions.gravity_acceleration[0],
            Self::GravityAcceleration2 => conditions.gravity_acceleration[1],
            Self::GravityAcceleration3 => conditions.gravity_acceleration[2],
            Self::GravityAccelerationNorm => conditions.gravity_acceleration.norm(),
            Self::Mass => primary.mass,
            Self::PropellantMass => conditions.propellant_mass,
            Self::Temperature => conditions.temperature,
            Self::Pressure => conditions.pressure,
            Self::Density => conditions.density,
            Self::MachNumber => conditions.mach_number,
            Self::DynamicPressure => conditions.dynamic_pressure,
        }
    }
}

/// A variable of the [`Attitude`].
#[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AttitudeVariable {
    /// Angle of attack
    Alpha,
    /// Roll angle with respect to launch frame
    EulerAnglesRoll,
    /// Yaw angle with respect to launch frame
    EulerAnglesYaw,
    /// Pitch angle with respect to launch frame
    EulerAnglesPitch,
}

impl AttitudeVariable {
    /// Retrieves the value of the variable.
    pub(crate) fn get_value(&self, attitude: &Attitude) -> f64 {
        match self {
            Self::Alpha => attitude.alpha,
            Self::EulerAnglesRoll => attitude.euler_angles[0],
            Self::EulerAnglesYaw => attitude.euler_angles[1],
            Self::EulerAnglesPitch => attitude.euler_angles[2],
        }
    }
}

/// A variable of the [`Dynamics`].
#[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DynamicsVariable {
    /// Inertial acceleration (X)
    Acceleration1,
    /// Inertial acceleration (Y)
    Acceleration2,
    /// Inertial acceleration (Z)
    Acceleration3,
    /// Total inertial acceleration
    AccelerationNorm,
    /// Thrust force in body frame (X)
    ThrustForceBody1,
    /// Thrust force in body frame (Y)
    ThrustForceBody2,
    /// Thrust force in body frame (Z)
    ThrustForceBody3,
    /// Total thrust force in body frame
    ThrustForceBodyNorm,
    /// Aerodynamic force in body frame (X)
    AeroForceBody1,
    /// Aerodynamic force in body frame (Y)
    AeroForceBody2,
    /// Aerodynamic force in body frame (Z)
    AeroForceBody3,
    /// Total aerodynamic force in body frame
    AeroForceBodyNorm,
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (X)
    VehicleAccelerationBody1,
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (Y)
    VehicleAccelerationBody2,
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (Z)
    VehicleAccelerationBody3,
    /// Total vehicle sensed acceleration
    VehicleAccelerationBodyNorm,
    /// Propellant massflow
    Massflow,
    /// Computed auto-throttle
    Throttle,
}

impl DynamicsVariable {
    /// Retrieves the value of the variable.
    pub(crate) fn get_value(&self, dynamics: &Dynamics) -> f64 {
        match self {
            Self::Acceleration1 => dynamics.acceleration[0],
            Self::Acceleration2 => dynamics.acceleration[1],
            Self::Acceleration3 => dynamics.acceleration[2],
            Self::AccelerationNorm => dynamics.acceleration.norm(),
            Self::ThrustForceBody1 => dynamics.thrust_force_body[0],
            Self::ThrustForceBody2 => dynamics.thrust_force_body[1],
            Self::ThrustForceBody3 => dynamics.thrust_force_body[2],
            Self::ThrustForceBodyNorm => dynamics.thrust_force_body.norm(),
            Self::AeroForceBody1 => dynamics.aero_force_body[0],
            Self::AeroForceBody2 => dynamics.aero_force_body[1],
            Self::AeroForceBody3 => dynamics.aero_force_body[2],
            Self::AeroForceBodyNorm => dynamics.aero_force_body.norm(),
            Self::VehicleAccelerationBody1 => dynamics.vehicle_acceleration_body[0],
            Self::VehicleAccelerationBody2 => dynamics.vehicle_acceleration_body[1],
            Self::VehicleAccelerationBody3 => dynamics.vehicle_acceleration_body[2],
            Self::VehicleAccelerationBodyNorm => dynamics.vehicle_acceleration_body.norm(),
            Self::Massflow => dynamics.massflow,
            Self::Throttle => dynamics.throttle,
        }
    }
}

/// A variable which is available for tables.
#[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
#[serde(try_from = "String")]
pub enum TableVariable {
    Condition(ConditionVariable),
    Attitude(AttitudeVariable),
}

impl TableVariable {
    /// Retrieves the value of the variable.
    pub(crate) fn get_value(
        &self,
        primary: &PrimaryState,
        conditions: &FlightConditions,
        attitude: &Attitude,
    ) -> f64 {
        match self {
            Self::Condition(var) => var.get_value(primary, conditions),
            Self::Attitude(var) => var.get_value(attitude),
        }
    }
}

/// Any variable of the [`State`].
///
/// It can be created from its name in the configuration file, e.g. with
/// `StateVariable::try_from("altitude".to_string())`.
#[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
#[serde(try_from = "String")]
pub enum StateVariable {
    Condition(ConditionVariable),
    Attitude(AttitudeVariable),
    Dynamics(DynamicsVariable),
}

impl StateVariable {
    /// Retrieves the value of the variable.
    pub fn get_value(&self, state: &State) -> f64 {
        match self {
            Self::Condition(var) => var.get_value(&state.primary, &state.conditions),
            Self::Attitude(var) => var.get_value(&state.attitude),
            Self::Dynamics(var) => var.get_value(&state.dynamics),
        }
    }
}

/// Finds the variable with the given name in the enum `V`.
fn find<V: DeserializeOwned>(name: &str) -> Option<V> {
    serde_json::from_value(name.into()).ok()
}

// The combined enums are created from the name (`try_from = "String"`), so that
// the error can contain the wrong name.

impl TryFrom<String> for TableVariable {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        find(&name)
            .map(Self::Condition)
            .or_else(|| find(&name).map(Self::Attitude))
            .ok_or_else(|| format!("`{name}` is not a simulation variable available for tables"))
    }
}

impl TryFrom<String> for StateVariable {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        find(&name)
            .map(Self::Condition)
            .or_else(|| find(&name).map(Self::Attitude))
            .or_else(|| find(&name).map(Self::Dynamics))
            .ok_or_else(|| format!("`{name}` is not a simulation variable"))
    }
}
