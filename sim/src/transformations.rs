// Created by Tibor Völcker (tiborvoelcker@hotmail.de) on 17.12.23
// Last modified by Tibor Völcker on 22.05.24
// Copyright (c) 2023 Tibor Völcker (tiborvoelcker@hotmail.de)

//! Defines some helper function to create the transformations between the
//! coordinate frames.
//!
//! The matrices are written out as given in [3, p. III-8 ff.]. They are
//! rotation matrices by construction, so they are wrapped with
//! [`Rotation3::from_matrix_unchecked`]. [`Rotation3::from_matrix`] is meant
//! for matrices which are only approximately rotations: It iteratively searches
//! for the closest rotation, which is slow and does not always converge to the
//! correct one.

use nalgebra::{matrix, Rotation3};

/// Calculates the transformation matrix from inertial frame to the launch frame.
///
/// Uses the geocentric latitude, longitude and azimuth in rad.
pub fn inertial_to_launch(lat: f64, long: f64, az: f64) -> Rotation3<f64> {
    Rotation3::from_matrix_unchecked(matrix![
                                       lat.cos()*long.cos(),                                lat.cos()*long.sin(),           lat.sin();
        lat.sin()*long.cos()*az.sin() - az.cos()*long.sin(), az.cos()*long.cos() + az.sin()*lat.sin()*long.sin(), -az.sin()*lat.cos();
       -az.sin()*long.sin() - az.cos()*lat.sin()*long.cos(), az.sin()*long.cos() - az.cos()*lat.sin()*long.sin(),  az.cos()*lat.cos()
    ])
}

/// Calculates the transformation matrix from launch frame to body frame.
///
/// Uses the roll, yaw and pitch angles in rad.
pub fn launch_to_body(roll: f64, yaw: f64, pitch: f64) -> Rotation3<f64> {
    Rotation3::from_matrix_unchecked(matrix![
        yaw.cos()*pitch.cos(), roll.cos()*yaw.sin()*pitch.cos() + roll.sin()*pitch.sin(), roll.sin()*yaw.sin()*pitch.cos() - roll.cos()*pitch.sin();
                   -yaw.sin(),                                      roll.cos()*yaw.cos(),                                      roll.sin()*yaw.cos();
        yaw.cos()*pitch.sin(), roll.cos()*yaw.sin()*pitch.sin() - roll.sin()*pitch.cos(), roll.sin()*yaw.sin()*pitch.sin() + roll.cos()*pitch.cos()
    ])
}

/// Calculates the transformation matrix from launch frame to body frame.
///
/// Uses the launch geocentric latitude, longitude and azimuth in rad, as well as the
/// euler angles in rad in the order: Roll, Yaw, Pitch.
///
/// This function calls [`launch_to_body`] and [`inertial_to_launch`].
pub fn inertial_to_body(launch: [f64; 3], euler_angles: [f64; 3]) -> Rotation3<f64> {
    launch_to_body(euler_angles[0], euler_angles[1], euler_angles[2])
        * inertial_to_launch(launch[0], launch[1], launch[2])
}

/// Calculates the transformation matrix from inertial frame to planet relative
/// frame.
///
/// Uses the current simulation time in sec and the planet's rotation rate in
/// rad/sec.
pub fn inertial_to_planet(time: f64, rotation_rate: f64) -> Rotation3<f64> {
    Rotation3::from_matrix_unchecked(matrix![
        (rotation_rate*time).cos(), (rotation_rate*time).sin(), 0.;
       -(rotation_rate*time).sin(), (rotation_rate*time).cos(), 0.;
                                0.,                         0., 1.
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_almost_eq_abs;
    use nalgebra::{vector, Matrix3, Vector3};
    use std::f64::consts::PI;

    const EPSILON: f64 = 1e-12;

    /// Angles from -180° to 180° in 30° steps
    fn angles() -> impl Iterator<Item = f64> {
        (-6..=6).map(|i| f64::from(i) * PI / 6.)
    }

    /// Transformation into a frame which is rotated by `angle` around `axis`.
    fn rotated_frame(axis: Vector3<f64>, angle: f64) -> Rotation3<f64> {
        Rotation3::from_scaled_axis(axis * angle).transpose()
    }

    fn assert_same(left: Rotation3<f64>, right: Rotation3<f64>) {
        assert_almost_eq_abs!(vec left.matrix(), right.matrix(), EPSILON);
    }

    #[test]
    fn inertial_to_launch_axes() {
        for lat in angles().filter(|lat| lat.abs() <= PI / 2.) {
            for long in angles() {
                for az in angles() {
                    let launch = inertial_to_launch(lat, long, az);

                    let up = vector![lat.cos() * long.cos(), lat.cos() * long.sin(), lat.sin()];
                    let north =
                        vector![-lat.sin() * long.cos(), -lat.sin() * long.sin(), lat.cos()];
                    let east = vector![-long.sin(), long.cos(), 0.];
                    let downrange = az.cos() * north + az.sin() * east;

                    assert_almost_eq_abs!(vec launch * up, Vector3::<f64>::x(), EPSILON);
                    assert_almost_eq_abs!(vec launch * downrange, Vector3::<f64>::z(), EPSILON);
                    assert_almost_eq_abs!(
                        vec launch.matrix() * launch.matrix().transpose(),
                        Matrix3::<f64>::identity(),
                        EPSILON
                    );
                }
            }
        }
    }

    #[test]
    fn launch_to_body_is_roll_yaw_pitch() {
        for roll in angles() {
            for yaw in angles() {
                for pitch in angles() {
                    assert_same(
                        launch_to_body(roll, yaw, pitch),
                        rotated_frame(Vector3::y(), pitch)
                            * rotated_frame(Vector3::z(), yaw)
                            * rotated_frame(Vector3::x(), roll),
                    );
                }
            }
        }
    }

    #[test]
    fn inertial_to_planet_rotates_around_z() {
        for angle in angles() {
            assert_same(
                inertial_to_planet(angle, 1.),
                rotated_frame(Vector3::z(), angle),
            );
        }
    }
}
