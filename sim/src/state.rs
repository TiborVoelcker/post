//! This module defines the [`FullState`] used throughout the project and the
//! [`StateVariable`], which is used to retrieve a variable from the
//! [`FullState`].
//!
//! # Algebraic loops
//! The user chooses the variables for the steering and the tables. This could
//! create an algebraic loop: The steering could use the acceleration, which
//! depends on the forces, which depend on the steering again.
//!
//! This is solved with a strict order: The state is built step by step, and each
//! calculation gets the state with everything that is already calculated. This
//! way, the compiler checks the order, and the result neither needs values of the
//! last time step, nor an iteration.

use nalgebra::{vector, SVector, Vector2, Vector3};
use serde::Deserialize;

/// Defines the steps of the state. `B = A + Extension { ... }` defines the struct
/// `Extension` with its fields, and the struct `B` with the fields of `A` and
/// `Extension`. `a.with(extension)` creates `B`.
macro_rules! states {
    // Defines a struct
    (@struct $(#[$attribute:meta])* $name:ident {
        $($(#[$field_attribute:meta])* $field:ident: $type:ty,)*
    }) => {
        $(#[$attribute])*
        #[derive(Debug, Default, Clone)]
        pub struct $name {
            $($(#[$field_attribute])* pub $field: $type,)*
        }
    };

    // Defines the next step, and then the remaining ones
    (@next { $($(#[$old_attribute:meta])* $old_field:ident: $old_type:ty,)* }) => {};
    (@next { $($(#[$old_attribute:meta])* $old_field:ident: $old_type:ty,)* }
        $(#[$attribute:meta])*
        $new:ident = $old:ident + $extension:ident {
            $($(#[$field_attribute:meta])* $field:ident: $type:ty,)*
        }
        $($rest:tt)*
    ) => {
        states!(@struct $(#[$attribute])* $extension {
            $($(#[$field_attribute])* $field: $type,)*
        });
        states!(@struct
            #[doc = concat!("The [`", stringify!($old), "`] with the [`", stringify!($extension), "`].")]
            $new {
                $($(#[$old_attribute])* $old_field: $old_type,)*
                $($(#[$field_attribute])* $field: $type,)*
            }
        );

        impl $old {
            /// Adds the variables of the next step.
            pub fn with(&self, extension: $extension) -> $new {
                $new {
                    $($old_field: self.$old_field,)*
                    $($field: extension.$field,)*
                }
            }
        }

        states!(@next {
            $($(#[$old_attribute])* $old_field: $old_type,)*
            $($(#[$field_attribute])* $field: $type,)*
        } $($rest)*);
    };

    // Defines the first step
    ($(#[$attribute:meta])* $name:ident { $($fields:tt)* } $($rest:tt)*) => {
        states!(@struct $(#[$attribute])* $name { $($fields)* });
        states!(@next { $($fields)* } $($rest)*);
    };
}

states! {
    /// The state which is integrated. Everything else is calculated from it.
    InertialState {
        /// Current simulation time in sec.
        time: f64,
        /// Time since last event in sec.
        time_since_event: f64,
        /// Inertial position in m.
        position: Vector3<f64>,
        /// Inertial velocity in m/s.
        velocity: Vector3<f64>,
        /// Vehicle total mass in kg.
        mass: f64,
    }

    /// The variables relative to the planet, and the propellant.
    PlanetState = InertialState + PlanetConditions {
        /// Remaining propellant mass in kg.
        propellant_mass: f64,
        /// Planet-relative position in m.
        position_planet: Vector3<f64>,
        /// Velocity with respect to the planet in m/s.
        velocity_planet: Vector3<f64>,
        /// Inertial flight path angle in rad.
        flight_path_angle: f64,
        /// Flight path angle with respect to the planet in rad.
        flight_path_angle_planet: f64,
        /// Altitude above planet's oblate surface in m.
        altitude: f64,
        /// Geopotential altitude in m (used in atmospheric model).
        altitude_geopotential: f64,
        /// Acceleration due to gravity in m/s^2.
        gravity_acceleration: Vector3<f64>,
    }

    /// The atmospheric conditions.
    AtmosphericState = PlanetState + AtmosphericConditions {
        /// Velocity with respect to the atmosphere in m/s.
        velocity_atmosphere: Vector3<f64>,
        /// Flight path angle with respect to the atmosphere in rad.
        flight_path_angle_atmosphere: f64,
        /// Atmospheric temperature in K.
        temperature: f64,
        /// Atmospheric pressure in Pa.
        pressure: f64,
        /// Atmospheric density in kg/m^3.
        density: f64,
        /// Vehicle mach number.
        mach_number: f64,
        /// Dynamic pressure in Pa.
        dynamic_pressure: f64,
    }

    /// The attitude of the vehicle, which is calculated by the steering.
    AttitudeState = AtmosphericState + Attitude {
        /// Euler-angles in rad in the order: Roll, Yaw, Pitch
        euler_angles: [f64; 3],
        /// Angle-of-attack in rad.
        alpha: f64,
    }

    /// The forces on the vehicle, and the resulting acceleration.
    FullState = AttitudeState + Dynamics {
        /// Aerodynamic force in body frame in N.
        aero_force_body: Vector3<f64>,
        /// Engine throttle setting
        throttle: f64,
        /// Thrust force in body frame in N.
        thrust_force_body: Vector3<f64>,
        /// Propellant mass flow in kg/s.
        massflow: f64,
        /// "Sensed" acceleration of the vehicle in body frame in m/s^2.
        vehicle_acceleration_body: Vector3<f64>,
        /// Inertial acceleration in m/s^2.
        acceleration: Vector3<f64>,
    }
}

impl InertialState {
    /// Create an inertial state from a time vector, and a vector of the position,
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

impl FullState {
    /// Return only the inertial state.
    pub fn to_inertial(&self) -> InertialState {
        InertialState {
            time: self.time,
            time_since_event: self.time_since_event,
            position: self.position,
            velocity: self.velocity,
            mass: self.mass,
        }
    }

    /// Return a vector of the inertial state differentials: velocity,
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

/// Defines enums for choosing a variable of a state. Each entry is the name of a
/// variable, and its field in the state. Each enum also contains the variables of
/// the ones before it.
macro_rules! variables {
    // Defines the next enum, and then the remaining ones
    (@next { $($old:tt)* }) => {};
    (@next { $($old:tt)* }
        $(#[$attribute:meta])* $enum:ident of $state:ident { $($new:tt)* }
        $($rest:tt)*
    ) => {
        variables!(@enum $(#[$attribute])* $enum of $state { $($old)* $($new)* });
        variables!(@next { $($old)* $($new)* } $($rest)*);
    };

    // Defines an enum
    (@enum $(#[$attribute:meta])* $enum:ident of $state:ident {$(
        $(#[$variable_attribute:meta])*
        $name:ident => $field:ident $([$index:literal])? $(.$method:ident())?,
    )*}) => {
        $(#[$attribute])*
        #[derive(Debug, Default, Copy, Clone, Deserialize, PartialEq)]
        #[serde(rename_all = "snake_case")]
        pub enum $enum {
            $($(#[$variable_attribute])* $name,)*
        }

        impl $enum {
            /// Retrieves the value of the variable.
            pub fn get_value(&self, state: &$state) -> f64 {
                match self {
                    $(Self::$name => state.$field $([$index])? $(.$method())?,)*
                }
            }
        }
    };

    // Starts without any variables
    ($($enums:tt)*) => {
        variables!(@next {} $($enums)*);
    };
}

variables! {
    /// The variables which are available for the steering.
    SteeringVariable of AtmosphericState {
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
        /// Inertial flight path angle
        FlightPathAngle => flight_path_angle,
        /// Earth-relative velocity (X)
        VelocityPlanet1 => velocity_planet[0],
        /// Earth-relative velocity (Y)
        VelocityPlanet2 => velocity_planet[1],
        /// Earth-relative velocity (Z)
        VelocityPlanet3 => velocity_planet[2],
        /// Total earth-relative velocity
        VelocityPlanetNorm => velocity_planet.norm(),
        /// Earth-relative flight path angle
        FlightPathAnglePlanet => flight_path_angle_planet,
        /// Atmosphere-relative velocity (X)
        VelocityAtmosphere1 => velocity_atmosphere[0],
        /// Atmosphere-relative velocity (Y)
        VelocityAtmosphere2 => velocity_atmosphere[1],
        /// Atmosphere-relative velocity (Z)
        VelocityAtmosphere3 => velocity_atmosphere[2],
        /// Total atmosphere-relative velocity
        VelocityAtmosphereNorm => velocity_atmosphere.norm(),
        /// Atmosphere-relative flight path angle
        FlightPathAngleAtmosphere => flight_path_angle_atmosphere,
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

    /// The variables which are available for the tables.
    TableVariable of AttitudeState {
        /// Angle of attack
        Alpha => alpha,
        /// Roll angle with respect to launch frame
        EulerAnglesRoll => euler_angles[0],
        /// Yaw angle with respect to launch frame
        EulerAnglesYaw => euler_angles[1],
        /// Pitch angle with respect to launch frame
        EulerAnglesPitch => euler_angles[2],
    }

    /// All variables, which are available for the end criterion.
    StateVariable of FullState {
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
