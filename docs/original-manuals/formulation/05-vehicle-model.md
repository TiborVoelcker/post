# V. Vehicle Model

*Formulation manual, p. V-1 to V-24 (PDF p. 52 to 75)*

**[p. V-1, PDF 52]**

The various physical properties of the vehicle are modeled by the user when he selects the pertinent options from the set of vehicle simulation modules. The equations used in these modules are presented below.

## Mass Properties Model

The gross weight of the vehicle at the beginning of each phase is given by

```math
W_G = W_{stg} + W_{pld},
\tag{V-1}
```

where $W_{stg}$ is gross weight without payload and $W_{pld}$ is the payload weight. For phases other than the first, the gross weight can optionally be computed as

```math
W_G^+ = W_G^- - W_{jett} - W_{PR},
\tag{V-2}
```

where $W_G^+$ is the gross weight on the positive side of the current event, $W_G^-$ is the gross weight on the negative side of the current event, $W_{jett}$ is the jettison weight, and $W_{PR}$ is the weight of propellant remaining. These options are obtained automatically, based on user input.

The propellant remaining is given by

```math
W_{PR} = W_{P_i} - W_{PC},
\tag{V-3}
```

where $W_{P_i}$ is the initial weight of propellant and $W_{PC}$ is the amount of propellant consumed. This latter term is given by

```math
W_{PC} = \int \dot{W} dt + W_{C_0}
\tag{V-4}
```

where $\dot{W}$ is the total rate of change of the vehicle's weight.

> **Note:** (V-8) gives a negative $\dot{W}$, so the integral in (V-4) needs the absolute value of $\dot{W}$ for a positive $W_{PC}$.

**[p. V-2, PDF 53]**

At the beginning of each phase, the constant $W_{C_0}$ can be either input or carried across the event as the total amount of weight consumed in the previous phase.

The amount of propellant jettisoned can be computed as:

1. The amount of propellant remaining at the beginning of the current phase,
2. The amount of propellant remaining at some prescribed prior event.

The constant jettison weight is either computed from an input constant value or determined from an input mass-fraction table. When a mass-fraction table is used the jettison weight is given by

```math
W_{jett} = W_{P_i} \left[\frac{1}{\lambda} - 1\right],
\tag{V-5}
```

where $\lambda$ is the mass fraction computed from the table.

## Propulsion Calculations

POST can simulate both rocket and jet engines. The program can simulate up to 15 engines in either mode.

**Rocket engines.-** There are two input options for engine data in the rocket mode. In the first option, tables for vacuum thrust and maximum weight flowrate are input for each engine. In the second option, tables for vacuum thrust are input, along with the vacuum specific impulse for each engine. The vacuum specific impulse is then used to calculate the mass flowrate.

The rocket thrust per engine is given by

```math
T_{R_i} = \eta T_{vac_i} - A_{E_i} p(h),
\tag{V-6}
```

**[p. V-3, PDF 54]**

where $\eta$ is the throttle setting, $T_{vac_i}$ is the vacuum thrust of the $i^{th}$ engine, $A_E$ is the nozzle exit area, and $p(h)$ is the atmospheric pressure. Summing over all engines yields the total rocket thrust

```math
T_R = \sum_{i=1}^{N_{eng}} T_{R_i},
\tag{V-7}
```

where $N_{eng}$ is the number of thrusting engines, and $N_{eng} \leq 15$.

The weight flowrate in the rocket mode is given by

```math
W = \begin{cases}
-\eta \sum\limits_{i=1}^{N_{eng}} \left(\dot{W}^{max}_{p\ \ i}\right) \\[2ex]
-\eta \sum\limits_{i=1}^{N_{eng}} \left(T_{vac} / I_{sp_{vac}}\right)_i
\end{cases}
\tag{V-8}
```

> **Typo:** The left side of (V-8) is $\dot{W}$.

**Jet engines.-** In the jet engine mode the net jet thrust per engine is given by

```math
\left(\frac{T_J}{\delta}\right)_i = f(M, \eta),
\tag{V-9}
```

where

```math
\delta = p(h) / p_{SL}
\tag{V-10}
```

**[p. V-4, PDF 55]**

and $\frac{T_J}{\delta}(M,$ `[gap in the scan]` a monovariant table. The total jet thrust is then given by

> **Doubtful:** The words in the gap cannot be read. They are probably "$\eta)$ is".

```math
T_J = \eta \sum_{i=1}^{N_{eng}} p(h) / (P_{SL}) \ (T_J / \delta_i).
\tag{V-11}
```

The weight flowrate in the jet engine mode is

```math
\dot{W} = -\sum_{i=1}^{N_{eng}} \sqrt{\frac{T(h)}{T_{SL}}} \left(\frac{p(h)}{P_{SL}}\right) \left(\frac{SFC}{\sqrt{\theta}}\right)_i \left(\frac{T_J}{\delta}\right)_i \delta.
\tag{V-12}
```

> **Likely typo:** (V-12) contains the pressure ratio twice, as $p(h)/P_{SL}$ and as $\delta$. With $SFC \cdot T_J$ as the weight flowrate, only one of them belongs there. Here $\theta = T(h)/T_{SL}$.

The thrust vector components for both rocket and jet engines are determined from the thrust magnitude $T_{R_i}$ or $T_{J_i}$ and the thrust incidence angles $i_{p_i}$ and $i_{y_i}$. The thrust accelerations in the body axes are then given by

```math
\underline{A}_{TB} = \sum_{i=1}^{N_{eng}} \eta_i \frac{T_i}{m} \begin{bmatrix}
\cos i_{y_i} \cos i_{p_i} \\
\sin i_{y_i} \\
\cos i_{y_i} \sin i_{p_i}
\end{bmatrix} = \frac{\underline{T}_R}{m}
\tag{V-13}
```

In the above equation $T_i$ denotes the thrust magnitude for the $i^{th}$ engine (either rocket or jet) and $m$ denotes the instantaneous mass of the vehicle. The engine gimbal angles are determined from the static trim equations in the moment balance option or by input if the moment balance option is not used. The engine gimbal angles are illustrated in figure V-1.

> **Doubtful:** (V-6) already contains the throttle setting $\eta$. With $T_i = T_{R_i}$ from (V-6), (V-13) applies it twice.

**[p. V-5, PDF 56]**

> **Figure V-1.- Engine Gimbal Angles:** A rocket with $x_B$ to the nose, $y_B$ and $z_B$ (down), drawn from the engine. The thrust $\underline{T}$ is turned away from $x_B$ by $\delta i_p$ in the pitch plane (drawn upward, toward $-z_B$) and by $\delta i_y$ in yaw.

> **Doubtful:** With (V-13), a positive $i_p$ gives a thrust component in the direction of $+z_B$, but figure V-1 draws it toward $-z_B$.

Note that thrust misalignments can be simulated by inputting the engine gimbal angles and using the standard three-degree-of-freedom option.

## Aerodynamic Calculations

The aerodynamic force coefficients can be expressed in terms of the lift, drag, and side-force coefficients $C_L$, $C_D$, and $C_Y$ (fig. V-2), where $C_L$ and $C_D$ are directed normal to, and along the velocity projection in the $x_B$-$z_B$ plane. Note that $C_Y$ produces a side-force, $F_{A_{YB}}$, acting in the direction of $y_B$.

Lift and drag force coefficients are transformed to axial and normal force coefficients as follows:

```math
\begin{bmatrix} C_A \\ C_N \end{bmatrix} = \begin{bmatrix} \cos\alpha & -\sin\alpha \\ \sin\alpha & \cos\alpha \end{bmatrix} \begin{bmatrix} C_D \\ C_L \end{bmatrix}
\tag{V-14}
```

where $\alpha$ is the angle-of-attack.

**[p. V-6, PDF 57]**

> **Figure V-2.- Aerodynamic Angles:** A winged vehicle above the horizontal plane with $x_B$, $z_B$, the velocity $\underline{V}_A$ and the angles $\alpha$, $\beta$ and $\sigma$. Arrows show the directions of the coefficients: $C_A$ backward along $-x_B$, $C_N$ upward along $-z_B$, $C_D$ and $C_L$ along and normal to the velocity, $C_Y$ along $y_B$.

The aerodynamic coefficients can also be expressed in terms of the axial force, normal force, and side force, $C_A$, $C_N$, and $C_Y$, respectively. Here $C_A$ and $C_N$ produce forces that act in the $-x_B$ and $-z_B$ directions, and $C_Y$ produces a force acting along $y_B$.

Each aerodynamic coefficient is computed by interpolating the values in the table. In general, eight tables are allocated to each coefficient. These tables can be monovariant, bivariant, or trivariant, and seven tables per coefficient can have arbitrary hollerith mnemonic multipliers. This generality enables all standard forms of aerodynamic data to be directly input into the program.

**[p. V-7, PDF 58]**

The aerodynamic force coefficients are given by:

```math
\left.\begin{aligned}
C_D &= C_{D_0} + C_D M_{C_D} + C_{D_{\delta p}} M_{C_{D_{\delta p}}} + C_{D_{\delta y}} M_{C_{D_{\delta y}}} \\
C_L &= C_{L_0} + C_{L_0} M_{C_{L_0}} + C_{L_{\delta p}} M_{C_{L_{\delta p}}} \\
C_A &= C_{A_0} + C_A M_{C_A} + C_{A_{\delta p}} M_{C_{A_{\delta p}}} + C_{A_{\delta y}} M_{C_{A_{\delta y}}} \\
C_N &= C_{N_0} + C_N M_{C_N} + C_{N_{\delta p}} M_{C_{N_{\delta p}}} \\
C_Y &= C_{Y_0} + C_Y M_{C_Y} + C_{Y_{\delta y}} M_{C_{y_{\delta y}}};
\end{aligned}\right\}
\tag{V-15}
```

the aerodynamic moment coefficients are given by:

```math
\left.\begin{aligned}
C_M &= C_{M_0} + C_M M_{C_M} + C_{M_{\delta p}} M_{C_{M_{\delta p}}} \\
C_n &= C_{n_0} + C_n M_{C_M} + C_{n_{\delta y}} M_{C_{n_{\delta y}}}.
\end{aligned}\right\}
\tag{V-16}
```

> **Likely typo:** By analogy with the other coefficients, the second term of $C_L$ is $C_L M_{C_L}$ and the second term of $C_n$ is $C_n M_{C_n}$.

In the above expressions, $C_{D_0}$, $C_D$, $C_{D_{\delta p}}$, $C_{D_{\delta y}}$, etc, denote the tables, and $M_{C_{D_0}}$, $M_{C_D}$, $M_{C_{D_{\delta p}}}$, $M_{C_{D_{\delta y}}}$, etc, denote the mnemonic table multipliers. Typical table arguments and multipliers would be $\alpha$, $\beta$, $M$, $R_N$, $\delta p$, and $\delta y$.

The Mach number and dynamic pressure are given by:

```math
\left.\begin{aligned}
M &= \frac{V_A}{C_S} \\
q &= \frac{1}{2} \rho V_A^2,
\end{aligned}\right\}
\tag{V-17}
```

where $\rho$ is the atmospheric density, $V_A$ is the velocity of the vehicle with respect to the atmosphere, and $C_S$ is the speed of sound. These atmospheric parameters are determined from the atmospheric models as a function of the altitude $h$ above the oblate spheroid; i.e.,

**[p. V-8, PDF 59]**

```math
\left.\begin{aligned}
\rho &= \rho(h) \\
C_S &= C_S(h) \\
p &= p(h) \\
T &= T(h).
\end{aligned}\right\}
\tag{V-18}
```

The angle of attack in pitch ($\alpha$) and the angle of sideslip ($\beta$) required to determine the aerodynamic coefficients are calculated as follows:

```math
\left.\begin{aligned}
\alpha &= \tan^{-1}\left[\frac{\sin\alpha}{\cos\alpha}\right] \\
\beta &= \tan^{-1}\left[\frac{\sin\beta}{\cos\beta}\right], \\
\sin\alpha &= \frac{w_B}{\sqrt{u_B^2 + w_B^2}} \\
\cos\alpha &= \frac{u_B}{\sqrt{u_B^2 + w_B^2}} \\
\sin\beta &= \frac{v_B}{V_A} \\
\cos\beta &= \frac{\sqrt{u_B^2 + w_B^2}}{V_A}
\end{aligned}\right\}
\tag{V-19}
```

The total angle of attack is

```math
\alpha_T = \cos\left(V_{AB_x} / V_A\right).
\tag{V-20}
```

> **Typo:** "cos" in (V-20) is $\cos^{-1}$.

The aerodynamic forces in the body frame are

```math
\underline{F}_{AB} = q\,S \begin{bmatrix} -C_A \\ C_Y \\ -C_N \end{bmatrix},
\tag{V-21}
```

where $q$ is the dynamic pressure and $S$ is the reference area.

**[p. V-9, PDF 60]**

The resulting accelerations in the body system are then obtained from

```math
\underline{A}_{AB} = \frac{1}{m} \underline{F}_{AB}.
\tag{V-22}
```

## Aeroheating Calculations

POST provides for a wide variety of aeroheating calculations. Some of these options are specific in nature and apply only to particular vehicles, whereas others are quite general. The general heat rate option is based on trivariant table interpolation and provides complete flexibility with regards to vehicle shape and heat-transfer methodology. The various heat rate equations are described below.

**[p. V-10, PDF 61]**

**Heat rate equations.-**

1) **Chapman's equations.** In this calculation the heat rate is given by

```math
\dot{Q} = \frac{17\,600}{\sqrt{R_N}} \left(\frac{\rho}{\rho_{SL}}\right)^{\frac{1}{2}} \left(\frac{V_R}{V_C}\right)^{3.15}
\tag{V-23}
```

where $R_N$ is the nose radius, $\rho$ is the atmospheric density, and $V_C$ is the reference circular orbital velocity.

2) **General table lookup.** This heat rate is given by

```math
\dot{Q} = Q_t(x_1, x_2, x_3),
\tag{V-24}
```

where $x_1$, $x_2$, and $x_3$ can be any internally computed variables. For example, the values that would normally be selected are $x_1 = \alpha$, $x_2 = h$, and $x_3 = V_R$.

3) **Modified Chapman's equation.** Here the heat rate is given by

```math
\dot{Q} = Q_t(x_1, x_2, x_3) Q_c,
\tag{V-25}
```

where $Q_t$ is an arbitary table and $\dot{Q}_c$ is the standard Chapman's equation.

4) **Turbulent-flow heat rate.** The turbulent-flow heat rate is given by

```math
\dot{Q} = Q_t(x_1, x_2, x_3) \left[1500 \left(\frac{\rho}{\rho_{SL}}\right)^{0.8} \left(\frac{V_A}{10^4}\right)^{3.18}\right].
\tag{V-26}
```

5) **Maximum centerline heating.** The equations for this method are given below in sequence.

a) Altitude-velocity correction:

```math
\left.\begin{aligned}
\Delta h = 10^5 &\left[1.06112 - 6.16586\, V_A/10^4\right] \\
&\left. +\, 51.12090 (V_A/10^4)^4 - 20.66258 (V_A/10^4)^5 \right] \\
&+ 22.52598 (V_A/10^4)^2 - 48.28080 (V_A/10^4)^3 \\
h_{ref} = h\, + &\,\Delta h.
\end{aligned}\right\}
\tag{V-27}
```

> **Doubtful:** The second digit of 51.12090 is damaged and could also be another one. With 51, $\Delta h$ becomes zero at a velocity of 7850 m/s, which makes sense for a correction to a reference velocity; with 52 it does not become zero there.

> **Likely typo:** The lines and brackets of (V-27) are mixed up. All terms are one polynomial of fifth degree in $V_A/10^4$, multiplied by $10^5$:
>
> ```math
> \Delta h = 10^5 \left[1.06112 - 6.16586 \tfrac{V_A}{10^4} + 22.52598 \left(\tfrac{V_A}{10^4}\right)^2 - 48.28080 \left(\tfrac{V_A}{10^4}\right)^3 + 51.12090 \left(\tfrac{V_A}{10^4}\right)^4 - 20.66258 \left(\tfrac{V_A}{10^4}\right)^5\right]
> ```

**[p. V-11, PDF 62]**

b) Maximum centerline heat rate at reference conditions:

- if $h_{ref} \geq 103600$ m: the first equation;
- if $h_{ref} \leq 103600$ m: the second equation.

```math
\left.\begin{aligned}
\dot{q}_{ref} = 10^2 \big[&277.93332 + 134.55760\, h_{ref}/10^5 - 807.75941 (h_{ref}/10^5)^2 \\
&+ 2.90536 (h_{ref}/10^5)^3 + 722.36896 (h_{ref}/10^5)^4 - 311.40176 (h_{ref}/10^5)^5\big]; \\
\dot{q}_{ref} = 10^4 \big[&7115.39692 - 34\,881.13588\, h_{ref}/10^5 + 69\,844.23141 (h_{ref}/10^5)^2 \\
&- 71\,534.98453 (h_{ref}/10^5)^3 + 37\,506.13054 (h_{ref}/10^5)^4 - \\
&- 8048.55112 (h_{ref}/10^5)^5\big].
\end{aligned}\right\}
\tag{V-28}
```

> **Note:** The second minus sign at the line break of the second equation is only a repetition. At 103 600 m the two equations give 1411 and 1467.

c) Angle of attack correction:

```math
\dot{q}_{max,\alpha} / \dot{q}_{max,\alpha=50°} = [\ln(x)]^2,
```

where

```math
\begin{aligned}
x = 10^2 [&0.01136 + 0.01343\, \alpha/10^2 + 1.42672 (\alpha/10^2)^4 - 0.75623 \\
&(\alpha/10^2)^5] + 0.30535 (\alpha/10^2)^2 - 1.06269 (\alpha/10^2)^3.
\end{aligned}
\tag{V-29}
```

> **Likely typo:** The closing bracket belongs at the end of (V-29), after the term with $(\alpha/10^2)^3$. Then $\alpha = 50°$ gives $[\ln(x)]^2 = 0.995$, close to the value 1 that it must have by definition. This also supports the reading 0.01136, whose fourth decimal is damaged in the scan.

d) Maximum centerline heat rate:

```math
\dot{q}_{max} = (\dot{q}_{max,\alpha}) / (\dot{q}_{max,\alpha=50°}) \ (\dot{q}_{ref}).
\tag{V-30}
```

In addition to the heat rate calculations, the program also provides the capability to calculate other aeroheating indicators that can be used for trajectory shaping purposes.

**Aerodynamic heating indicators.-** The heating rate for zero total angle of attack $\alpha_T$ is

```math
\dot{Q} = q V_A.
\tag{V-31}
```

**[p. V-12, PDF 63]**

The aerodynamic heating indicator for zero total angle of attack is

```math
Q = \int_0^t \dot{Q}\, dt.
\tag{V-32}
```

The heating indicator for non-zero angles of attack is given by

```math
Q' = \int_0^t f(\alpha', M)\, \dot{Q}\, dt,
\tag{V-33}
```

where

```math
\begin{aligned}
f(\alpha', M) &= \left(1 + \frac{7}{5} M^2 \sin^2\alpha'\right)^{5/7} K, \\
K &= \left\{1 + \frac{5}{M^2} \left[1 - \left(1 + \frac{7}{5} M^2 \sin^2\alpha'\right)^{2/7}\right]\right\}^{\frac{1}{2}}
\end{aligned}
```

and

```math
\left.\begin{aligned}
&\left.\begin{aligned} \alpha' &= \alpha \\ Q_T' &= Q' \end{aligned}\right\} \text{for } \alpha < 0° \\
&\left.\begin{aligned} \alpha' &= \alpha \\ Q_B' &= Q' \end{aligned}\right\} \text{for } \alpha > 0° \\
&\left.\begin{aligned} \alpha' &= \beta \\ Q_L' &= Q' \end{aligned}\right\} \text{for } \beta < 0° \\
&\left.\begin{aligned} \alpha' &= \beta \\ Q_R' &= Q' \end{aligned}\right\} \text{for } \beta > 0°.
\end{aligned}\right\}
\tag{V-34}
```

> **Note:** In (V-33) and (V-34) the prime is part of the name, not a transpose. T, B, L and R presumably stand for top, bottom, left and right.

**[p. V-13, PDF 64]**

The heating indicator for laminar flow is calculated as

```math
Q_{lam} = \int_0^t 17\,600\, K_{\alpha_T} \left(\frac{\rho}{\rho_0}\right)^{\frac{1}{2}} \left(\frac{V_A}{26\,000}\right)^{3.15} dt,
\tag{V-35}
```

where

```math
K_{\alpha_T} = f(\alpha_T).
\tag{V-36}
```

The heating indicator for turbulent flow is calculated as

```math
Q_{turb} = \int 1500\, K_{\alpha_T} \left(\frac{\rho}{\rho_0}\right)^{0.8} \left(\frac{V_A}{10\,000}\right)^{3.18} dt
\tag{V-37}
```

**Ten-Panel Vehicle Heating Model.-** Special aeroheating calculations are available for a ten-panel vehicle model. The heating ratios are referenced to the heat rate calculation. The total heat for each panel is given by

```math
Q_i = H_{R_i} Q,
\tag{V-38}
```

where $Q$ is the total heat and $H_{R_i}$ is the heat ratio for panel i. The weight for each panel is the product of the weight per unit area and the area of the panel. The total weight is the sum of the individual weights for each panel:

```math
W_P = \sum_{i=1}^{10} W_{uA_i} A_i
\tag{V-39}
```

where $W_{uA_i}$ is the weight per unit area and $A_i$ is the area of the $i^{th}$ panel.

**[p. V-14, PDF 65]**

## Steering Model

The steering options control the attitude of the vehicle during the trajectory simulation. The general types of steering options available are:

1. Body rates:
2. Aerodynamic angles;
3. Inertial Euler angles;
4. Relative Euler angles.

The body rates are generally used to simulate strapdown-type systems and are computed from user-specified rate polynominals. The aerodynamic angles are generally used for reentry problems, and the inertial and relative Euler angles are usually used to simulate vehicles that employ inertial or local horizontal reference systems. All of these angles can be computed from: (1) polynominals; (2) tables; (3) piecewise linear functions; or (4) closed-loop linear feedback systems.

The functional relationship used to compute the steering commands suggest two natural steering classifications:

1. Rate steering;
2. Angular steering.

These classifications provide an efficient outline for presenting the equations used to compute the steering commands.

**Rate steering.-** Rate steering uses the body rates, in conjunction with the quaternion equations, to determine the attitude of the vehicle. When using this option the user must specify:

1. The initial attitude of the vehicle;
2. The polynominal option used to compute the body rates.

The initial attitude is used internally to initialize the quaternion rate equation

```math
\underline{\dot{e}} = \frac{1}{2} [E] \underline{\omega}
\tag{V-40}
```

**[p. V-15, PDF 66]**

where

```math
\begin{aligned}
\underline{e} &= (e_0, e_1, e_2, e_3), \\
\underline{\omega} &= (\omega_x, \omega_y, \omega_z), \\
[E] &= \begin{bmatrix}
-e_1 & e_2 & e_3 \\
e_0 & e_2 & -e_3 \\
e_0 & -e_1 & e_3 \\
e_0 & e_1 & -e_2
\end{bmatrix}
\end{aligned}
\tag{V-41}
```

> **Typo:** This is the same wrong matrix as in (III-3). See the correct one [there](03-coordinate-systems.md#transformations).

> **Figure V-3.- Body Rates:** A vehicle with $x_B$, $y_B$, $z_B$ and the body rates $\omega_x$, $\omega_y$, $\omega_z$ as positive rotations about these axes.

There are two options available for initializing the quaternion elements: (1) inertial Euler angles, and (2) aerodynamic angles. When inertial Euler angles are input the initial quaternion vector is given by

```math
\underline{e}_0 = \underline{e}(\phi_I) * \underline{e}(\psi_I) * \underline{e}(\theta_I)
\tag{V-42}
```

where the asterisk denotes quaternion multiplication and where

```math
\begin{aligned}
\underline{e}(\phi_I) &= \cos(0.5\,\phi_I) + \sin(0.5\,\phi_I)\, i \\
\underline{e}(\psi_I) &= \cos(0.5\,\psi_I) + \sin(0.5\,\psi_I)\, k \\
\underline{e}(\theta_I) &= \cos(0.5\,\theta_I) + \sin(0.5\,\theta_I)\, j.
\end{aligned}
\tag{V-43}
```

> **Note:** (V-42) with (III-4) gives exactly the matrix (III-5) (checked numerically).

**[p. V-16, PDF 67]**

When aerodynamic angles are input, then the initial quaternion vector is given by

```math
\begin{aligned}
\underline{e}_0 = \ &\underline{e}(A_{ZL}) * \underline{e}(90) * \underline{e}(\phi_L) * \underline{e}(-\theta_L) * \underline{e}(\theta_I) * \underline{e}(-\phi_c) * \underline{e}(-90) * \\
&\underline{e}(\lambda_A) * \underline{e}(\gamma_A) * \underline{e}(\phi) * \underline{e}(-\beta) * \underline{e}(\alpha),
\end{aligned}
\tag{V-44}
```

where

```math
\left.\begin{aligned}
\underline{e}(A_{ZL}) &= \cos(0.5\,A_{ZL}) - \sin(0.5\,A_{ZL})\, k \\
\underline{e}(90) &= \cos(45) + \sin(45)\, j \\
\underline{e}(\phi_L) &= \cos(0.5\,\phi_L) + \sin(0.5\,\phi_L)\, j \\
\underline{e}(-\theta_L) &= \cos(0.5\,\theta_L) - \sin(0.5\,\theta_L)\, k \\
\underline{e}(\theta_I) &= \cos(0.5\,\theta_I) + \sin(0.5\,\theta_I)\, k \\
\underline{e}(\phi_c) &= \cos(0.5\,\phi_c) - \sin(0.5\,\phi_c)\, j \\
\underline{e}(\sigma) &= \cos(0.5\sigma) + (\sin 0.5\sigma)\, i \\
\underline{e}(-\beta) &= \cos(0.5\beta) - (\sin 0.5\beta)\, k \\
\underline{e}(\alpha) &= \cos(0.5\alpha) + (\sin 0.5\alpha)\, j.
\end{aligned}\right\}
\tag{V-45}
```

> **Likely typo:** $\underline{e}(\phi)$ in (V-44) is $\underline{e}(\sigma)$, and $\underline{e}(\phi_c)$ in (V-45) is $\underline{e}(-\phi_c)$. (V-45) does not list $\underline{e}(-90) = \cos(45) - \sin(45) j$, $\underline{e}(\lambda_A) = \cos(0.5 \lambda_A) + \sin(0.5 \lambda_A) k$ and $\underline{e}(\gamma_A) = \cos(0.5 \gamma_A) + \sin(0.5 \gamma_A) j$.

> **Doubtful:** (V-44) does not fit the L-frame of (III-2), whose $x_L$ axis points up. The product that gives $[LB] = [AB][GA][IG][IL]^{-1}$ (checked numerically) has an additional $\underline{e}(-90)$ in front. The same result comes from replacing $\underline{e}(A_{ZL}) * \underline{e}(90)$ by $\cos(0.5 A_{ZL}) + \sin(0.5 A_{ZL}) i$.

The user must also select the option for computing the body rates. These options are combinations of the basic rate polynominals shown at the top of next page:

**[p. V-17, PDF 68]**

```math
\left.\begin{aligned}
\omega_x &= \sum_{i=0}^{2} a_i x^i \\
\omega_y &= \sum_{i=0}^{2} b_i y^i \\
\omega_z &= \sum_{k=0}^{2} c_i z^i \\
\dot{\alpha} &= \sum_{i=0}^{2} a_i x^i \\
\dot{\beta} &= \sum_{i=0}^{2} b_i y^i \\
\dot{\sigma} &= \sum_{i=0}^{2} c_i z^i,
\end{aligned}\right\}
\tag{V-46}
```

where $a_i$, $b_i$, and $c_i$ are the polynomial coefficients, and $x$, $y$, and $z$ are the polynomial arguments.

> **Typo:** The summation index "k" of $\omega_z$ is i.

The available combinations of these basic rate polynomials are:

1) Input the coefficients and the arguments of $\omega_x$, $\omega_y$, $\omega_z$;

2) Input the coefficients and the arguments of $\alpha$, $\beta$, $\sigma$, and calculate $\omega_x$, $\omega_y$, and $\omega_z$ via

**[p. V-18, PDF 69]**

```math
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix} = \begin{bmatrix}
a_1 + d_1 \sigma + (\sin\alpha)\, \dot{\beta} \\
a_2 + d_2 \sigma + \dot{\alpha} \\
a_3 + d_3 \sigma - (\cos\alpha)\, \dot{\beta}
\end{bmatrix};
\tag{V-47}
```

3) Input the coefficients of the $\dot{\sigma}$, $\omega_y$, and $\omega_z$ polynomials and calculate $\omega_x$ via

```math
\omega_x = a_1 + d_1 \dot{\sigma} + \tan\alpha \left(a_3 + d_3 \dot{\sigma} - \omega_z\right);
\tag{V-48}
```

4) Input the coefficients of the $\omega_x$, $\dot{\alpha}$, and $\omega_z$ polynomials and calculate $\omega_y$ via

```math
\omega_y = a_2 + \dot{\alpha} + d_2 \left[\frac{\omega_z - a_1 + (\omega_z - a_3) \tan\alpha}{d_1 + d_3 \tan\alpha}\right];
\tag{V-49}
```

5) Input the coefficients of the $\omega_x$, $\omega_y$, and $\dot{\beta}$ polynomials and calculate $\omega_z$ via

```math
\omega_z = a_3 - (\cos\alpha)\, \dot{\beta} + \frac{d_3}{d_1} \left[\omega_x - a_1 - (\sin\alpha)\, \dot{\beta}\right];
\tag{V-50}
```

6) Input the coefficients of the $\dot{\sigma}$, $\dot{\alpha}$, and $\omega_z$ polynomials and calculate $\omega_x$ and $\omega_y$ via

```math
\begin{aligned}
\omega_x &= a_1 + d_1 \dot{\sigma} + \tan\alpha \left(a_3 + d_3 \dot{\sigma} - \omega_z\right) \\
\omega_z &= a_2 + d_2 \dot{\sigma} + \dot{\alpha};
\end{aligned}
\tag{V-51}
```

7) Input the coefficients of the $\omega_x$, $\alpha$, and $\dot{\beta}$ polynomials and calculate $\omega_y$ and $\omega_z$ via

**[p. V-19, PDF 70]**

```math
\left.\begin{aligned}
\omega_y &= a_2 + \dot{\alpha} + \frac{d_2}{d_1} \left(\omega_x - a_1 - (\sin\alpha)\, \beta\right) \\
\omega_z &= a_3 - \cos\alpha\, \dot{\beta} + \frac{d_3}{d_1} \left(\omega_x - a_1 (\sin\alpha)\, \dot{\beta}\right);
\end{aligned}\right\}
\tag{V-52}
```

8) Input the coefficients of the $\dot{\sigma}$, $\omega_y$, and $\dot{\beta}$ polynomials and calculate $\omega_x$ and $\omega_z$ via

```math
\left.\begin{aligned}
\omega_x &= a_1 + d_1 \dot{\sigma} + (\sin\alpha)\, \dot{\beta} \\
\omega_x &= a_3 + d_3 \dot{\sigma} - (\cos\alpha)\, \dot{\beta};
\end{aligned}\right\}
\tag{V-53}
```

9) Input the coefficients of the $\dot{\psi}_R$, $\theta_R$, $\phi_R$ polynomials and and calculate $\omega_x$, $\omega_y$, and $\omega_z$ via

```math
\begin{bmatrix} \omega_x \\ \omega_y \\ \omega_z \end{bmatrix} = \underline{a} + \begin{bmatrix}
\dot{\phi}_R - \sin\theta_R\, \dot{\psi}_R \\
\cos\phi_R\, \dot{\theta}_R + \sin\phi_R \cos\theta_R\, \dot{\psi}_R \\
\cos\phi_R \cos\theta_R\, \dot{\psi}_R - \sin\phi_R\, \dot{\theta}_R
\end{bmatrix}
\tag{V-54}
```

where

```math
\underline{a} = [GB] \begin{bmatrix}
\dfrac{v}{r} \\[1.5ex]
\dfrac{-u}{r} \\[1.5ex]
\dfrac{-v}{r} \tan\phi_c
\end{bmatrix}
\tag{V-55}
```

> **Typo:** The equations (V-47) to (V-55) were checked numerically with the derivatives of the rotation matrices of chapter III. They are correct with these changes:
>
> - (V-47): $\sigma$ is $\dot{\sigma}$ in all three rows. Items 2, 7 and 9 also miss dots: the inputs are $\dot{\alpha}$, $\dot{\beta}$, $\dot{\sigma}$ (2), $\dot{\alpha}$ (7) and $\dot{\theta}_R$, $\dot{\phi}_R$ (9).
> - (V-49): the numerator begins with $\omega_x - a_1$.
> - (V-51): the second line is $\omega_y$.
> - (V-52): the first line has $\dot{\beta}$ at the end; the second line has $\omega_x - a_1 - (\sin\alpha) \dot{\beta}$ in the parentheses.
> - (V-53): the second line is $\omega_z$.

**[p. V-20, PDF 71]**

The variables used in these equations are:

```math
\begin{bmatrix} u \\ v \\ w \end{bmatrix} = [IG]\, \underline{V}_I,
\tag{V-56}
```

```math
\begin{bmatrix} u_A \\ v_A \\ w_A \end{bmatrix} = [IG]\, \underline{V}_{AI},
\tag{V-57}
```

```math
\begin{bmatrix} a_1 \\ a_2 \\ a_3 \end{bmatrix} = [GB] \begin{bmatrix}
\dfrac{v}{r_I} - \dot{\gamma}_A \sin\lambda_A \\[1.5ex]
\dfrac{-u}{r_I} + \dot{\gamma}_A \cos\lambda_A \\[1.5ex]
\dfrac{-v \tan\phi_c}{r_I} + \dot{\lambda}_A
\end{bmatrix}
\tag{V-58}
```

```math
\begin{bmatrix} d_1 \\ d_2 \\ d_3 \end{bmatrix} = [GB] \begin{bmatrix}
\cos\lambda_A \cos\gamma_A \\
\sin\lambda_A \cos\gamma_A \\
-\sin\gamma_A
\end{bmatrix}
\tag{V-59}
```

where

```math
\begin{aligned}
\dot{\lambda}_A &= \frac{u_A \dot{v}_A - v_A \dot{u}_A}{u_A^2 + v_A^2} \\
\dot{\gamma}_A &= \frac{-V_A \dot{w}_A + w_A V_A}{V_A \sqrt{V_A^2 - w_A^2}}
\end{aligned}
\tag{V-60}
```

> **Typo:** The second term of the numerator of $\dot{\gamma}_A$ is $w_A \dot{V}_A$ (derivative of $\sin\gamma_A = -w_A / V_A$).

**[p. V-21, PDF 72]**

and

```math
\left.\begin{aligned}
\dot{u}_A &= \dot{u} + \frac{du_w}{dh} \dot{h} \\
\dot{v}_A &= \dot{v} - \Omega_p \left(\dot{r} \cos\phi_c + r\, \phi_c \sin\phi_c\right) + \frac{dv_w}{dh} \dot{h} \\
\dot{w}_A &= w + \frac{dw_w}{dh} \dot{h} \\
\dot{V}_A &= \frac{1}{V_A} \left[u_A \dot{u}_A + v_A \dot{v}_A + w_A \dot{w}_A\right] \\
\dot{h} &= -w - \frac{dR_s}{d\phi_c} \dot{\phi}_c \\
\frac{dR_s}{d\phi_c} &= \frac{-R_s^3}{R_E^2} \left[\left(\frac{R_E}{R_p}\right)^2 - 1\right] \sin\phi_c \cos\phi_c
\end{aligned}\right\}
\tag{V-61}
```

> **Likely typo:** Compared with the derivative of (IV-18), (V-61) has these differences: $\dot{v}_A$ needs $\dot{r} \cos\phi_c - r \dot{\phi}_c \sin\phi_c$ in the parentheses, $\dot{w}_A$ begins with $\dot{w}$, and the three wind terms are subtracted there, not added.

**Angular steering.-** Angular steering uses four different functional relationships to determine the attitude of the vehicle. These functional steering equations are:

1. Cubic polynomials;
2. Tables;
3. Piecewise linear equations;
4. Closed-loop linear feedback systems.

Each of these steering techniques is available for all of the steering angles; i.e., aerodynamic angles, inertial Euler angles, and relative Euler angles. There is also a separate channel steering capability. This option enables the user to specify different functional relationships in each triplet of steering angles. This means, for example, that the angle of attack could be computed from a polynomial, the bank angle from a table, and the sideslip angle by yet another method. However, this option does not allow the user to mix the steering triplets (i.e., mix the aerodynamic angles with the Euler angles).

**[p. V-22, PDF 73]**

In the following discussion, it is convenient to let $\theta$ denote an arbitrary steering angle. The steering equations described in terms of this variable then apply to all of the steering angles.

Polynomial steering: Under this option the steering angles are computed from a cubic polynomial

```math
\theta(y) = \sum_{i=0}^{3} c_i y^i,
\tag{V-62}
```

where the user selects the coefficient $c_i$ and the independent variable $y$. The highest-order coefficient that is input determines the degree of the polynomial. The argument can be selected as any internally computed variable; e.g., time, velocity, altitude, etc. The constant term of the polynomial, $c_0$, can be either input at the beginning of each phase or carried across as the value of the angle at the end of the previous phase. The polynomial coefficients are generally used as the independent variables for targeting/optimization.

Table steering: Under this option the steering angles are computed via table interpolation, which is denoted by

```math
\theta(\underline{y}) = \theta_m T^n[\underline{f}(\underline{y})].
\tag{V-63}
```

The user initially inputs the table multiplier $\theta_m$, the order or interpolation $n$, and the table data $(\underline{y}, \underline{f}(\underline{y}))$. The table multiplier or the dependent table values can be used as independent variables for targeting or optimization. The order of interpolation can either be linear or cubic. The tables can be monovariant, bivariant, or trivariant functions of the table arguments.

**[p. V-23, PDF 74]**

Piecewise linear steering: Under this option the steering angles are computed from a general piecewise linear function of the form

```math
\theta(y) = c_1 + \left[\frac{c_2 - c_1}{y_2 - y_1}\right] (y - y_1),
\tag{V-64}
```

where $c_1$ is equal to $\theta$ at the beginning of the current phase, $c_2$ is the desired value of $\theta$ at a designated later event, $y$ is equal to the value of the designated event criterion at the beginning of the current phase, $y_2$ is the desired value of the designated event criterion at the designated event, and $y$ is the current value of the designated event criterion.

> **Typo:** The first "$y$" in this list (the value at the beginning of the phase) is $y_1$.

This option is simular to the polynomial option except that the values of $\theta$ are specified directly rather than as $\theta_0$, $\dot{\theta}$, $\ddot{\theta}$ and $\dddot{\theta}$. Clearly, $\theta$ is linear in time if $y = t$; otherwise $\theta$ is only linear in $y$. When the desired values of the steering angles are used as independent variables, the problem of cascaded steering effects is avoided and the targeting/optimization algorithm generally converges faster. This option also automatically computes the steering angle rates required to change the attitude to the desired value at the designated event, which reduces the problems related to guessing accurate initial pitch rates.

Linear feedback steering: Under this option the steering angles are computed from the linear error-error rate feedback control law

```math
\theta = c_1 + K_D (F_a - F_d) + K_R (F_a' - F_d'),
\tag{V-65}
```

where $c_1$ is a nominal steering angle profile, $K_D$ is the displacement error gain, $K_R$ is the rate gain, $F_a - F_d$ is the error in the steering function F, and $F_a' - D_d'$ is the derivative of the steering function error.

> **Typo:** "$D_d'$" is $F_d'$. The prime is a derivative here.

This option is, of course, the classic path control law, and enables the user to steer to a wide variety of trajectory profiles, such as velocity vs altitude profile, acceleration vs altitude profile, etc. This option is particularly useful for reentry trajectory shaping.

**[p. V-24, PDF 75]**

Generalized Acceleration Steering. - Under this option the steering angles are computed by solving a set of user specified equations. The dependent and independent variables in these equations must be selected from the dictionary of variables already computed in POST. The only restriction is that these equations must be explicityly a function of some derivative computed in the inner loop of the program. As a consequence, this option cannot be used to solve equations that are functions of integrals of the equations of motion. For example, this option cannot be used to maintain constant altitude by zeroing $\dot{h}$. This is because the time derivative of altitude is computed from velocity, and velocity is computed from the integral of acceleration. The linear feedback model should be used to solve problems involving integrals of the equations of motion.

In more precise terms, the steering variables are determined from the iterative solution of the problem:

For each instant of time, determine the values of the steering variables, $\underline{\theta}$, that satisfy the steering equations,

```math
\underline{e}(\underline{\theta}) = \underline{y}(\underline{\theta}) - \underline{y}_d = \underline{0},
\tag{V-66}
```

where $\underline{y}$ is a n-component vector of dependent variables, $\underline{y}_d$ is the desired value of these variables and $\underline{e}$ the error in dependent variables.

Typical applications of this option are given as

1) Control normal acceleration to 1g and axial acceleration to 3g by calculating the angle of attack and throttle setting that solves the equations

```math
\begin{aligned}
A_{xB}(\alpha, \eta) - 96.6 &= 0 \\
A_{zB}(\alpha, \eta) - 32.2 &= 0
\end{aligned}
\tag{V-67}
```

2) Obtain level unaccelerated flight by solving the equations

```math
\begin{aligned}
\dot{V}_A(\alpha, \eta) &= 0 \\
\dot{\gamma}_A(\alpha, \eta) &= 0.
\end{aligned}
\tag{V-68}
```

Level unaccelerated flight is implicitly acieved in example 2 because $\dot{V}_A = 0$ implies constant velocity, and $\dot{\gamma}_A = 0$ implies constant altitude (that is, if $\gamma_A = 0$ when this option is initiated).
