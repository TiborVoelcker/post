# III. Coordinate Systems

*Formulation manual, p. III-1 to III-10 (PDF p. 27 to 36)*

**[p. III-1, PDF 27]**

POST uses numerous coordinate systems to provide the necessary reference systems for calculating required and optional data. These coordinate systems and the key transformations are described below.

## Coordinate System Definitions

**Earth-centered inertial (ECI) axes $(x_I, y_I, z_I)$.-** This system is an Earth-centered Cartesian system with $z_I$ coincident with the North Pole, $x_I$ coincident with the Greenwich Meridian at time zero and in the equatorial plane, and $y_I$ completing a right-hand system. The translational equations of motion are solved in this system (fig. III-1).

**Earth-centered rotating (ECR) axes $(x_R, y_R, z_R)$.-** This system is similar to the ECI system except that it rotates with the Earth so that $x_R$ is always coincident with the Greenwich Meridian (fig. III-1).

**Earth position coordinates $(\phi_g, \theta, h)$.** These are the familiar latitude, longitude, and altitude designators. Latitude is positive in the Northern Hemisphere. Longitude is measured positive East of Greenwich. Altitude is measured positive above the surface of the planet (fig. III-1).

**Geographic (G) axes $(x_G, y_G, z_G)$. -** This system is located at the surface of the planet at the vehicle's current geocentric latitude and longitude. The $x_G$ axis is in the local horizontal plane and points North, the $y_G$ axis is in the local horizontal plane and points East, and $z_G$ completes a right-hand system. This system is used to calculate parameters associated with azimuth and elevation angles (fig. III-2).

**Inertial launch (L) axes $(x_L, y_L, z_L)$. -** This is an inertial Cartesian system that is used as an inertial reference system from which the inertial attitude angles of the vehicle are measured. This coordinate system is automatically located at the

**[p. III-2, PDF 28]**

> **Figure III-1.- Coordinate Systems:** The planet as an ellipsoid with the polar axis $z_I$ (the same as $z_{VE}$), the axes $x_I$, $y_I$, $x_R$, $x_{VE}$, $y_{VE}$ in the equatorial plane and the direction of the vernal equinox next to $x_{VE}$. In the meridian of the vehicle: the geocentric latitude $\phi_c$ at the center of the planet, the geodetic latitude $\phi_g$ at the point where the local vertical crosses the equatorial plane, and the altitude $h$. The inertial longitude $\theta_I$ is measured in the equatorial plane from $x_I$ to the meridian of the vehicle. $\Theta$ is the angle from $x_{VE}$ to $x_I$. At the vehicle: the inertial velocity $\underline{V}_I$ with its flight path angle $\gamma_I$ and its azimuth $A_{ZI}$.

> **Figure III-2.- Launch Frame:** The planet with $x_I$, $y_I$, $z_I$. The L-frame is on the surface at the longitude $\theta_L$ (from $x_I$) and the latitude $\phi_L$: $x_L$ points up, $z_L$ is horizontal in the direction of the azimuth $A_{ZL}$ (from North), $y_L$ is horizontal. The G-frame is on the surface below the vehicle: $x_G$ points North, $y_G$ East, $z_G$ to the center of the planet.

**[p. III-3, PDF 29]**

geodetic latitude and inertial longitude of the vehicle at the beginning of the simulation unless overridden by user input of LATL and LONL. The azimuth, $A_{ZL}$, is zero unless overidden by user input. The orientation of this system is such that $x_L$ is along the positive radius vector if $\phi_L$ is input as the geocentric latitude, or along the local vertical if $\phi_L$ is not input or is input as the geodetic latitude. $z_L$ is in the local horizontal plane and is directed along the azimuth specified by $A_{ZL}$, and $y_L$ completes a right-hand system. This system is intended for use in simulating ascent problems for launch vehicles that use either inertial platform or strapdown-type angular commands. The inertial angles, $(\phi_I, \psi_I, \theta_I)$ are always measured with respect to this system and are automatically computed regardless of the steering option (IGUID) being used (fig. III-2).

**Body (B) axes $(x_B, y_B, z_B)$.-** The body axes form a right-hand Cartesian system aligned with the axes of the vehicle and centered at the vehicle's center of gravity. The $x_B$ axis is directed forward along the longitudinal axis of the vehicle, $y_B$ points right (out the right wing), and $z_B$ points downward, completing a right-hand system. All aerodynamic and thrust forces are calculated in the body system. These forces are then transformed to the inertial (I) system where they are combined with the gravitational forces (fig. III-3)

> **Figure III-3.- Body Frame.** A winged vehicle. The origin of the body frame is the center of gravity: $x_B$ points forward to the nose, $y_B$ to the right wing, $z_B$ down. The origin of the body reference frame is drawn at the nose: $x_{BR}$ points backward to the tail, $y_{BR}$ to the right, $z_{BR}$ up.

**[p. III-4, PDF 30]**

**Body reference (BR) axes $(x_{BR}, y_{BR}, z_{BR})$.-** The body reference system is a right-hand Cartesian system aligned with the body axes as follows. The $x_{BR}$ axis is directed along the negative $x_B$ axis, the $y_{BR}$ axis is directed along the positive $y_B$ axis, and the $z_{BR}$ is directed along the negative $z_B$ axis. This system is used to locate the vehicle's center of gravity, aerodynamic reference point, and engine gimbal locations for the static trim operation (fig. III-3).

**Orbital elements $(h_a, h_p, i, \omega, \theta, \Omega)$.-** This is a nonrectangular coordinate system used in describing orbital motion. The orbital elements are apogee altitude, perigee altitude, inclination, longitude of the ascending node, true anomaly, and argument of perigee. The apogee and perigee altitudes replace the standard orbital elements of semimajor axis and eccentricity (fig. III-4).

**Vernal Equinox (VE) Axes $(x_{VE}, y_{VE}, z_{VE})$.-** This is the 1950 mean equator and equinox Earth centered inertial system. The $x_{VE}$ axis is in the equatorial plane and is directed forward of the vernal equinox of 1950, the $z_{VE}$ axis is directed along the north pole, and $y_{VE}$ completes the right hand system (fig. III-1).

> **Figure III-4.- Orbital Parameters:** The equatorial plane with the axes I, J, K and an inclined orbit. $\Omega$ is measured in the equatorial plane from I to the ascending node, $\omega$ in the orbital plane from the ascending node to the periapsis direction, $\theta$ in the orbital plane from the periapsis direction to the satellite's position $\underline{r}_I$. The inclination $i$ is the angle between K and the angular momentum $\underline{h}$. $h_p$ is the altitude of the periapsis.

**[p. III-5, PDF 31]**

## Attitude Angles

The program contains the following standard attitude reference systems:

1. Inertial Euler angles;
2. Relative Euler angles;
3. Aerodynamic angles;
4. Inertial aerodynamic angles;

These variables are defined and illustrated below:

1) Inertial Euler angles (fig. III-5):

- $\phi_I$ - Inertial roll angle. The roll angle with respect to the L-frame (first rotation),
- $\psi_I$ - Inertial yaw angle. The yaw angle with respect to the L-frame (second rotation),
- $\theta_I$ - Inertial pitch angle. The pitch angle with respect to the L-frame (third rotation);

> **Figure III-5.- Inertial Euler Angles:** A vehicle with $x_L$, $y_L$, $z_L$ and $x_B$, $y_B$. It shows the roll angle $\phi_I$ from $y_L$, the yaw angle $\psi_I$ from $x_L$ and the pitch angle $\theta_I$ up to $x_B$.

2) Relative Euler angles (fig. III-6):

- $\psi_R$ - Relative yaw angle. This is the azimuth angle of the $x_B$ axis measured clockwise from the reference direction (first rotation),
- $\theta_R$ - Relative pitch angle. This is the elevation angle of the $x_B$ axis above the local horizontal plane (second rotation),
- $\phi_R$ - Relative roll angle. This is the roll angle about the $x_B$ axis (third rotation).

> **Figure III-6.- Relative Euler Angles:** A vehicle with $x_G$ and $x_B$, $y_B$, $z_B$. It shows the yaw angle $\psi_R$ from $x_G$ in the horizontal plane, the pitch angle $\theta_R$ from the horizontal plane up to $x_B$ and the roll angle $\phi_R$ from the horizontal plane down to $y_B$.

**[p. III-6, PDF 32]**

3) Aerodynamic angles (fig. III-7):

- $\sigma$ - Bank angle. Positive $\sigma$ is a positive rotation about the atmosphere relative velocity vector (first rotation),
- $\beta$ - Sideslip. Positive $\beta$ is a nose-left (negative) rotation when flying the vehicle upright (second rotation),
- $\alpha$ - Angle of attack. Positive $\alpha$ is a nose-up (positive) rotation when flying the vehicle upright (third rotation);

> **Figure III-7.- Aerodynamic Angles:** A vehicle with $x_B$, $y_B$, $z_B$ and the velocity $\underline{V}_A$. It shows the bank angle $\sigma$ about $\underline{V}_A$, the sideslip $\beta$ from $\underline{V}_A$ to the plane of symmetry and the angle of attack $\alpha$ in this plane up to $x_B$.

4) Inertial aerodynamic angles (fig. III-8):

- $\sigma_I$ - Bank angle. Positive $\sigma_I$ is a positive rotation about the atmosphere inertial velocity vector (first rotation),
- $\beta_I$ - Sideslip. Positive $\beta_I$ is a nose-left (negative) rotation when flying the vehicle upright (second rotation),
- $\alpha_I$ - Angle of attack. Positive $\alpha_I$ is a nose-up (positive) rotation when flying the vehicle upright (third rotation);

> **Figure III-8.- Inertial Aerodynamic Angles:** The same as figure III-7 with $V_I$, $\sigma_I$, $\beta_I$ and $\alpha_I$.

**[p. III-7, PDF 33]**

## Transformations

Numerous matrix transformations are required to transform data between the coordinate systems described in the previous section. The most important of these transformations is the [IB] matrix. The inverse (transpose) of this matrix is used to transform accelerations in the body frame to the planet-centered inertial frame. The remaining transformations are generally used to either compute [IB] or to transform auxiliary data into some convenient output coordinate system.

The [IB] matrix is functionally dependent on the attitude of the vehicle. This dependence is described by equations related to the attitude steering option selected by the user. The following matrix equations, which depend on this steering option, are used to compute the [IB] matrix.

```math
\left.\begin{aligned}
[IB] &= [LB][IL] && \text{(body rates or inertial Euler angles)} \\
[IB] &= [GB][IG] && \text{(relative Euler angles)} \\
[IB] &= [AB][GA][IG] && \text{(aerodynamic angles)}
\end{aligned}\right\}
\tag{III-1}
```

The basic relationships between the coordinate systems defined by these equations are illustrated in figure III-9. The inverse transformation can generally be computed by merely transposing the matrix elements because of the orthonormality of these matrices.

> **Figure III-9.- Matrix Transformations:** The frames I, G, A, L and B with an arrow for each matrix: IG from I to G, GA from G to A, AB from A to B, GB from G to B, IL from I to L, LB from L to B, and as a thick arrow IB from I to B.

**[p. III-8, PDF 34]**

A summary of these matrices is given below. The symbols s and c denote sin and cos, respectively.

**[IL], inertial to launch.-** The [IL] matrix depends on $\phi_L$, $\theta_L$, and $A_{ZL}$, and is given by

```math
[IL] = \begin{bmatrix}
c\phi_L c\theta_L & c\phi_L s\theta_L & s\phi_L \\
s\phi_L c\theta_L sA_{ZL} - cA_{ZL} s\theta_L & cA_{ZL} c\theta_L + sA_{ZL} s\phi_L s\theta_L & -sA_{ZL} c\phi_L \\
-sA_{ZL} s\theta_L - cA_{ZL} s\phi_L c\theta_L & sA_{ZL} c\theta_L - cA_{ZL} s\phi_L s\theta_L & cA_{ZL} c\phi_L
\end{bmatrix}
\tag{III-2}
```

**[LB], launch to body.-** The [LB] matrix is computed indirectly from the body rates by integrating the quaternion equations, or directly from inertial Euler angles. When the body rate option is used, the quaternion rate equation

```math
\begin{bmatrix} \dot{e}_0 \\ \dot{e}_1 \\ \dot{e}_2 \\ \dot{e}_3 \end{bmatrix}
= \frac{1}{2}
\begin{bmatrix}
-e_1 & e_2 & e_3 \\
e_0 & e_2 & -e_3 \\
e_0 & -e_1 & e_3 \\
e_0 & e_1 & -e_2
\end{bmatrix}
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix}
\tag{III-3}
```

is integrated to compute the [LB] matrix, which is then given by

```math
[LB] = \begin{bmatrix}
e_0^2 + e_1^2 - e_2^2 - e_3^2 & 2(e_1 e_2 + e_0 e_3) & 2(e_1 e_3 - e_0 e_2) \\
2(e_1 e_2 - e_0 e_3) & e_0^2 - e_1^2 + e_2^2 - e_3^2 & 2(e_0 e_1 + e_2 e_3) \\
2(e_1 e_3 + e_0 e_2) & 2(e_2 e_3 - e_0 e_1) & e_0^2 - e_1^2 - e_2^2 + e_3^2
\end{bmatrix}
\tag{III-4}
```

> **Typo:** The matrix in (III-3) does not belong to the matrix in (III-4): it changes the length of the quaternion, and the signs of $e_2$ and $e_3$ in the first row and the order of the elements in the other rows are wrong. The matrix that fits (III-4), checked numerically with $[\dot{LB}] = -[\underline{\omega} \times][LB]$, is
>
> ```math
> \begin{bmatrix}
> -e_1 & -e_2 & -e_3 \\
> e_0 & -e_3 & e_2 \\
> e_3 & e_0 & -e_1 \\
> -e_2 & e_1 & e_0
> \end{bmatrix}
> ```

**[p. III-9, PDF 35]**

When the inertial Euler angle option is used, [LB] is computed directly as

```math
[LB] = \begin{bmatrix}
c\psi_I c\theta_I & c\phi_I s\psi_I c\theta_I + s\phi_I s\theta_I & s\phi_I s\psi_I c\theta_I - c\phi_I s\theta_I \\
-s\psi_I & c\phi_I c\psi_I & s\phi_I c\psi_I \\
c\psi_I s\theta_I & c\phi_I s\psi_I s\theta_I - s\phi_I c\theta_I & s\phi_I s\psi_I s\theta_I + c\phi_I c\theta_I
\end{bmatrix}
\tag{III-5}
```

> **Note:** Some of the Greek letters in (III-5) are hardly printed in the scan. They were read from the remaining strokes, and the result is exactly the rotation by $\phi_I$ about x, $\psi_I$ about z and $\theta_I$ about y that p. III-5 describes.

**[IG], inertial to geographic.-** The [IG] matrix depends on the geocentric latitude and the inertial longitude, and is given by

```math
[IG] = \begin{bmatrix}
-s\phi_c c\theta_I & -s\phi_c s\theta_I & c\phi_c \\
-s\theta_I & c\theta_I & 0 \\
-c\phi_c c_I\theta & -c\phi_c s\theta_I & -s\phi_c
\end{bmatrix}.
\tag{III-6}
```

> **Typo:** "$c_I\theta$" in the last row is $c\theta_I$.

**[GB], geographic to body.-** The [GB] matrix depends on the relative Euler angles, and is given by

```math
[GB] = \begin{bmatrix}
c\theta_R c\psi_R & c\theta_R s\psi_R & -s\theta_R \\
s\phi_R s\theta_R c\psi_R - c\phi_R s\psi_R & s\phi_R s\theta_R s\psi_R + c\phi_R c\psi_R & s\phi_R c\theta_R \\
c\phi_R s\theta_R c\psi_R + s\phi_R s\psi_R & c\phi_R s\theta_R s\psi_R - s\phi_R c\psi_R & c\phi_R c\theta_R
\end{bmatrix}
\tag{III-7}
```

**[GA], geographic to atmospheric relative velocity system (ARVS).-** The [GA] matrix depends on the atmospheric relative flight azimuth and flightpath angles, and is given by

```math
[GA] = \begin{bmatrix}
c\gamma_A c\lambda_A & c\gamma_A s\lambda_A & -s\gamma_A \\
-s\lambda_A & c\lambda_A & 0 \\
s\gamma_A c\lambda_A & s\gamma_A s\lambda_A & c\gamma_A
\end{bmatrix}.
\tag{III-8}
```

> **Note:** $\lambda_A$ is the azimuth that chapter II calls $A_{ZA}$.

**[p. III-10, PDF 36]**

**[AB], ARVS to body.-** The [AB] matrix depends on the aerodynamic angles, and is given by

```math
[AB] = \begin{bmatrix}
c\alpha c\beta & -c\alpha s\beta c\sigma + s\alpha s\sigma & -c\alpha s\beta s\sigma - s\alpha c\sigma \\
s\beta & c\beta c\sigma & c\beta s\sigma \\
s\alpha c\beta & -s\alpha s\beta c\sigma - c\alpha s\sigma & -s\alpha s\beta s\sigma + c\alpha c\sigma
\end{bmatrix}
\tag{III-9}
```

Other transformations, which are not related to the calculation of the [IB] matrix, are presented below.

**[IP], inertial to planet relative.-** The [IP] matrix transforms between the Earth-centered inertial frame and the Earth-centered rotating frame. This matrix depends on the rotation rate of the planet and the total elapsed time of flight, and is given by

```math
[IP] = \begin{bmatrix}
c\Omega_p t & s\Omega_p t & 0 \\
-s\Omega_p t & c\Omega_p t & 0 \\
0 & 0 & 1
\end{bmatrix}.
\tag{III-10}
```

**[RB], body reference to body.-** The [RB] matrix transforms data in the body reference system to the body frame. This matrix has a constant value and is given by

```math
[RB] = \begin{bmatrix}
-1 & 0 & 0 \\
0 & 1 & 0 \\
0 & 0 & -1
\end{bmatrix}
\tag{III-11}
```

**[IV], inertial to vernal equinox.-** The [IV] matrix transforms between the ECI frame and the vernal equinox frame, and is given by

```math
[IV] = \begin{bmatrix}
c\,\Theta & s\,\Theta & 0 \\
-s\,\Theta & c\,\Theta & 0 \\
0 & 0 & 1
\end{bmatrix},
\tag{III-12}
```

where $\Theta = \text{GHA} + \dot{\Omega}(t - t_{reference})$.

> **Likely typo:** With $\Theta$ as the angle from $x_{VE}$ to $x_I$ (figure III-1), this matrix transforms from the vernal equinox frame to the ECI frame. The matrix from ECI to vernal equinox is its transpose: the utilization manual (p. 6.A.28.1, PDF p. 183) has XVE = cos(ANG) XI - sin(ANG) YI and YVE = sin(ANG) XI + cos(ANG) YI.
