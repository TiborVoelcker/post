# IV. Planet Model

*Formulation manual, p. IV-1 to IV-15 (PDF p. 37 to 51)*

**[p. IV-1, PDF 37]**

The planet model is composed of three types of data and equations. These are: (1) oblate planet geometry and constants, (2) an atmosphere model that computes atmospheric pressure, density, temperature, and speed of sound, and (3) a gravitational model that computes the gravitational accelerations. The user selects the appropriate models and inputs the corresponding data. The input data and the equations used in these models are described below.

## Oblate Spheroid

The 1960 Fisher Earth model is preloaded into the program. This model is defined by the equatorial radius $R_E$, the polar radius $R_P$, the rotation rate $\Omega_p$, the gravitational constant $\mu$, and the second, third, and fourth gravitational harmonics, $J_2$, $J_3$, and $J_4$, respectively. The stored values for these constants are:

```math
\begin{aligned}
R_E &= 2.0925741 \times 10^7 \text{ ft}, \\
R_P &= 2.0855590 \times 10^7 \text{ ft}, \\
\Omega_p &= 7.29211 \times 10^{-5} \text{ rad/s}, \\
\mu &= 1.4076539 \times 10^{16} \text{ ft}^3/\text{s}^2, \\
J_2 &= 1.0823 \times 10^{-3}, \\
J_3 &= 0, \\
J_4 &= 0.
\end{aligned}
```

The constants $J_3$ and $J_4$ are preloaded as zero, but can be initialized by input. For example, if the Smithsonian Earth model is desired, then these constants would be input as

```math
\begin{aligned}
J_2 &= 1.082639 \times 10^{-3}, \\
J_3 &= -2.565 \times 10^{-6}, \\
J_4 &= -1.608 \times 10^{-6}, \\
\mu &= 1.407645794 \times 10^{16} \text{ ft}^3/\text{s}^2,
\end{aligned}
```

> **Note:** The digits "07" in the first value of $\mu$ are partly missing in the scan. The programmer's manual (PDF p. 65) has 1.4076539E+16.

**[p. IV-2, PDF 38]**

```math
\begin{aligned}
\Omega_p &= 7.29211515 \times 10^{-5} \text{ rad/s}, \\
R_E &= 2.092566273 \times 10^7 \text{ ft}, \\
R_P &= 2.08550242 \times 10^7 \text{ ft}.
\end{aligned}
```

The geometry of this spheroid is illustrated in figure IV-1. The pertinent equations related to this model are

```math
\left.\begin{aligned}
\phi_c &= \sin^{-1}(z_I / r_I) \\
\phi_g &= \tan^{-1}(k \tan \phi_c), \qquad k = (R_E / R_P)^2 \\
R_s &= R_E \left(1 + (k - 1) \sin^2 \phi_c\right)^{-\frac{1}{2}} \\
h &= r_I - R_s,
\end{aligned}\right\}
\tag{IV-1}
```

where $\phi_c$ is the geocentric latitude, $\phi_g$ is the geodetic latitude, $\theta_I$ is the inertial longitude, $\theta$ is the relative longitude with respect to the planet, $r_I$ is the distance from the center of the planet to the vehicle, $R_s$ is the distance from the center of the planet to the planet surface, and $h$ is the distance from the planet surface to the vehicle.

**[p. IV-3, PDF 39]**

> **Figure IV-1.- Oblate Planet:** An ellipse with the half axes $R_E$ (equator) and $R_P$ (poles). A line from the center to the vehicle has the angle $\phi_c$ to the equator. It crosses the surface at the distance $R_S$, and the altitude $h$ is measured along the same line from there to the vehicle. The line perpendicular to the surface at this point has the angle $\phi_g$ to the equator.

## Gravitational Model

The gravitational model includes optionally second, third, and fourth harmonic terms. The potential function for this model is

```math
\begin{aligned}
U = -\mu \Bigg[ \frac{1}{r} &- \frac{J_2}{2} R_E^2 \left( \frac{3z^2}{r^5} - \frac{1}{r^3} \right) - \frac{J_3}{2} R_E^3 \left( 5\frac{z^3}{r^7} - \frac{3z}{r^5} \right) \\
&- \frac{J_4}{8} R_E^4 \left( 35\frac{z^4}{r^9} - 30\frac{z^2}{r^7} + \frac{3}{r^5} \right) \Bigg].
\end{aligned}
\tag{IV-2}
```

**[p. IV-4, PDF 40]**

The gravitational accelerations calculated from this potential function are:

```math
\left.\begin{aligned}
G_{XI} &= -\frac{\partial U}{\partial x_I} \\
&= -\mu \frac{x}{r^3} P(z, r) \\
G_{YI} &= -\frac{\partial U}{\partial y_I} \\
&= -\mu \frac{y}{r^3} P(z, r) \\
G_{ZI} &= -\frac{\partial U}{\partial z_I} \\
&= -\frac{\mu}{r^3} \Bigg[ \left(1 + JR^2 (3 - 5Z^2)\right) z + H \frac{R^3}{r} \left(6z^2 - 7z^2 Z^2 - \frac{3}{5} r^2\right) \\
&\qquad + DR^4 \left(\frac{15}{7} - 10Z^2 + 9Z^4\right) z \Bigg],
\end{aligned}\right\}
\tag{IV-3}
```

where $x = x_I$, $y = y_I$, $z = z_I$, $r = r_I$, and

```math
\left.\begin{aligned}
R &= R_E / r_I \\
Z &= z_I / r_I \\
J &= \frac{3}{2} J_2 \\
H &= \frac{5}{2} J_3 \\
D &= -\frac{35}{8} J_4 \\
P(z, r) &= \Bigg[ 1 + JR^2 (1 - 5Z^2) + H \frac{R^3}{r} (3 - 7Z^2) z \\
&\qquad + DR^4 \left(9Z^4 - 6Z^2 + \frac{3}{7}\right) \Bigg].
\end{aligned}\right\}
\tag{IV-4}
```

> **Note:** (IV-3) and (IV-4) agree numerically with the gradient of (IV-2).

**[p. IV-5, PDF 41]**

## Atmosphere Models

POST has the optional capability of three atmospheric models--the general table lookup, the 1962 U.S. standard atmosphere, and the 1963 Patrick AFB atmosphere using polynomials. The general table lookup model gives the user the flexibility of inputing his own atmospheric model if none of the preloaded models is adequate. This is particularly useful in performing trajectory analysis for planets other than Earth. The parameters required to define the atmospheric effects are the atmospheric pressure $p$, atmospheric density $\rho$, speed of sound $C_s$, and atmospheric temperature $T$. These parameters are functions of the oblate altitude $h$.

**Table lookup atmosphere model.-** The table lookup atmosphere model can be defined entirely by using tables that show pressure, temperature, speed of sound, and density as functions of altitude. The speed of sound and density tables can be omitted if desired; in this case, the speed of sound and density are computed as

```math
\begin{aligned}
C_s &= \sqrt{K_1 T} \\
\rho &= K_2 \frac{p}{T},
\end{aligned}
\tag{IV-5}
```

where

```math
\begin{aligned}
K_1 &= \frac{\gamma R^\ast}{M_0} \\
K_2 &= \frac{M_0}{R^\ast} \\
\gamma &= \text{ratio of specific heats} \\
M_0 &= \text{molecular weight} \\
R^\ast &= \text{universal gas constant.}
\end{aligned}
```

**1962 U.S. standard atmosphere model.-** The 1962 U.S. standard atmosphere model is given as a function of geopotential altitude $(H_g)$, which is computed as

```math
H_g = \frac{R_A h}{R_A + h},
\tag{IV-6}
```

**[p. IV-6, PDF 42]**

where

```math
\begin{aligned}
R_A &= \text{average Earth radius} = \frac{1}{2}(R_E + R_P) \\
h &= \text{oblate altitude.}
\end{aligned}
```

The molecular scale temperature, $T_M$, is defined by a series of linear segments $(L_M)$ as a function of geopotential altitude $(H_g)$.

The corner points connecting the straight-line segments are referred to as base altitudes $(H_B)$, base temperatures $(T_{M_B})$, etc. From a table of base altitudes, base temperatures, and $dT_M/dH$ $(L_M)$ (the slope within the linear segments), the temperature at any desired altitude can be calculated from the following equation:

```math
T_M = T_{M_B} + L_{M_B} (H_g - H_B).
\tag{IV-7}
```

Values of $P_B$, $T_{M_B}$, and $L_{M_B}$ versus $H_B$ are presented in table IV-1.

The atmospheric pressure is determined as follows:

```math
\left.\begin{aligned}
P &= P_B \left[\frac{T_{M_B}}{T_M}\right] \exp\left[\left(\frac{g_0 M_0}{R^\ast}\right) \Big/ L_{M_B}\right] && \text{for segments with } L_{M_B} \neq 0, \text{ and} \\
P &= P_B \exp\left[-\frac{g_0 M_0}{R^\ast} \frac{(H - H_B)}{T_{M_B}}\right] && \text{for segments with } L_{M_B} = 0,
\end{aligned}\right\}
\tag{IV-8}
```

where $P_B$ is the base pressure corresponding to the given base altitude $H_g$. These base pressures can be calculated once the sea-level pressure, $P_0$, and the temperature profile have been specified.

> **Typo:** In the first line of (IV-8), "exp" means "to the power of", not the exponential function:
>
> ```math
> P = P_B \left[\frac{T_{M_B}}{T_M}\right]^{\left(\frac{g_0 M_0}{R^\ast}\right) / L_{M_B}}
> ```
>
> With this formula, the pressure at the end of every segment of table IV-1 is the base pressure of the next one (except for the two misprints noted there).

**[p. IV-7, PDF 43]**

Having calculated the temperature and pressure, the density, $\rho$, speed of sound, $C_s$, and atmospheric viscosity, $\mu_A$, are determined as follows:

```math
\left.\begin{aligned}
\rho &= \left(\frac{M_0}{R^\ast}\right) \frac{P}{T_M} \\
C_s &= \left(\frac{\gamma R^\ast}{M_0}\right)^{\frac{1}{2}} T_M^{\frac{1}{2}} \\
\mu_A &= \frac{\beta T_M^{3/2}}{T_M + S},
\end{aligned}\right\}
\tag{IV-9}
```

where $g_0$ is the acceleration of gravity at sea level, $M_0$ is the molecular weight of air at sea level, $R^\ast$ is the gas constant, $\gamma$ is the ratio of specific heats, and $\beta$ and $S$ are Sutherland's constants.

```math
\left.\begin{aligned}
M_0 &= 28.9644 \\
R^\ast &= 8.31432 \times 10^3 \ \frac{\text{J}}{(°\text{K}) (\text{kg-mol})} \\
\gamma &= 1.40 \\
\beta &= 1.458 \times 10^{-6} \ \frac{\text{kg}}{\text{sec m } (°\text{K})^{\frac{1}{2}}} \\
S &= 110.4°\text{K} = 198.72°\text{R} \\
g_0 &= 9.80665 \text{ m/sec}^2 = 32.174 \text{ ft/sec}^2.
\end{aligned}\right\}
\tag{IV-10}
```

In the 1962 U.S. standard atmosphere, the molecular weight varies with altitude above approximately 90 km; in POST the molecular weight is assumed constant, resulting in a slight discrepancy above 90 km. In the 1962 U.S. standard atmosphere, geometric altitude is transformed to geopotential altitude, which is used throughout. Thus, above 90 km, a constant slope of molecular scale temperature versus geopotential altitude is used instead of the constant slope of temperature versus geometric altitude.

**[p. IV-8, PDF 44]**

**Table IV-1. - 1962 U. S. Standard Atmosphere Profile**

| $H_B$, ft | $P_B$, psf | $T_{M_B}$, °R | $L_{M_B}$, °R/ft |
|---:|---|---:|---|
| 0.0 | 0.21162166 + 4 | 518.67 | -0.35661600 - 2 |
| 36 089.239 | 0.47268050 + 3 | 389.97 | 0.0 |
| 65 616.797 | 0.11434543 + 3 | 389.97 | 0.54863995 - 3 |
| 104 986.87 | 0.18128948 + 2 | 411.57 | 0.15361920 - 2 |
| 154 199.48 | 0.23163263 + 1 | 487.17 | 0.0 |
| 170 603.68 | 0.12322603 + 1 | 487.17 | -0.10972801 - 2 |
| 200 131.23 | 0.38032532 + 0 | 454.77 | -0.21945600 - 2 |
| 259 186.35 | 0.21673064 - 1 | 325.17 | 0.0 |
| 291 151.57 | 0.34333824 - 2 | 325.17 | 0.16953850 - 2 |
| 323 002.74 | 0.62814785 - 3 | 379.17 | 0.28345707 - 2 |
| 354 753.59 | 0.15361733 - 3 | 469.17 | 0.56867005 - 2 |
| 396 406.39 | 0.52676024 - 4 | 649.17 | 0.11443751 - 1 |
| 480 781.04 | 0.10566108 - 4 | 1 729.17 | 0.86358208 - 2 |
| 512 046.16 | 0.77263469 - 5 | 1 999.17 | 0.57749093 - 2 |
| 543 215.48 | 0.58405376 - 5 | 2 179.17 | 0.40610461 - 2 |
| 605 268.45 | 0.35246030 - 5 | 2 431.17 | 0.29274135 - 2 |
| 728 243.91 | 0.14559124 - 5 | 2 791.17 | 0.23812804 - 2 |
| 939 894.74 | 0.39418091 - 6 | 3 295.17 | 0.20152600 - 2 |
| 1 234 645.7 | 0.84380249 - 7 | 3 889.17 | 0.16354849 - 2 |
| 1 520 799.4 | 0.22945543 - 7 | 4 357.17 | 0.11010085 - 2 |
| 1 798 726.4 | 0.72259271 - 8 | 4 663.17 | 0.73319725 - 3 |
| 2 068 776.5 | 0.24958752 - 8 | 4 861.17 | 0.0 |

> **Note:** "0.21162166 + 4" means $0.21162166 \times 10^4$.

> **Typo:** The base altitude 396 406.39 ft must be 386 406.39 ft: only then is the temperature continuous. The base pressure 0.10566108 - 4 must be 0.10586108 - 4: only then is the pressure continuous. All other rows are continuous in temperature and pressure (checked numerically).

**[p. IV-9, PDF 45]**

**1963 Patrick AFB atmosphere using polynomials.-** In this model, pressure and temperature are calculated as functions of geometric altitude ($h$). These parameters are calculated in metric units and converted to English units if required.

Pressure:

1. Altitude region = 0 to 28 000 meters: line 1, where $P_1$ = 10.0 Newtons/cm²;
2. Altitude region = 28 000 to 83 004 meters: line 2;
3. Altitude region = 83 004 to 90 000 meters: line 3;
4. Altitude region = 90 000 to 700 000 meters: line 4.

```math
\left.\begin{aligned}
P &= P_1 \exp(A + A_1 h + A_2 h^2 + A_3 h^3 + A_4 h^4 + A_5 h^5) \\
P &= g_0 \times 10^{-4} \exp(A + A_1 h + A_2 h^2 + A_3 h^3 + A_4 h^4 + A_5 h^5); \\
P &= P_B \exp\left(\frac{-1.373301523 \times 10^{12} \ \ h - h_B}{T_B (6344860 + h)(6344860 + h_B)}\right); \\
L_n(P) &= L_n(P_B) + \left. \frac{1.373301523 \times 10^{12}}{L_m (6344860 + h)(6344860 + h_B)} \right) L_n\left(\frac{T_{M_B}}{T_{M_B} + L_m (h - h_B)}\right).
\end{aligned}\right\}
\tag{IV-11}
```

> **Typo:** In line 3, $h - h_B$ is a factor of the numerator, $-1.373301523 \times 10^{12} (h - h_B)$. In line 4, the opening parenthesis before the fraction is missing.

> **Note:** All four lines give the pressure in N/cm². $L_n$ is the natural logarithm, $L_m$ is needed in °K/m here (table IV-3 has °K/km).

**[p. IV-10, PDF 46]**

Temperature:

1. Altitude region = 0 to 10 832.1 meters: line 1;
2. Altitude region = 10 832.1 to 83 004 meters:\* line 2;
3. Altitude region = 83 004 to 90 000 meters: line 3. However, in this region $L_k = 0$, and thus line 4;
4. Altitude region = 90 000 to 700 000 meters: line 5.

```math
\left.\begin{aligned}
T &= T^\ast = A + A_1 h + A_2 h^2 + A_3 h^3 + A_4 h^4 + A_5 h^5; \\
T &= A + A_1 h + A_2 h^2 + A_3 h^3 + A_4 h^4 + A_5 h^5; \\
T &= T_B + L_k (h - h_B). \\
T &= T_B = 180.65°\text{K}; \\
T &= T_M = T_{M_B} + L_m (h - h_B).
\end{aligned}\right\}
\tag{IV-12}
```

Density:

1. Altitude region = 0 to 28 000 meters: line 1;
2. Altitude region = 28 000 to 700 000 meters: line 2.

```math
\left.\begin{aligned}
\rho &= \rho_1 \exp(A + A_1 h + A_2 h^2 + A_3 h^3 + A_4 h^4 + A_5 h^5); \\
\rho &= (34.83676) \frac{P}{T}.
\end{aligned}\right\}
\tag{IV-13}
```

\*Virtual temperature is the same as kinetic temperature above the 10 832.1-meter altitude.

> **Doubtful:** The value of $\rho_1$ is not given. For a density without a jump at 28 000 m it has to be about 1.169 kg/m³. The second line of (IV-13) gives kg/m³ if $P$ is in N/cm² and $T$ in °K.

**[p. IV-11, PDF 47]** and **[p. IV-12, PDF 48]**

**Table IV-2. - Derived Coefficients for the 1963 Patrick AFB Atmosphere Model**

| Parameter | Geometric altitude, h, m | $A_0$ | $A_1$ | $A_2$ | $A_3$ | $A_4$ | $A_5$ |
|---|---|---|---|---|---|---|---|
| Pressure | 0 to 10 832.1 | $1.6871582 \times 10^{-2}$ | $-1.1425176 \times 10^{-4}$ | $-1.3612327 \times 10^{-9}$ | $7.3624145 \times 10^{-14}$ | $-1.0800315 \times 10^{-17}$ | $3.3046432 \times 10^{-22}$ |
| Temperature | 0 to 10 832.1 | $299.37265$ | $-7.7176284 \times 10^{-3}$ | $9.4867202 \times 10^{-7}$ | $-1.7136592 \times 10^{-10}$ | $1.1074297 \times 10^{-14}$ | $-2.3294094 \times 10^{-19}$ |
| Density | 0 to 10 832.1 | $1.3302117 \times 10^{-2}$ | $-8.8502064 \times 10^{-5}$ | $-4.2143056 \times 10^{-9}$ | $5.9517557 \times 10^{-13}$ | $-3.9744789 \times 10^{-17}$ | $7.8771273 \times 10^{-22}$ |
| Pressure | 10 832.1 to 17 853.3 | $-7.9910777 \times 10^{-2}$ | $-8.1046438 \times 10^{-5}$ | $-5.5522383 \times 10^{-9}$ | $3.1116969 \times 10^{-13}$ | $-1.6687827 \times 10^{-17}$ | $3.8319351 \times 10^{-22}$ |
| Temperature | 10 832.1 to 17 853.3 | $268.92151$ | $4.3075352 \times 10^{-3}$ | $-8.9159672 \times 10^{-7}$ | $-2.8929791 \times 10^{-11}$ | $5.0724856 \times 10^{-15}$ | $-1.1490372 \times 10^{-19}$ |
| Density | 10 832.1 to 17 853.3 | $0.12667122$ | $-1.3373147 \times 10^{-4}$ | $2.0667371 \times 10^{-9}$ | $2.3396109 \times 10^{-13}$ | $-3.2562503 \times 10^{-17}$ | $7.9035209 \times 10^{-22}$ |
| Pressure | 17 853.3 to 28 000 | $0.98414277$ | $-2.6976917 \times 10^{-4}$ | $8.5227541 \times 10^{-9}$ | $-3.9620263 \times 10^{-13}$ | $1.0146471 \times 10^{-17}$ | $-1.0264318 \times 10^{-22}$ |
| Temperature | 17 853.3 to 28 000 | $370.64557$ | $-3.2858965 \times 10^{-2}$ | $2.0645636 \times 10^{-6}$ | $-4.3283944 \times 10^{-11}$ | $-5.7507242 \times 10^{-17}$ | $8.2924583 \times 10^{-21}$ |
| Density | 17 853.3 to 28 000 | $0.92751266$ | $-1.4349679 \times 10^{-4}$ | $-2.8271736 \times 10^{-9}$ | $4.7480092 \times 10^{-14}$ | $1.8863246 \times 10^{-18}$ | $-4.2702411 \times 10^{-23}$ |
| Pressure | 28 000 to 49 000 | $11.4118495$ | $-4.11497477 \times 10^{-4}$ | $1.33664855 \times 10^{-8}$ | $-3.59518975 \times 10^{-13}$ | $5.10097254 \times 10^{-18}$ | $-2.89055894 \times 10^{-23}$ |
| Temperature | 28 000 to 49 000 | $20.44798$ | $2.07698384 \times 10^{-2}$ | $-8.63038789 \times 10^{-7}$ | $1.66392417 \times 10^{-11}$ | $-9.30076185 \times 10^{-17}$ | $-4.09005108 \times 10^{-22}$ |
| Pressure | 49 000 to 83 004 | $9.99324461$ | $-2.58298177 \times 10^{-4}$ | $3.76139346 \times 10^{-9}$ | $-4.20887236 \times 10^{-14}$ | $1.60182148 \times 10^{-19}$ | $-1.92508927 \times 10^{-25}$ |
| Temperature | 49 000 to 83 004 | $-498.865953$ | $3.92137281 \times 10^{-2}$ | $-4.95180601 \times 10^{-7}$ | $-3.26219854 \times 10^{-12}$ | $9.66650364 \times 10^{-17}$ | $-4.78844279 \times 10^{-22}$ |

> **Note:** The original splits this table into two pages: $A_0$ to $A_2$ on p. IV-11, $A_3$ to $A_5$ on p. IV-12. $A_0$ is the $A$ of (IV-11) to (IV-13). The polynomials meet at the borders of the altitude regions within 0.6 % (checked numerically), so the coefficients are read correctly.

**[p. IV-13, PDF 49]**

**Table IV-3. - 1963 Patrick AFB Molecular Temperature Profile and Gradient Profile**

| $h_B$, km\* | $T_{M_B}$, °K | $L_m$, °K/km (from this altitude to the next) |
|---:|---:|---:|
| 90 | 180.65 | 3.0 |
| 100 | 210.65 | 5.0 |
| 110 | 260.65 | 10.0 |
| 120 | 360.65 | 20.0 |
| 150 | 960.65 | 15.0 |
| 160 | 1 110.65 | 10.0 |
| 170 | 1 210.65 | 7.0 |
| 190 | 1 350.65 | 5.0 |
| 230 | 1 550.65 | 4.0 |
| 300 | 1 830.65 | 3.3 |
| 400 | 2 160.65 | 2.6 |
| 500 | 2 420.65 | 1.7 |
| 600 | 2 590.65 | 1.1 |
| 700 | 2 700.65 | |

\*Altitude range: 90 000 to 700 000 meters.

**[p. IV-14, PDF 50]**

Pressure and density ratios:

Altitude region = 0 to 700 000 meters:

```math
\left.\begin{aligned}
\rho_R &= \frac{\rho}{\rho_o} \\
P_R &= \frac{P}{P_o}.
\end{aligned}\right\}
\tag{IV-14}
```

Velocity of sound:

```math
V_S = (20.046707) (T)^{\frac{1}{2}}.
\tag{IV-15}
```

The atmosphere model-derived coefficients are presented in table IV-2. The molecular temperature gradient is documented in table IV-3 for geometric altitudes from 90 to 700 km.

## Winds

The atmospheric wind velocity components are input in tables using either meteorological or vector notation. If these tables, which are normally functions of oblate altitude, are not input, then the atmosphere is assumed to rotate uniformly with the planet.

The wind velocity components can be input directly in the geographic frame by defining $u_W$, $v_W$, and $w_W$, or by defining the wind speed $(V_W)$, the vertical component $(w_W)$, the wind azimuth $(A_{ZW})$, and the wind azimuth bias $(A_{ZWB})$. The resulting wind velocity components in the G-frame are:

```math
\underline{V}_{WG} = \begin{bmatrix}
V_W(h) \cos(A_{ZW}(h) + A_{ZWB}) \\
V_W(h) \sin(A_{ZW}(h) + A_{ZWB}) \\
w_W(h)
\end{bmatrix}
\tag{IV-16}
```

**[p. IV-15, PDF 51]**

It is clear from the above equation that in order to input vector wind data $A_{ZWB}$ must be input as zero, whereas for meteorologic data the preloaded value of 180° should be used.

The wind velocity in the ECI frame is then given by

```math
\underline{V}_{WI} = [IG]^{-1} \underline{V}_{WG}
\tag{IV-17}
```

Thus, the atmospheric relative velocity vector in the ECI frame is

```math
\underline{V}_{AI} = \underline{V}_I - \underline{\Omega}_p \times \underline{r}_I - \underline{V}_{WI}
\tag{IV-18}
```

and its magnitude is given by

```math
V_A = \sqrt{\underline{V}_{AI} \cdot \underline{V}_{AI}}
\tag{IV-19}
```
