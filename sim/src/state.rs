//! This module defines the [`State`] used throughout the project and the
//! [`StateVariable`], which is used to retrieve a variable from the
//! [`State`].

use nalgebra::{vector, SVector, Vector2, Vector3};
use serde::Deserialize;

/// Represents the simulation state.
///
/// For each calculation, the values of the last time step are overwritten one
/// after another (see [`crate::phase::Phase`]).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct State {
    /// Current simulation time in sec.
    pub time: f64,
    /// Time since last event in sec.
    pub time_since_event: f64,
    /// Inertial position in m.
    pub position: Vector3<f64>,
    /// Planet-relative position in m.
    pub position_planet: Vector3<f64>,
    /// Altitude above planet's oblate surface in m.
    pub altitude: f64,
    /// Geopotential altitude in m (used in atmospheric model).
    pub altitude_geopotential: f64,
    /// Inertial velocity in m/s.
    pub velocity: Vector3<f64>,
    /// Velocity with respect to the planet in m/s.
    pub velocity_planet: Vector3<f64>,
    /// Velocity with respect to the atmosphere in m/s.
    pub velocity_atmosphere: Vector3<f64>,
    /// Inertial acceleration in m/s^2.
    pub acceleration: Vector3<f64>,
    /// Thrust force in body frame in N.
    pub thrust_force_body: Vector3<f64>,
    /// Aerodynamic force in body frame in N.
    pub aero_force_body: Vector3<f64>,
    /// "Sensed" acceleration of the vehicle in body frame in m/s^2.
    pub vehicle_acceleration_body: Vector3<f64>,
    /// Acceleration due to gravity in m/s^2.
    pub gravity_acceleration: Vector3<f64>,
    /// Vehicle total mass in kg.
    pub mass: f64,
    /// Remaining propellant mass in kg.
    pub propellant_mass: f64,
    /// Propellant mass flow in kg/s.
    pub massflow: f64,
    /// Atmospheric temperature in K.
    pub temperature: f64,
    /// Atmospheric pressure in Pa.
    pub pressure: f64,
    /// Atmospheric density in kg/m^3.
    pub density: f64,
    /// Vehicle mach number.
    pub mach_number: f64,
    /// Dynamic pressure in Pa.
    pub dynamic_pressure: f64,
    /// Angle-of-attack in rad.
    pub alpha: f64,
    /// Euler-angles in rad in the order: Roll, Yaw, Pitch
    pub euler_angles: [f64; 3],
    /// Engine throttle setting
    pub throttle: f64,
}

impl State {
    /// Create a copy of the state with a new time and state vector.
    ///
    /// The state vector only contains the primary states: position, velocity
    /// and mass. All others keep their value.
    pub fn with_primary_vec(&self, time: Vector2<f64>, state: SVector<f64, 7>) -> Self {
        Self {
            time: time[0],
            time_since_event: time[1],
            position: vector![state[0], state[1], state[2]],
            velocity: vector![state[3], state[4], state[5]],
            mass: state[6],
            ..self.clone()
        }
    }

    /// Return a vector of the primary state differentials: velocity,
    /// acceleration and mass flow.
    pub fn to_differentials_vector(&self) -> SVector<f64, 7> {
        vector![
            self.velocity[0],
            self.velocity[1],
            self.velocity[2],
            self.acceleration[0],
            self.acceleration[1],
            self.acceleration[2],
            self.massflow,
        ]
    }

    /// Return a vector of the primary state: position, velocity and mass.
    pub fn to_primary_vec(&self) -> SVector<f64, 7> {
        vector![
            self.position[0],
            self.position[1],
            self.position[2],
            self.velocity[0],
            self.velocity[1],
            self.velocity[2],
            self.mass,
        ]
    }
}

/// Defines the enum [`StateVariable`]. Each entry is the name of a variable, and
/// its field in the [`State`].
///
/// Variables marked with `#[tables]` can be used in tables. They must be
/// calculated before the aerodynamic forces, which depend on the tables.
macro_rules! state_variables {
    ($(
        $(#[doc = $doc:literal])*
        // `$empty` is always empty, but Rust needs a variable in each `$(...)?`
        $(#[tables $($empty:tt)?])?
        $name:ident => $field:ident $([$index:literal])? $(.$method:ident())?,
    )*) => {
        /// An enum for choosing a state variable.
        #[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
        #[serde(rename_all = "snake_case")]
        pub enum StateVariable {
            $($(#[doc = $doc])* $name,)*
        }

        impl StateVariable {
            /// The variables which can be used in tables.
            pub const FOR_TABLES: &[Self] = &[$($($($empty)? Self::$name,)?)*];

            /// Retrieves the value from a state object.
            pub fn get_value(&self, state: &State) -> f64 {
                match self {
                    $(Self::$name => state.$field $([$index])? $(.$method())?,)*
                }
            }
        }

        impl Default for StateVariable {
            fn default() -> Self {
                Self::Time
            }
        }
    };
}

state_variables! {
    /// Simulation time
    #[tables] Time => time,
    /// Time since the last event
    #[tables] TimeSinceEvent => time_since_event,
    /// Inertial position (X)
    #[tables] Position1 => position[0],
    /// Inertial position (Y)
    #[tables] Position2 => position[1],
    /// Inertial position (Z)
    #[tables] Position3 => position[2],
    /// Distance from earth center
    #[tables] PositionNorm => position.norm(),
    /// Earth-relative position (X)
    #[tables] PositionPlanet1 => position_planet[0],
    /// Earth-relative position (Y)
    #[tables] PositionPlanet2 => position_planet[1],
    /// Earth-relative position (Z)
    #[tables] PositionPlanet3 => position_planet[2],
    /// Height above surface
    #[tables] Altitude => altitude,
    /// Used for the atmospheric model
    #[tables] AltitudeGeopotential => altitude_geopotential,
    /// Inertial velocity (X)
    #[tables] Velocity1 => velocity[0],
    /// Inertial velocity (Y)
    #[tables] Velocity2 => velocity[1],
    /// Inertial velocity (Z)
    #[tables] Velocity3 => velocity[2],
    /// Total inertial velocity
    #[tables] VelocityNorm => velocity.norm(),
    /// Earth-relative velocity (X)
    #[tables] VelocityPlanet1 => velocity_planet[0],
    /// Earth-relative velocity (Y)
    #[tables] VelocityPlanet2 => velocity_planet[1],
    /// Earth-relative velocity (Z)
    #[tables] VelocityPlanet3 => velocity_planet[2],
    /// Total earth-relative velocity
    #[tables] VelocityPlanetNorm => velocity_planet.norm(),
    /// Atmosphere-relative velocity (X)
    #[tables] VelocityAtmosphere1 => velocity_atmosphere[0],
    /// Atmosphere-relative velocity (Y)
    #[tables] VelocityAtmosphere2 => velocity_atmosphere[1],
    /// Atmosphere-relative velocity (Z)
    #[tables] VelocityAtmosphere3 => velocity_atmosphere[2],
    /// Total atmosphere-relative velocity
    #[tables] VelocityAtmosphereNorm => velocity_atmosphere.norm(),
    /// Inertial acceleration (X)
    Acceleration1 => acceleration[0],
    /// Inertial acceleration (Y)
    Acceleration2 => acceleration[1],
    /// Inertial acceleration (Z)
    Acceleration3 => acceleration[2],
    /// Total inertial acceleration
    AccelerationNorm => acceleration.norm(),
    /// Thrust force in body frame (X)
    ThrustForceBody1 => thrust_force_body[0],
    /// Thrust force in body frame (Y)
    ThrustForceBody2 => thrust_force_body[1],
    /// Thrust force in body frame (Z)
    ThrustForceBody3 => thrust_force_body[2],
    /// Total thrust force in body frame
    ThrustForceBodyNorm => thrust_force_body.norm(),
    /// Aerodynamic force in body frame (X)
    AeroForceBody1 => aero_force_body[0],
    /// Aerodynamic force in body frame (Y)
    AeroForceBody2 => aero_force_body[1],
    /// Aerodynamic force in body frame (Z)
    AeroForceBody3 => aero_force_body[2],
    /// Total aerodynamic force in body frame
    AeroForceBodyNorm => aero_force_body.norm(),
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (X)
    VehicleAccelerationBody1 => vehicle_acceleration_body[0],
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (Y)
    VehicleAccelerationBody2 => vehicle_acceleration_body[1],
    /// Vehicle sensed acceleration => Acceleration due to thrust and aero forces (Z)
    VehicleAccelerationBody3 => vehicle_acceleration_body[2],
    /// Total vehicle sensed acceleration
    VehicleAccelerationBodyNorm => vehicle_acceleration_body.norm(),
    /// Acceleration due to gravity (X)
    #[tables] GravityAcceleration1 => gravity_acceleration[0],
    /// Acceleration due to gravity (Y)
    #[tables] GravityAcceleration2 => gravity_acceleration[1],
    /// Acceleration due to gravity (Z)
    #[tables] GravityAcceleration3 => gravity_acceleration[2],
    /// Total acceleration due to gravity
    #[tables] GravityAccelerationNorm => gravity_acceleration.norm(),
    /// Total vehicle mass
    #[tables] Mass => mass,
    /// Propellant mass
    #[tables] PropellantMass => propellant_mass,
    /// Propellant massflow
    Massflow => massflow,
    /// Atmosphere temperature
    #[tables] Temperature => temperature,
    /// Atmosphere pressure
    #[tables] Pressure => pressure,
    /// Atmosphere density
    #[tables] Density => density,
    /// Vehicle mach number
    #[tables] MachNumber => mach_number,
    /// Dynamic pressure
    #[tables] DynamicPressure => dynamic_pressure,
    /// Angle of attack
    #[tables] Alpha => alpha,
    /// Roll angle with respect to launch frame
    #[tables] EulerAnglesRoll => euler_angles[0],
    /// Yaw angle with respect to launch frame
    #[tables] EulerAnglesYaw => euler_angles[1],
    /// Pitch angle with respect to launch frame
    #[tables] EulerAnglesPitch => euler_angles[2],
    /// Computed auto-throttle
    Throttle => throttle,
}
