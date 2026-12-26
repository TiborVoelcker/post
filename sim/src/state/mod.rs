//! This module defines the [`State`] used throughout the project.
//!
//! The state is split into the stages in which it is calculated. Each stage only
//! depends on the ones before it. A function which takes some of the stages can
//! therefore only read variables which are already calculated.
//!
//! The variables which can be named in the configuration are split the same way,
//! see [`ConditionVariable`], [`TableVariable`] and [`StateVariable`].

mod variables;

pub use variables::{
    AttitudeVariable, ConditionVariable, DynamicsVariable, StateVariable, TableVariable,
};

use nalgebra::{vector, SVector, Vector2, Vector3};

/// The first stage. It is integrated by the integrator.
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

/// The second stage. It does not depend on the attitude of the vehicle.
#[derive(Debug, Default, Clone)]
pub struct FlightConditions {
    /// Remaining propellant mass in kg.
    pub propellant_mass: f64,
    /// Planet-relative position in m.
    pub position_planet: Vector3<f64>,
    /// Velocity with respect to the planet in m/s.
    pub velocity_planet: Vector3<f64>,
    /// Inertial flight path angle in rad.
    pub flight_path_angle: f64,
    /// Flight path angle with respect to the planet in rad.
    pub flight_path_angle_planet: f64,
    /// Altitude above planet's oblate surface in m.
    pub altitude: f64,
    /// Geopotential altitude in m (used in atmospheric model).
    pub altitude_geopotential: f64,
    /// Acceleration due to gravity in m/s^2.
    pub gravity_acceleration: Vector3<f64>,
    /// Velocity with respect to the atmosphere in m/s.
    pub velocity_atmosphere: Vector3<f64>,
    /// Flight path angle with respect to the atmosphere in rad.
    pub flight_path_angle_atmosphere: f64,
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

/// The third stage. It is the orientation of the vehicle.
#[derive(Debug, Default, Clone)]
pub struct Attitude {
    /// Euler-angles in rad in the order: Roll, Yaw, Pitch
    pub euler_angles: [f64; 3],
    /// Angle-of-attack in rad.
    pub alpha: f64,
}

/// The last stage. It consists of the forces on the vehicle and the resulting
/// acceleration.
#[derive(Debug, Default, Clone)]
pub struct Dynamics {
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

/// Represents the complete simulation state.
#[derive(Debug, Default, Clone)]
pub struct State {
    pub primary: PrimaryState,
    pub conditions: FlightConditions,
    pub attitude: Attitude,
    pub dynamics: Dynamics,
}

impl PrimaryState {
    /// Create the primary state from a time and state vector.
    ///
    /// The state vector contains the position, velocity and mass.
    pub(crate) fn from_vec(time: Vector2<f64>, state: SVector<f64, 7>) -> Self {
        Self {
            time: time[0],
            time_since_event: time[1],
            position: vector![state[0], state[1], state[2]],
            velocity: vector![state[3], state[4], state[5]],
            mass: state[6],
        }
    }

    /// Return a vector of the position, velocity and mass.
    pub(crate) fn to_vec(&self) -> SVector<f64, 7> {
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
    /// Return a vector of the primary state differentials: velocity,
    /// acceleration and mass flow.
    pub(crate) fn to_differentials_vector(&self) -> SVector<f64, 7> {
        let velocity = self.primary.velocity;
        let acceleration = self.dynamics.acceleration;
        vector![
            velocity[0],
            velocity[1],
            velocity[2],
            acceleration[0],
            acceleration[1],
            acceleration[2],
            self.dynamics.massflow,
        ]
    }
}
