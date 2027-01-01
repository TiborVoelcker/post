//! This module defines the [`State`] used throughout the project and the
//! [`StateVariable`], which is used to retrieve a variable from the
//! [`State`].
//!
//! # Algebraic loops
//! The user chooses the variables for the steering and the tables. This could
//! create an algebraic loop: The steering could use the acceleration, which
//! depends on the forces, which depend on the steering again.
//!
//! This is solved with a strict order: [`PrimaryState`], [`FlightConditions`],
//! [`Attitude`], [`State`]. Each one contains the one before, and is calculated
//! from it. This way, the compiler makes sure that a calculation only uses what
//! is already calculated, and the result neither needs values of the last time
//! step, nor an iteration.
//!
//! They implement [`Deref`], so `state.altitude` can be used instead of
//! `state.attitude.conditions.altitude`.

use nalgebra::{vector, SVector, Vector2, Vector3};
use serde::Deserialize;
use std::ops::Deref;

/// The state which is integrated. Everything else is calculated from it.
#[derive(Debug, Default, Clone)]
pub struct PrimaryState {
    /// Current simulation time in sec.
    pub time: f64,
    /// Time since last event in sec.
    pub time_since_event: f64,
    /// Inertial position in m.
    pub position: Vector3<f64>,
    /// Inertial velocity in m/s.
    pub velocity: Vector3<f64>,
    /// Vehicle total mass in kg.
    pub mass: f64,
}

/// The flight conditions, which do not depend on the attitude of the vehicle.
#[derive(Debug, Default, Clone)]
pub struct FlightConditions {
    /// The state from which the flight conditions are calculated.
    pub primary: PrimaryState,
    /// Remaining propellant mass in kg.
    pub propellant_mass: f64,
    /// Planet-relative position in m.
    pub position_planet: Vector3<f64>,
    /// Velocity with respect to the planet in m/s.
    pub velocity_planet: Vector3<f64>,
    /// Altitude above planet's oblate surface in m.
    pub altitude: f64,
    /// Geopotential altitude in m (used in atmospheric model).
    pub altitude_geopotential: f64,
    /// Acceleration due to gravity in m/s^2.
    pub gravity_acceleration: Vector3<f64>,
    /// Velocity with respect to the atmosphere in m/s.
    pub velocity_atmosphere: Vector3<f64>,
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
}

/// The attitude of the vehicle, which is calculated by the steering.
#[derive(Debug, Default, Clone)]
pub struct Attitude {
    /// The flight conditions from which the attitude is calculated.
    pub conditions: FlightConditions,
    /// Euler-angles in rad in the order: Roll, Yaw, Pitch
    pub euler_angles: [f64; 3],
    /// Angle-of-attack in rad.
    pub alpha: f64,
}

/// Represents the complete simulation state.
#[derive(Debug, Default, Clone)]
pub struct State {
    /// The attitude from which the forces are calculated.
    pub attitude: Attitude,
    /// Aerodynamic force in body frame in N.
    pub aero_force_body: Vector3<f64>,
    /// Engine throttle setting
    pub throttle: f64,
    /// Thrust force in body frame in N.
    pub thrust_force_body: Vector3<f64>,
    /// Propellant mass flow in kg/s.
    pub massflow: f64,
    /// "Sensed" acceleration of the vehicle in body frame in m/s^2.
    pub vehicle_acceleration_body: Vector3<f64>,
    /// Inertial acceleration in m/s^2.
    pub acceleration: Vector3<f64>,
}

impl Deref for FlightConditions {
    type Target = PrimaryState;

    fn deref(&self) -> &PrimaryState {
        &self.primary
    }
}

impl Deref for Attitude {
    type Target = FlightConditions;

    fn deref(&self) -> &FlightConditions {
        &self.conditions
    }
}

impl Deref for State {
    type Target = Attitude;

    fn deref(&self) -> &Attitude {
        &self.attitude
    }
}

impl PrimaryState {
    /// Create a primary state from a time vector, and a vector of the position,
    /// velocity and mass.
    pub fn from_vec(time: Vector2<f64>, state: SVector<f64, 7>) -> Self {
        Self {
            time: time[0],
            time_since_event: time[1],
            position: vector![state[0], state[1], state[2]],
            velocity: vector![state[3], state[4], state[5]],
            mass: state[6],
        }
    }

    /// Return a vector of the position, velocity and mass.
    pub fn to_vec(&self) -> SVector<f64, 7> {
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

impl State {
    /// The primary state, which can be changed between phases.
    pub fn primary_mut(&mut self) -> &mut PrimaryState {
        &mut self.attitude.conditions.primary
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
}

/// Defines an enum for choosing a variable of `$state`. Each entry is the name of
/// a variable, and its field in `$state`. The variables of `$parent` are
/// included.
macro_rules! variables {
    (
        $(#[$attribute:meta])*
        $enum:ident of $state:ident $(includes $parent:ident)? {$(
            $(#[$variable_attribute:meta])*
            $name:ident => $field:ident $([$index:literal])? $(.$method:ident())?,
        )*}
    ) => {
        #[derive(Debug, Copy, Clone, Deserialize, PartialEq)]
        $(#[$attribute])*
        #[serde(rename_all = "snake_case")]
        pub enum $enum {
            $($(#[$variable_attribute])* $name,)*
            $(
                /// A variable which is calculated before.
                #[serde(untagged)]
                $parent($parent),
            )?
        }

        impl $enum {
            /// Retrieves the value of the variable.
            pub fn get_value(&self, state: &$state) -> f64 {
                match self {
                    $(Self::$name => state.$field $([$index])? $(.$method())?,)*
                    $(Self::$parent(variable) => variable.get_value(state),)?
                }
            }
        }

        $(
            impl<T: Into<$parent>> From<T> for $enum {
                fn from(variable: T) -> Self {
                    Self::$parent(variable.into())
                }
            }
        )?
    };
}

variables! {
    /// The variables which are available for the steering.
    #[derive(Default)]
    ConditionVariable of FlightConditions {
        /// Simulation time
        #[default]
        Time => time,
        /// Time since the last event
        TimeSinceEvent => time_since_event,
        /// Inertial position (X)
        Position1 => position[0],
        /// Inertial position (Y)
        Position2 => position[1],
        /// Inertial position (Z)
        Position3 => position[2],
        /// Distance from earth center
        PositionNorm => position.norm(),
        /// Earth-relative position (X)
        PositionPlanet1 => position_planet[0],
        /// Earth-relative position (Y)
        PositionPlanet2 => position_planet[1],
        /// Earth-relative position (Z)
        PositionPlanet3 => position_planet[2],
        /// Height above surface
        Altitude => altitude,
        /// Used for the atmospheric model
        AltitudeGeopotential => altitude_geopotential,
        /// Inertial velocity (X)
        Velocity1 => velocity[0],
        /// Inertial velocity (Y)
        Velocity2 => velocity[1],
        /// Inertial velocity (Z)
        Velocity3 => velocity[2],
        /// Total inertial velocity
        VelocityNorm => velocity.norm(),
        /// Earth-relative velocity (X)
        VelocityPlanet1 => velocity_planet[0],
        /// Earth-relative velocity (Y)
        VelocityPlanet2 => velocity_planet[1],
        /// Earth-relative velocity (Z)
        VelocityPlanet3 => velocity_planet[2],
        /// Total earth-relative velocity
        VelocityPlanetNorm => velocity_planet.norm(),
        /// Atmosphere-relative velocity (X)
        VelocityAtmosphere1 => velocity_atmosphere[0],
        /// Atmosphere-relative velocity (Y)
        VelocityAtmosphere2 => velocity_atmosphere[1],
        /// Atmosphere-relative velocity (Z)
        VelocityAtmosphere3 => velocity_atmosphere[2],
        /// Total atmosphere-relative velocity
        VelocityAtmosphereNorm => velocity_atmosphere.norm(),
        /// Acceleration due to gravity (X)
        GravityAcceleration1 => gravity_acceleration[0],
        /// Acceleration due to gravity (Y)
        GravityAcceleration2 => gravity_acceleration[1],
        /// Acceleration due to gravity (Z)
        GravityAcceleration3 => gravity_acceleration[2],
        /// Total acceleration due to gravity
        GravityAccelerationNorm => gravity_acceleration.norm(),
        /// Total vehicle mass
        Mass => mass,
        /// Propellant mass
        PropellantMass => propellant_mass,
        /// Atmosphere temperature
        Temperature => temperature,
        /// Atmosphere pressure
        Pressure => pressure,
        /// Atmosphere density
        Density => density,
        /// Vehicle mach number
        MachNumber => mach_number,
        /// Dynamic pressure
        DynamicPressure => dynamic_pressure,
    }
}

variables! {
    /// The variables which are available for the tables.
    #[serde(expecting = "expected a flight condition or an attitude variable")]
    AttitudeVariable of Attitude includes ConditionVariable {
        /// Angle of attack
        Alpha => alpha,
        /// Roll angle with respect to launch frame
        EulerAnglesRoll => euler_angles[0],
        /// Yaw angle with respect to launch frame
        EulerAnglesYaw => euler_angles[1],
        /// Pitch angle with respect to launch frame
        EulerAnglesPitch => euler_angles[2],
    }
}

variables! {
    /// All variables, which are available for the end criterion.
    #[serde(expecting = "expected a simulation variable")]
    StateVariable of State includes AttitudeVariable {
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
        /// Propellant massflow
        Massflow => massflow,
        /// Computed auto-throttle
        Throttle => throttle,
    }
}
