# VII. Auxiliary Calculations

*Formulation manual, p. VII-1 to VII-19 (PDF p. 97 to 115)*

**[p. VII-1, PDF 97]**

In addition to computing the basic variables, POST also computes numerous auxiliary variables that are related to: (1) conic parameters, (2) range calculations, (3) tracking data, (4) analytic impact calculations, (5) velocity losses, and (6) velocity margins. The equations used to calculate these variables are presented below.

## Conic Calculations

The following Keplerian conic variables are computed.

| Symbol | Meaning and equation |
|---|---|
| $\mathcal{E}$ | energy, $\dfrac{V_I^2}{2} - \dfrac{\mu}{r_I}$ |
| $a$ | semimajor axis, $-\mu / 2\mathcal{E}$ |
| $h$ | angular momentum, $\lvert \underline{r}_I \times \underline{V}_I \rvert$ |
| $p$ | semilatus rectum, $h^2 / \mu$ |
| $e$ | eccentricity, $\sqrt{\lvert 1 - p/a \rvert}$ |
| $\Delta V$ | velocity required to circularize orbit, $\sqrt{\Delta\underline{V} \cdot \Delta\underline{V}}$, where the equations below apply |
| $i$ | inclination, $\cos^{-1}(h_z / h)$ |
| $\Omega$ | longitude of ascending node, $\cos^{-1}(\underline{\hat{x}}_I \cdot \underline{u}_\Omega)$, where $\underline{u}_\Omega = \underline{\hat{z}}_I \times \underline{h} / \lvert \underline{\hat{z}}_I \times \underline{h} \rvert$ |

Equations for $\Delta V$:

```math
\begin{aligned}
\underline{u}_h &= \underline{h}/h \\
\underline{u}_{RI} &= \underline{r}_I / r_I \\
\underline{u}_v &= \underline{u}_h \times \underline{u}_{rI} / \left|\underline{u}_h \times \underline{u}_{rI}\right| \\
\underline{V}_c &= (\mu / r_I)^{\frac{1}{2}}\,\underline{u}_v \\
\Delta\underline{V} &= \underline{V}_c - \underline{V}_I
\end{aligned}
```

**[p. VII-2, PDF 98]**

| Symbol | Meaning and equation |
|---|---|
| $\rho$ | argument of vehicle, $\rho = \cos^{-1}(\underline{u}_r \cdot \underline{u}_\Omega)$ |
| $T_{SP}$ | time since perigee, $\dfrac{P}{2\pi} M$ |
| $T_{TP}$ | time to perigee, $P - T_{SP}$ |
| $\phi_p$ | latitude of perigee, $\tan^{-1}\left(u_3 / \sqrt{u_1^2 + u_2^2}\right)$, where $\underline{u} = \cos(\omega) \underline{u}_\Omega + \sin(\omega) (\underline{u}_h \times \underline{u}_\Omega)$ |
| $\theta_p$ | longitude of perigee, $\tan^{-1}(u_2 / u_1)$ |
| $h_p$ | altitude of perigee, $r_p - R_s(\phi_p)$ |
| $h_a$ | altitude of apogee, $r_a - R_s(\phi_p)$ |
| $V_p$ | velocity at perigee, $\sqrt{\dfrac{\mu}{a} \left(\dfrac{1 + e}{1 - e}\right)}$ |
| $V_a$ | velocity at apogee, $\sqrt{\dfrac{\mu}{a} \left(\dfrac{1 - e}{1 + e}\right)}$ |
| $V_\infty$ | hyperbolic excess velocity, $\sqrt{2\mathcal{E}}$ |
| $\theta_{max}$ | maximum true anomaly for hyperbolic orbit, $\cos^{-1}(-1/e)$ |
| $\delta_{RA}$ | declination of outgoing asymptote, $\sin^{-1}[u_{r_\infty}(3)]$, where the equations below apply |
| $R_A$ | right ascension of outgoing asymptote, $\tan^{-1}\left(\dfrac{u_{r_\infty}(2)}{u_{r_\infty}(3)}\right)$ |

Equations for $\delta_{RA}$:

```math
\begin{aligned}
\underline{u}_T &= \underline{u}_h \times \underline{u}_{RI} \\
u_{r_\infty} &= \cos(\theta_{max} - \theta)\,\underline{u}_{rI} + \sin(\theta_{max} - \theta)\,\underline{u}_T
\end{aligned}
```

**[p. VII-3, PDF 99]**

| Symbol | Meaning and equation |
|---|---|
| $\theta$ | true anomaly, $\cos^{-1}\left(\dfrac{1}{e}\left(\dfrac{p}{r} - 1\right)\right)$ |
| $E$ | eccentric anomaly, $2 \tan^{-1}\left(\sqrt{\dfrac{1 - e}{1 + e}} \tan\dfrac{\theta}{2}\right)$ |
| $M$ | mean anomaly, $E - e \sin E$ |
| $\omega$ | argument of perigee, $\rho - \theta$ |
| $r_p$ | perigee radius, $a(1 - e)$ |
| $r_a$ | apogee radius, $a(1 + e)$ |
| $P$ | period, $2\pi \sqrt{\dfrac{a^3}{\mu}}$ |

> **Likely typo:** The denominator of $R_A$ is $u_{r_\infty}(1)$: the right ascension is measured in the x-y plane.

> **Note:** $\cos^{-1}$ only gives angles from 0° to 180°. $\Omega$, $\rho$ and $\theta$ need a check of the quadrant that the manual does not give: $\Omega$ is above 180° if the y component of $\underline{u}_\Omega$ is negative, $\rho$ if the vehicle is south of the equator, and $\theta$ if the radius is decreasing.

> **Note:** The altitude of apogee uses the radius of the planet at the latitude of *perigee*. The latitude of apogee is $-\phi_p$, which has the same radius. This is different from the orbital initialization (VI-12), which uses $R_E$.

## Range Calculations

The progam provides for various types of range calculations. The equations for these calculations are given below.

**Dot product downrange.-** The relative range angle, measured from the vehicle's initial position to its current position, is given by

```math
\phi_R = \cos^{-1}\left(\underline{u}_{r_{so}} \cdot \underline{u}_{r_s}\right),
\tag{VII-1}
```

where $\underline{u}_{r_{so}}$ is a unit vector along the initial position vector in Earth-centered rotating coordinates and $\underline{u}_{r_s}$ is a unit vector along the current position vector in Earth-centered rotating coordinates. The range over an oblate spheroid is calculated from the average radius to the surface, and is given by

```math
R_D = \left[\frac{r_{so} + r_s}{2}\right] \phi_R
\tag{VII-2}
```

**Crossrange and downrange via orbital plane reference.-** Referring to figure VII-1, identify the vehicle's position at time $t^\ast$ by O, and at a later time $t$ by P. At time $t^\ast$, the vehicle has a latitude of $\phi^\ast$, a longitude of $\theta^\ast$, and a velocity

**[p. VII-4, PDF 100]**

> **Figure VII-1.- Downrange and Crossrange Angles:** A globe with the points O (position at initial time) and P (position at subsequent time). A great circle runs through O at the angle $\lambda^\ast$ from the meridian. From P, a second great circle meets the first one at a right angle. Seen from the center of the globe, the downrange angle $\mu$ goes from O along the first great circle to this foot point, and the crossrange angle $\nu$ from the foot point to P. The latitudes and the longitude difference $\theta - \theta^\ast$ of the two points are also marked.

> **Likely typo:** The figure labels the latitude of O as $\phi$ and that of P as $\phi^\ast$. The text and (VII-3) use them the other way round.

**[p. VII-5, PDF 101]**

heading of $\lambda^\ast$. At time $t$ the vehicle is at latitude $\phi$ and longitude $\theta$. The downrange angle $(\mu)$ and the crossrange angle $(\nu)$ shown in the illustration are measured along, and normal to, the great circle through O, and are inclined to the meridian by $\lambda^\ast$. From analytical geometry, $\nu$ and $\mu$ can be expressed as

```math
\left.\begin{aligned}
\sin\nu = &-\sin\lambda^\ast \sin\phi^\ast \cos\phi_c \cos\theta' - \cos\lambda^\ast \cos\phi_c \sin\theta \\
&+ \sin\lambda^\ast \cos\phi^\ast \sin\phi_c \\
\sin\mu = &\,\big(-\cos\lambda^\ast \sin\phi^\ast \cos\phi \cos\theta' + \sin\lambda^\ast \cos\phi_c \sin\theta' \\
&+ \cos\lambda^\ast \cos\phi^\ast \sin\phi_c\big)/\cos\nu
\end{aligned}\right\}
\tag{VII-3}
```

```math
\cos\mu = \left(\cos\phi^\ast \cos\phi \cos\theta' + \sin\phi^\ast \sin\phi_c\right)/\cos\nu,
```

> **Typo:** In (VII-3) and in $\cos\mu$, $\theta$ is $\theta'$ and $\phi$ is $\phi_c$ everywhere. With this the equations were proven numerically; $\nu$ is positive to the left of the flight direction.

where $\theta^\ast$ and $\lambda^\ast$ can be defined in either of two ways:

1) The great circle to which $\nu$ and $\mu$ are referenced is fixed and rotating with the Earth. Then

```math
\left.\begin{aligned}
\lambda^\ast &= \text{Earth's relative heading} = \sin^{-1} \frac{v_R}{\sqrt{u_R^2 + v_R^2}} \\
\theta' &= \theta - \theta^\ast;
\end{aligned}\right\}
\tag{VII-4}
```

2) The great circle to which $\mu$ and $\nu$ are referenced is inertially fixed, having the Earth rotating below it. Then

```math
\begin{aligned}
\lambda^\ast &= \text{inertial heading} = \sin^{-1} \frac{v}{\sqrt{u^2 + v^2}} \\
\theta' &= \theta - \theta^\ast + \Omega_p (t - t^\ast).
\end{aligned}
\tag{VII-5}
```

> **Note:** $\sin^{-1}$ only gives headings from -90° to 90°. For headings toward the south, the sign of $u$ (north) is needed too, as in $A_{ZI}$ of (VII-7).

**[p. VII-6, PDF 102]**

Knowing $\nu$ and $\mu$, and crossrange $C_R$ and downrange $D_R$ distances are

```math
\left.\begin{aligned}
C_R &= R_{ave}\,\nu \\
D_R &= R_{ave}\,\mu,
\end{aligned}\right\}
\tag{VII-6}
```

where $R_{ave}$ is the average Earth radius between the initial and final points.

**[p. VII-7, PDF 103]**

## Auxiliary Position and Velocity Calculations

The solution from the translational equations is then used to calculate numerous output variables. The key variables directly computed from $(x_I, y_I, z_I)$ and $(V_{XI}, V_{YI}, V_{ZI})$ summarized below.

```math
\left.\begin{aligned}
r_I &= \text{geocentric radius} \\
&= (\underline{r}_I \cdot \underline{r}_I)^{\frac{1}{2}} \\
V_I &= \text{magnitude of the inertial velocity} \\
&= (\underline{V}_I \cdot \underline{V}_I)^{\frac{1}{2}} \\
\underline{V}_R &= \text{relative velocity} \\
&= \underline{V}_I - \underline{\Omega}_P \times \underline{r}_I \\
\underline{V}_A &= \text{atmospheric relative velocity} \\
&= \underline{V}_R + \underline{V}_W \\
V_R &= \text{magnitude of the relative velocity} \\
&= (\underline{V}_R \cdot \underline{V}_R)^{\frac{1}{2}} \\
V_A &= \text{magnitude of the atmospheric relative velocity} \\
&= (\underline{V}_A \cdot \underline{V}_A)^{\frac{1}{2}} \\
\underline{u}_{RI} &= \text{unit vector along radius vector} \\
&= \underline{r}_I / r_I \\
\underline{u}_{VI} &= \text{unit vector along inertial velocity vector} \\
&= \underline{V}_I / V_I \\
\gamma_I &= \text{inertial flight path angle} \\
&= \sin^{-1}\left[\underline{u}_{RI} \cdot \underline{u}_{VI}\right]
\end{aligned}\right\}
\tag{VII-7}
```

> **Typo:** The sign of the wind in $\underline{V}_A$ contradicts (IV-18) and (VI-10): $\underline{V}_A = \underline{V}_R - \underline{V}_W$. Meteorological wind data do not explain the plus, because the bias $A_{ZWB}$ in (IV-16) already turns them around.

**[p. VII-8, PDF 104]**

```math
\left.\begin{aligned}
\gamma_R &= \text{relative flight path angle} \\
&= \sin^{-1}\left[\underline{u}_{RI} \cdot \underline{u}_{VR}\right] \\
\gamma_A &= \text{atmospheric relative flight path angle} \\
&= \sin^{-1}\left[\underline{u}_{RI} \cdot \underline{u}_{VA}\right] \\
\underline{V}_{IG} &= \text{inertial velocity in the G-frame} \\
&= [IG]\,\underline{V}_I \\
\underline{V}_{RG} &= \text{relative velocity in the G-frame} \\
&= [IG]\,\underline{V}_R \\
\underline{V}_{AG} &= \text{atmospheric relative velocity in the G-frame} \\
&= [IG]\,\underline{V}_A \\
A_{ZI} &= \text{inertial azimuth} \\
&= \tan^{-1}\left[V_{YG}/V_{XG}\right] \\
A_{ZR} &= \text{relative azimuth} \\
&= \tan^{-1}\left[V_{RYG}/V_{RXG}\right] \\
A_{ZA} &= \text{atmospheric relative azimuth} \\
&= \tan^{-1}\left[V_{AYG}/V_{AXG}\right] \\
\phi_c &= \text{geocentric latitude} \\
&= \sin^{-1}\left[z_I/r_I\right] \\
\theta_I &= \text{inertial longitude} \\
&= \tan^{-1}\left[y_I/x_I\right]
\end{aligned}\right\}
\tag*{(VII-7)}
```

**[p. VII-9, PDF 105]**

```math
\left.\begin{aligned}
\theta_R &= \text{relative longitude} \\
&= \theta_I - \Omega_P (t - t_0) \\
\underline{A}_{SB} &= \text{sensed acceleration in the B-frame} \\
&= \underline{A}_{TB} + \underline{A}_{AB} \\
A_S &= \text{magnitude of the sensed acceleration} \\
&= (\underline{A}_S \cdot \underline{A}_S)^{\frac{1}{2}} \\
\underline{A}_{SI} &= \text{sensed acceleration in the ECI-frame} \\
&= [IB]^{-1}\left[\underline{A}_{TB} + \underline{A}_{AB}\right]
\end{aligned}\right\}
\tag*{(VII-7)}
```

> **Note:** (VII-7) continues over three pages, and its number is printed on each of them.

**[p. VII-10, PDF 106]**

## Auxilary Attitude Calculations

The attitude angles that are not used to generate the steering commands are computed for output in the auxiliary calculation subroutine. These equations are summarized below:

1) Aerodynamic angles:

```math
\left.\begin{aligned}
\alpha &= \tan^{-1}\left(V_{AZB}/V_{AXB}\right), \\
\beta &= \tan^{-1}\left(V_{AYB} \Big/ \sqrt{V_{AXB}^2 + V_{AZB}^2}\right), \\
\sigma &= \tan^{-1}\left(\frac{GB_{23} + \sin\beta \sin_A}{GB_{22} \cos A_{ZA} - GB_{21} \sin A_{ZA} \quad \cos\gamma_A}\right).
\end{aligned}\right\}
\tag{VII-8}
```

> **Typo:** The equation for $\sigma$ has lost some characters. "$\sin_A$" is $\sin\gamma_A$, and there are parentheses in the denominator. Proven numerically:
>
> ```math
> \sigma = \tan^{-1}\left(\frac{GB_{23} + \sin\beta \sin\gamma_A}{\left(GB_{22} \cos A_{ZA} - GB_{21} \sin A_{ZA}\right) \cos\gamma_A}\right)
> ```

2) Inertial Euler angles:

```math
\left.\begin{aligned}
\phi_I &= \tan^{-1}\left(LB_{23}/LB_{22}\right), \\
\psi_I &= -\sin^{-1}\left(LB_{21}\right), \\
\theta_I &= \tan^{-1}\left(LB_{31}/LB_{11}\right);
\end{aligned}\right\}
\tag{VII-9}
```

3) Relative Euler angles:

```math
\left.\begin{aligned}
\psi_R &= \tan^{-1}\left(GB_{12}/GB_{11}\right), \\
\theta_R &= -\sin^{-1}\left(GB_{13}\right), \\
\phi_R &= \tan^{-1}\left(GB_{23}/GB_{33}\right).
\end{aligned}\right\}
\tag{VII-10}
```

> **Note:** In the last line, "tan⁻¹" is only partly printed. (VII-9) and (VII-10) agree with (III-5) and (III-7).

**[p. VII-11, PDF 107]**

The relationship between the body rates and the attitude angles are:

1) Aerodynamic angles:

```math
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix} = \begin{bmatrix}
a_1 + d_1 \dot{\sigma} + (\sin\alpha)\,\dot{\beta} \\
a_2 + d_2 \sigma + \dot{\alpha} \\
a_3 + d_3 \dot{\sigma} - (\cos\alpha)\,\dot{\beta}
\end{bmatrix};
\tag{VII-11}
```

> **Typo:** In the second row, $\sigma$ is $\dot{\sigma}$. $a_i$ and $d_i$ are given in (V-58) and (V-59).

2) Inertial Euler angles:

```math
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix} = \begin{bmatrix}
\dot{\phi}_I \cos\psi_I \cos\theta_I - \dot{\psi}_I \sin\theta_I \\
\dot{\theta}_I - \dot{\phi}_I \sin\psi_I \\
\dot{\phi}_I \cos\psi_I \sin\theta_I + \dot{\psi}_I \cos\theta_I
\end{bmatrix};
\tag{VII-12}
```

3) Relative Euler angles:

```math
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix} = [GB] \begin{bmatrix}
\dfrac{v}{r} \\[1ex] \dfrac{-u}{r} \\[1ex] \dfrac{-v}{r} \tan\phi_c
\end{bmatrix} + \begin{bmatrix}
\dot{\phi}_R - \dot{\psi}_R \sin\theta_R \\
\dot{\theta}_R \cos\phi_R + \dot{\psi}_R \sin\phi_R \cos\theta_R \\
\dot{\psi}_R \cos\phi_R \cos\theta_R - \dot{\theta}_R \sin\phi_R
\end{bmatrix}
\tag{VII-13}
```

> **Note:** With the correction in (VII-11), all three relations were proven numerically with the derivatives of the rotation matrices.

**[p. VII-12, PDF 108]**

## Tracking Data

POST computes tracking information for as many as ten tracking stations per phase. The tracking stations are located on a reference ellipsoid and are specified in terms of their latitude, longitude, and altitude above the ellipsoid. These variables are illustrated in figure VII-2.

> **Figure VII-2.- Radar Tracking Schematic:** The northern half of the ellipsoid with a tracking station on its surface and the vehicle above it. At the station are the axes $X_s$ (north), $Y_s$ (east) and $-Z_s$ (up). The slant range vector $\underline{r}_{SR}$ ("range") goes from the station to the vehicle. The azimuth $A_{SL}$ is measured from $X_s$ to the horizontal projection of the range, the elevation $\gamma_{SL}$ from this projection up to the range. The station has the geocentric latitude $\phi_T$ and the geodetic latitude $\phi_{DT}$, and the longitude difference to the vehicle is $\theta - \theta_T$. The vehicle carries its body axes $x_B$, $y_B$, $z_B$.

**[p. VII-13, PDF 109]**

The position components of the tracker in the Earth-relative frame are given by

```math
\underline{r}_{TR} = (R_s + h_T) \begin{bmatrix}
\cos\phi_T \cos\theta_T \\
\cos\phi_T \sin\theta_T \\
\sin\phi_T
\end{bmatrix},
\tag{VII-14}
```

where $h_T$ is the altitude of the tracker, $\phi_T$ the latitude of the tracker, and $\theta_T$ the longitude of the tracker.

The slant range vector in the ECI frame is given by

```math
\underline{r}_{SR} = \underline{r}_I - [IP]^{-1} \underline{r}_{TR},
\tag{VII-15}
```

and the slant range is then computed as

```math
r_{SR} = \sqrt{\underline{r}_{SR} \cdot \underline{r}_{SR}}.
\tag{VII-16}
```

The elevation angle can then be computed as

```math
\gamma_T = \sin^{-1}\left(\underline{u}_{TR} \cdot \underline{r}_{SR}/r_{SR}\right),
\tag{VII-17}
```

where

```math
\underline{u}_{TR} = [IP]^{-1} \underline{r}_{TR} \big/ \left|[IP]^{-1} \underline{r}_{TR}\right|.
\tag{VII-18}
```

The slant range vector, transformed to the geographic frame, is

```math
\underline{r}_{SRG} = [IG]\,\underline{r}_{SR},
\tag{VII-19}
```

and thus the tracker's azimuth is given by

```math
A_{ZT} = \tan^{-1}\left(y_{SRG}/x_{SRG}\right).
\tag{VII-20}
```

> **Doubtful:** For the azimuth of figure VII-2, $[IG]$ must be the geographic frame at the *station* (its latitude and longitude). The manual does not say so; elsewhere $[IG]$ belongs to the vehicle.

The look angles are calculated from the slant range vector transformed to the body frame; i.e.,

```math
\underline{r}_{SRB} = [IB]\,\underline{r}_{SR}.
\tag{VII-21}
```

**[p. VII-14, PDF 110]**

Using the components of $\underline{r}_{SRB}$, the cone angle is then given by

```math
\psi_T = \cos^{-1}\left(x_{SRB}/r_{SR}\right),
\tag{VII-22}
```

and the clock angle is given by

```math
\alpha_c = \tan^{-1}\left(y_{SRB}/z_{SRB}\right).
\tag{VII-23}
```

Space losses are calculated for the tracking stations as follows:

```math
\left.\begin{aligned}
SL_1 &= 36.56 + 20 \log_{10}(R_{SLM} \cdot FR_1) \\
SL_2 &= 36.56 + 20 \log_{10}(R_{SLM} \cdot FR_2) \\
SL_3 &= 36.56 + 20 \log_{10}(R_{SLM} \cdot FR_3),
\end{aligned}\right\}
\tag{VII-24}
```

where

- $FR_1$ = 420.0 (command frequency)
- $FR_2$ = 2287.5 (telemetry frequency)
- $FR_3$ = 5765.0 (tracking frequency)
- $R_{SLM}$ = slant range distance in statute miles.

> **Note:** This is the free-space path loss in dB with the frequency in MHz. The exact constant is 36.58.

## Analytic Impact Calculations

The analytic impact calculations predict the geodetic latitude, longitude, and time of flight at impact for a vehicle with a given position and velocity to its intersection with the surface of the oblate planet. These calculations assume Keplerian motion and are not corrected for drag effects.

The basic problem in determining an impact point from a specified position and velocity $(\underline{r}_{I0}, \underline{V}_{I0})$ is in calculating the impact eccentric anomaly. This angle is determined by iteratively solving the equation

**[p. VII-15, PDF 111]**

```math
r_I(E) = R_s(\phi_c) + h_{ip}
\tag{VII-25}
```

where $h_{ip}$ is the desired impact altitude above the oblate planet and the position vector is given by

```math
\begin{aligned}
\underline{r}_I(E) &= f(E)\,\underline{r}_{I0} + g(E)\,\underline{V}_{I0} \\
f(E) &= \left(\cos(E - E_0) - e \cos E_0\right) / \left(1 - e \cos E_0\right) \\
g(E) &= \sqrt{\frac{a^3}{\mu}} \left(\sin\; E - E_0\right) - e \sin E + e \sin E_0.
\end{aligned}
\tag{VII-26}
```

> **Typo:** The parentheses of $g(E)$ are misplaced. Proven numerically: $g(E) = \sqrt{a^3/\mu} \left(\sin(E - E_0) - e \sin E + e \sin E_0\right)$.

Once the impact eccentric anomaly, $E_{ip}$, is determined, then the time, latitude, and longitude of impact are calculated as

```math
\begin{aligned}
t_{ip} &= t_0 + \sqrt{\frac{a^3}{\mu}} \left(E_{ip} - E_0 - e \sin E_{ip} + e \sin E_0\right) \\
\phi_{g_{ip}} &= \tan^{-1}\left(k z_{ip} \Big/ \sqrt{x_{ip}^2 + y_{ip}^2}\right) \\
\theta_{ip} &= \tan^{-1}\left(\frac{y_{ip}}{x_{ip}}\right) - \Omega_p t_{ip}
\end{aligned}
\tag{VII-27}
```

> **Note:** $k$ is $(R_E/R_P)^2$ of chapter IV. In $\theta_{ip}$, the time must count from the moment when the ECI frame and the Earth-relative frame coincide, as $(t - t_0)$ in (VII-7). $t_0$ in (VII-27) is the time of the given position and velocity.

**[p. VII-16, PDF 112]**

## Velocity Losses

There are two velocity loss options: (1) inertial velocity losses, and (2) atmospheric relative velocity losses. The inertial losses are used for orbital problems while the atmospheric relative losses are used for atmospheric flight problems.

The total change in the magnitude of the velocity is given by:

```math
V_f - V_i = \Delta V = \Delta V^\ast - \Delta V_{TV} - \Delta V_{AERO} - \Delta V_g - \Delta V_{atm}
\tag{VII-28}
```

where

```math
\begin{aligned}
\Delta V^\ast &= \int \sum \eta_i T_{vac_i} / m\,dt &&= \text{ideal velocity} \\
\Delta V_{TV} &= \int \frac{1}{m} \left(T_R - \underline{T}_R \cdot \underline{U}\right) dt &&= \text{thrust vector loss} \\
\Delta V_{AERO} &= \int -\frac{1}{m} \underline{F}_A \cdot \underline{U} &&= \text{aerodynamic loss} \\
\Delta V_g &= \int g \sin\gamma\,dt &&= \text{gravity loss} \\
\Delta V_{atm} &= \int \frac{P_a}{m} \sum A_{Ei}\,dt &&= \text{atmospheric pressure loss}
\end{aligned}
```

> **Likely typo:** $dt$ is missing in $\Delta V_{AERO}$.

Inertial losses are computed when $\underline{U} = [IB] \underline{V}_I / V_I$, and similarly atmospheric relative losses are computed when $\underline{U} = [IB] \underline{V}_A / V_A$.

## Velocity Margins

The program computes the amount of velocity margin available and the amount required, based on a percentage of the ideal velocity.

The velocity margin is calculated as

```math
\Delta V_M = g_0 I_{SP} \ln\left[\left(W_G / W_G - W_p\right)\right]
\tag{VII-29}
```

> **Likely typo:** The denominator is $(W_G - W_p)$, as in (VI-15).

The excess velocity is then given by

```math
\Delta V_E = \Delta V_M - \Delta V_\% \sqrt{\sum V_i^2}
\tag{VII-30}
```

> **Note:** The manual does not define the ΔV with the index % and $V_i$. By the text above, they are the percentage and the ideal velocities.

**[p. VII-17, PDF 113]**

## Sun-Shadow Calculations

The program computes several sun-shadow variables. These variables are used to calculate the sun-vehicle orientation angles, the sun-shadow conditions, and the position and velocity of the vehicle in the vernal equinox system. These auxilary variables are based upon the Greenwich hour angle (GHA), the Greenwich hour angle of the Sun (GHAS), the declination of the Sun $\delta_S$, and the time of reference past midnight (TRPM). The Greenwich hour angle, the right ascension and declination of the Sun remain constant during the simulation.

The vehicle position and velocity vectors in the vernal equinox system are given by

```math
\underline{r}_{VE} = [IV]\,\underline{r}_I
\tag{VII-31}
```

and

```math
\underline{V}_{VE} = [IV]\,\underline{V}_I.
\tag{VII-32}
```

The Sun unit vector in the (VE) system is

```math
\underline{u}_s = \begin{bmatrix}
c\delta_s \; c\Omega_s \\
c\delta_s \; s\Omega_s \\
s\delta_s
\end{bmatrix}
\tag{VII-33}
```

where

```math
\Omega_s = GHA + GHAS.
```

> **Doubtful:** $\Omega_s$ is the right ascension of the Sun. If both hour angles are counted toward the west, as usual, it is $GHA - GHAS$. The plus only fits if the program counts GHAS toward the east.

The Sun unit vector in the ECI system is calculated as

```math
\underline{u}_{sI} = [IV]' \underline{u}_s.
```

> **Note:** The matrix [IV] printed in (III-12) is the transpose of the one that is needed here; see the note there.

The cone and clock angles of the Sun vector in the body system are given as

```math
\left.\begin{aligned}
\delta_{cone} &= \cos^{-1}\left(\underline{u}_B \cdot \underline{u}_{sI}\right) \\
\delta_{clock} &= \tan^{-1}\left(y_{sB}/z_{sB}\right)
\end{aligned}\right\}
\tag{VII-34}
```

**[p. VII-18, PDF 114]**

where $\underline{u}_B$ is a unit vector in the direction of the $x_B$ axis, and

```math
\begin{bmatrix} x_{sB} \\ y_{sB} \\ z_{sB} \end{bmatrix} = [IB]\,\underline{u}_{sI}.
\tag{VII-35}
```

The program also computes a shadow function, which is used to determine when the vehicle is in or out of the Earth's shadow. This function is based upon a cylindrical shadow model and is given by

```math
S = \begin{cases}
A - \frac{1}{2}(R_E + R_p) & : \text{if } \underline{r}_I \cdot \underline{u}_s < 0. \\
-A + \frac{1}{2}(R_E + R_p) & : \text{if } \underline{r}_I \cdot \underline{u}_{sI} \geq 0,
\end{cases}
\tag{VII-36}
```

where

```math
\begin{aligned}
A &= \sqrt{\underline{A} \cdot \underline{A}} \\
\underline{A} &= \underline{r}_I - \left(\underline{r}_I \cdot \underline{u}_{sI}\right) \underline{u}_{sI}
\end{aligned}
```

If S<0, then the vehicle is in the shadow of the Earth. If S≥0, then the vehicle is in the sunlight. The vehicle is entering the shadow if $\dot{S} \leq 0$, and exiting if $\dot{S} > 0$.

> **Likely typo:** $\underline{u}_s$ in the first condition is $\underline{u}_{sI}$.

> **Doubtful:** The second line of (VII-36) is wrong for some positions on the day side: if the vehicle is farther than one Earth radius from the line through the center of the Earth and the Sun $(A > \frac{1}{2}(R_E + R_p))$, it gives S<0, "shadow", although the vehicle is in the sunlight.

## Multiple Vehicle

The program has the capability to simultaneously simulate the motion of two independent vehicles. One of the vehicles is active in the sense that it can be controlled using propulsion and/or aerodynamic forces. The other vehicle is passive in the sense that it cannot be controlled and is assumed to be out of the atmosphere and nonthrusting. As a result, the active vehicle is referred to as the pursuer, and the passive vehicle the target. The relative geometry between these two vehicles is defined in Figure VII-3.

A large number of output variables are calculated for the target vehicle. These variables are computed using equations that are identical to those used for the active vehicle. A complete list of these equations is given in Volume II - Utilization Manual. Only the key equations are in this section.

**[p. VII-19, PDF 115]**

The increment in position, velocity, and acceleration between the active and the target vehicle are given by

```math
\begin{aligned}
\Delta\underline{r} &= \underline{r}_I - \underline{r}_{It} = \Delta\underline{r}_o + \int \Delta\underline{V}\,dt \\
\Delta\underline{V} &= \underline{V}_I - \underline{V}_{It} = \Delta\underline{V}_0 + \int \Delta\underline{a}\,dt \\
\Delta\underline{a} &= \underline{a}_I - \underline{a}_{It}
\end{aligned}
\tag{VII-37}
```

> **Figure VII-3.- Relative Geometry between Active and Target Vehicles:** The Earth with the inertial axes $x_I$ (printed as $y_I$), $y_I$ and $Z_I$. The target vehicle is on its orbit at $\underline{r}_{It}$, the active vehicle next to it at $\underline{r}_I$. $\Delta\underline{r}$ points from the target to the active vehicle.
