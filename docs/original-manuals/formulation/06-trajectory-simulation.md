# VI. Trajectory Simulation

*Formulation manual, p. VI-1 to VI-21 (PDF p. 76 to 96)*

**[p. VI-1, PDF 76]**

The following sections present the equations used in the trajectory simulation subroutines. These equations summarize the principal computations performed by the program, and motivate many of the program input procedures.

## Events/Phases

Simulation data are input according to phase, where the phases are defined by a user-specified sequence of events. The simulation equations are then solved sequentially by phase. Therefore, the user is required to input a sequence of trajectory segments that define the problem being simulated from beginning to end. These trajectory segments, or phases, are defined by two events--a beginning event and an ending event. An event is an interruption of the trajectory simulation that occurs when a user-specified variable reaches a user-specified value. An event must be created whenever the user wishes to change any input data for the problem or to cause any change in the method of simulating the problem. For example, the sequence of events for a typical ascent problem could result in a simulation setup similar to that shown in figure VI-1.

> **Figure VI-1.- Event Sequence Setup:** An ascent trajectory from the launch pad (event 1) to orbit injection (event 9). The events are marked along the curve; the segment between events 2 and 3 is labeled "Phase 2". The events are:
>
> | Event | Description |
> |---|---|
> | 1 | Liftoff |
> | 2 | Initiate pitch rate 1 at 20 sec |
> | 3 | Initiate pitch rate 2 at 30 sec |
> | 4 | Initiate pitch rate 3 at 60 sec |
> | 5 | Initiate angle of attack control at 75 sec |
> | 6 | Jettison stage 1 when propellant consumed |
> | 7 | Initiate pitch rate 4 20 sec after staging |
> | 8 | Initiate yaw rate 1 100 sec after event 7 |
> | 9 | Orbit injection at inertial velocity of 25 568.0 fps |

**[p. VI-2, PDF 77]**

The event numbers for a given problem must be specified as real numbers by the user in monotonic increasing order. These event numbers are then used by the program to determine the order in which the events are to occur. The program requires that each problem have a minimum of two events--an initial event and a final event. Since a phase is initiated by the corresponding event, the event criterion for a given event specifies the conditions at the beginning of the corresponding phase. A problem is terminated by specifying the last event that is to occur. The problem can also be terminated in a psuedo-abort mode by specifying the maximum trajectory time, maximum altitude, or minimum altitude.

Although event numbers must be monotonic increasing, they need not be consecutive. This allows the user to easily add or delete events from an input deck.

Four types of events have been defined to provide flexibility in setting up a given problem:

1) Primary events - These describe the main sequential events of the trajectory being simulated. These events must occur, and must occur in ascending order according to the event number. Most problems will usually be simulated by a series of primary events;

2) Secondary events - These are events that may or may not occur during the specified trajectory segment. Secondary events must occur in ascending order during the interval bounded by the primary events. The occurrence of a primary event will nullify the secondary events associated with the previous primary event if they have not already occurred;

3) Roving primary events - These events can occur any time after the occurrence of all primary events with smaller event numbers. They can be used to interrupt the trajectory on the specified criterion regardless of the state of the trajectory or vehicle.

4) Repeating roving events - These events are the same as primary roving events except the interrupt values are input differently. There are two options for criteria value specifications. Option 1: Input the initial value, the increment, and the number of times the event is to be repeated. Option 2: Input an array of event criteria values.

The program monitors as many as ten events at a time, depending on the types of events to determine which event is to occur next. This gives the user a powerful tool for simulating complex problems.

**[p. VI-3, PDF 78]**

Multiple events are monitored in the following sequence:

1) The next primary event is monitored;

2) As many as nine primary roving events are then monitored, provided there are no secondary events. A roving primary event is added to the list of those being monitored as soon as the primary event immediately preceding that roving event has occurred;

3) Next, as many as nine secondary events are monitored, provided there are no primary roving events. (Note that caution must be exercised when using secondary events because of their nature. Since as many as nine secondary events are monitored at a time, any one of those nine will occur as soon as its criterion has been met. Because they are secondary events, the event that occurs will cancel all secondary events with smaller event numbers.);

4) Finally, a total of nine primary roving and secondary events are monitored.

Since the program can only monitor nine events (in addition to the next primary event), the sum of the primary roving events and the secondary events must be less than or equal to nine or a fatal error will result.

The time-to-go model (TGØM) determines when the events occur during the trajectory simulation. Basically, TGØM checks the values of the criteria being monitored at each integration step. If none of the criteria values has bracketed the desired cutoff value, then another integration step is taken. If a criterion variable is bracketed with the input step size, then TGØM computes a new stepsize equal to the predicted time-to-go.

The predicted time-to-go for each event is computed from the equation

```math
\Delta t^\ast = -\,y(t)\,\Delta t / \left(y(t + \Delta t) - y(t)\right)
\tag{VI-1}
```

where $y(t)$ is the difference between the actual and the desired value of the event criterion. If more than one event is bracketed, then the minimum predicted time-to-go is used as the integration stepsize. This process is repeated until the criterion value is

**[p. VI-4, PDF 79]**

within the specified tolerance of the desired value. If the desired condition cannot be achieved in 20 iterations, an error message is printed and the program stops. Generally this situation is caused by an input error. The fundamental features of the time-to-go logic are shown in figure VI-2.

> **Figure VI-2.- Illustration of Time-to-Go Logic:** The curve $y$ over $t$ falls and crosses zero. From the current time, $t_{go}$ is the distance to the real zero of the curve, $\Delta t$ the full integration step to a point behind the zero, and $\Delta t^\ast$ the predicted time-to-go.

> **Note:** The figure draws $\Delta t^\ast$ where the *tangent* at the current time crosses zero. (VI-1) uses the straight line through the values at $t$ and $t + \Delta t$ instead.

## Translational Equations

The translational equations of motion are solved in the planet-centered inertial coordinate system. These equations are

```math
\underline{\dot{r}}_I = \underline{V}_I
\tag{VI-2}
```

```math
\underline{\dot{V}}_I = [IB]^{-1} \left[\underline{A}_{TB} + \underline{A}_{AB}\right] + \underline{G}_I,
\tag{VI-3}
```

where $\underline{A}_{TB}$ is the thrust acceleration in the body frame, $\underline{A}_{AB}$ is the aerodynamic acceleration in the body frame, and $\underline{G}_I$ is the gravitational acceleration in the ECI frame.

**[p. VI-5, PDF 80]**

**Initialization.-** There are five options for initializing the velocity vector and two options for initializing the position vector. These options are described below.

**Inertial position components** $(x_I, y_I, z_I)$**.-** The inertial position components can be input directly since no transformation is required.

**Earth-relative position** ($\theta_I$ or $\theta$, $\phi_c$ or $\phi_g$, $h$ or $r$)**.-** In this option the equations vary and the sequence of calculation varies according to the choice of input. However, the basic equations used are:

```math
\left.\begin{aligned}
\theta_I &= \theta + \Omega_p (t - t_0) && \text{if } \theta \text{ is input,} \\
\phi_c &= \tan^{-1}\left(k^2 \tan\phi_g\right) && \text{if } \phi_g \text{ is input,} \\
r_I &= h + R_s(\phi_c) && \text{if } h \text{ is input,}
\end{aligned}\right\}
\tag{VI-4}
```

> **Typo:** With $k = (R_E/R_P)^2$ of chapter IV, the second line is $\phi_c = \tan^{-1}(\tan\phi_g / k)$. The printed $k^2 \tan\phi_g$ is only correct if $k$ means $R_P/R_E$.

and

```math
\underline{r}_I = r_I \begin{bmatrix}
\cos\phi_c \cos\theta_I \\
\cos\phi_c \sin\theta_I \\
\sin\phi_c
\end{bmatrix}
\tag{VI-5}
```

**Inertial velocity components** $(V_{XI}, V_{YI}, V_{ZI})$**.-** These variables can be input directly.

**Inertial local horizontal** $(V_I, \gamma_I, A_{ZI})$**.-** The inertial components in the horizontal frame are first transformed to the geographic frame as

```math
\underline{V}_{IG} = V_I \begin{bmatrix}
\cos\gamma_I \cos A_{ZI} \\
\cos\gamma_I \sin A_{ZI} \\
-\sin\gamma_I
\end{bmatrix}
\tag{VI-6}
```

**[p. VI-6, PDF 81]**

and then transformed to the ECI frame by

```math
\underline{V}_I = [IG]^{-1} \underline{V}_{IG}.
\tag{VI-7}
```

**Earth-relative local horizontal** $(V_R, \gamma_R, A_{ZR})$**.-** The Earth-relative velocity components are first transformed to the geographic frame as

```math
\underline{V}_{RG} = V_R \begin{bmatrix}
\cos\gamma_R \cos A_{ZR} \\
\cos\gamma_R \sin A_{ZR} \\
-\sin\gamma_R
\end{bmatrix}
\tag{VI-8}
```

and then transformed to the ECI frame by

```math
\underline{V}_I = [IG]^{-1} \underline{V}_{RG} + \underline{\Omega}_p \times \underline{r}_I
\tag{VI-9}
```

**Atmospheric relative local horizontal** $(V_A, \gamma_A, A_{ZA})$**.-** The atmospheric relative velocity components are first transformed to the geographic frame as

```math
\underline{V}_{AG} = V_A \begin{bmatrix}
\cos\gamma_A \cos A_{ZA} \\
\cos\gamma_A \sin A_{ZA} \\
-\sin\gamma_A
\end{bmatrix} + \begin{bmatrix}
V_{WXG} \\ V_{WYG} \\ V_{WZG}
\end{bmatrix},
\tag{VI-10}
```

and then transformed to the ECI frame by

```math
\underline{V}_I = [IG]^{-1} \underline{V}_{AG} + \underline{\Omega}_p \times \underline{r}_I
\tag{VI-11}
```

**Orbital parameters** $(h_p, h_a, i, \Omega, \omega_p, \theta)$**.-** This option initializes both position and velocity. The equations used to transform the orbital parameter to the ECI position and velocity are:

**[p. VI-7, PDF 82]**

```math
\left.\begin{aligned}
r_p &= h_p + R_E \\
r_a &= h_a + R_E \\
&= (r_a + r_p)/2 \\
e &= (r_a - r_p)/(r_a + r_p) \\
\rho &= \theta + \omega \\
p &= a(1 - e^2) \\
H &= \mu p \\
r &= p/(1 + e \cos\theta) \\
\underline{u}_r &= \begin{bmatrix}
\cos\Omega & -\sin\Omega & 0 \\
\sin\Omega & \cos\Omega & 0 \\
0 & 0 &
\end{bmatrix} \begin{bmatrix}
1 & 0 & 0 \\
0 & \cos i & -\sin i \\
1 & \sin i & \cos i
\end{bmatrix} \begin{bmatrix}
\cos\rho \\ \sin\rho \\ 0
\end{bmatrix}
\end{aligned}\right\}
\tag{VI-12}
```

and

```math
\left.\begin{aligned}
\underline{r} &= r\,\underline{u}_r \\
V &= \mu\left[\frac{2}{r} - \frac{1}{a}\right] \\
\gamma &= \sin^{-1}(H/rV) \\
\underline{u}_V &= \begin{bmatrix}
\cos\rho & -\sin\rho & 0 \\
\sin\rho & \cos\rho & 0 \\
0 & 0 & 1
\end{bmatrix} \begin{bmatrix}
1 & 0 & 0 \\
0 & \cos i & -\sin i \\
0 & \sin i & \cos i
\end{bmatrix} \begin{bmatrix}
\cos\Omega & -\sin\Omega & 0 \\
\sin\Omega & \cos\Omega & 0 \\
0 & 0 & 1
\end{bmatrix} \begin{bmatrix}
\cos\gamma \\ \sin\gamma \\ 0
\end{bmatrix}
\end{aligned}\right\}
\tag{VI-13}
```

**[p. VI-8, PDF 83]**

```math
\text{(no equation printed)}
\tag{VI-14}
```

> **Typo:** Several parts of (VI-12) to (VI-14) are wrong or missing. With these changes they agree numerically with the known solution of the two-body problem:
>
> - (VI-12), third line: the left side is missing, it is $a$.
> - (VI-12): $H = \sqrt{\mu p}$.
> - (VI-12), $\underline{u}_r$: the last element of the first matrix is missing, it is 1. The last row of the second matrix begins with 0, as in (VI-13).
> - (VI-13): $V = \sqrt{\mu\left[2/r - 1/a\right]}$.
> - (VI-13), $\underline{u}_V$: the matrices with $\rho$ and $\Omega$ are swapped; the order is $\Omega$, $i$, $\rho$ as in $\underline{u}_r$.
> - (VI-14): only the number is printed. Presumably $\underline{V} = V \underline{u}_V$.

> **Note:** $\gamma$ is here the angle between the position and the velocity vector, not the flight path angle. $\sin^{-1}$ only gives angles up to 90°, so (VI-13) is correct from periapsis to apoapsis; on the way back to periapsis, the angle is $180° - \gamma$.

**Instantaneous velocity additions.-** At the beginning of each event an instantaneous velocity can be added in the direction of the thrust vector. The magnitude of the velocity addition can be input directly, or can be calculated from the rocket equation from the amount of propellant consumed

```math
\Delta V = g_0 I_{sp} \ln\left[\frac{W_G}{W_G - W_{PC}}\right]
\tag{VI-15}
```

If $\Delta V$ is input, then the amount of propellant required to achieve this change in velocity is given by

```math
W_{PC} = W_G \left[1 - \exp\left(-\,\Delta V / g_0 I_{sp}\right)\right].
\tag{VI-16}
```

The inertial velocity after the impulse is then given by

```math
\underline{V}_I^+ = \underline{V}_I^- + \Delta V [IB]^{-1} \begin{bmatrix}
\cos i_y \cos i_p \\
\sin i_y \\
\cos i_y \sin i_p
\end{bmatrix}
\tag{VI-17}
```

This option is generally used to simulate short burns for orbital maneuvers. The direction of the impulse is controlled via the attitude of the vehicle and the engine gimbal angles.

## Static Trim

The static trim option is used to calculate the engine gimbal angles or the flap deflection angles required to balance the pitch and yaw moments cuased by the thrust and aerodynamic forces.

The static moment equation,

```math
\underline{M} = \underline{0},
\tag{VI-18}
```

is generally nonlinear, and thus an iterative algorithm is used to determine the required solutions. This algorithm is a successive

**[p. VI-9, PDF 84]**

approximation technique based on the analytical solutions that result from small-angle approximations. The computation of the pitch and yaw moments is presented below.

**Moment equation in the pitch plane.-** The aerodynamic moment and thrust moments for the $i^{th}$ engine are shown in figure 16. The locations of the center of gravity, the aerodynamic reference, and the engine gimbal points are specified in the body references system.

> **Note:** "Figure 16" is figure VI-3, and "figure 17" below is figure VI-4.

> **Figure VI-3. - Moments in Pitch:** Side view. The body reference axes are $x_R$ (to the left) and $z_r$ (up); the body axes $x_B$ (to the right) and $z_B$ (down, printed as $z_R$) start at the center of gravity. Along $x_R$, the center of gravity $x_{cg}$ is the farthest from the origin, then the gimbal point $x_{gp}$, then the aerodynamic reference $x_{ref}$. Along $z_r$, $z_{cg}$ is the highest, then $z_{ref}$, then $z_{gp}$. $\Delta x_R$ and $\Delta z_R$ are the distances from the center of gravity to the aerodynamic reference, $\Delta x_p$ and $\Delta z_p$ those to the gimbal point. At the aerodynamic reference, $C_A$ points to the left, $C_N$ up, and $C_M$ turns the nose up. At the gimbal point, the thrust $T_R$ points to the right and is turned down by $i_p$; its components are $T_x$ (right) and $T_Z$ (down).

The total aerodynamic moment in pitch is

```math
A_{MP} = qS\left(C_M \ell_{RP} + C_N \Delta x_R - C_A \Delta z_R\right).
\tag{VI-19}
```

The total thrust moment in pitch for the nontrimming engines is

```math
T_{M1P} = \sum_{i \notin N_T} T_{R_i} \cos i_{y_i} \left(\cos i_{p_i} \Delta z_{p_i} - \sin i_{p_i} \Delta x_{p_i}\right),
\tag{VI-20}
```

**[p. VI-10, PDF 85]**

and the moment for the trimming engines is

```math
\begin{aligned}
T_{M2P} = \cos i_p &\sum_{i \in N_T} T_{R_i} \cos i_{y_i} \Delta z_{p_i} \\
- \sin i_p &\sum_{i \in N_T} T_{R_i} \cos i_{y_i} \Delta x_{p_i}.
\end{aligned}
\tag{VI-21}
```

The static moment equation in the pitch plane is then given by

```math
M_P = A_{MP} + T_{M1P} + T_{M2P},
\tag{VI-22}
```

where $A_{MP}$ depends on the flap deflection angles and $T_{M2P}$ depends on the engine gimbal angles.

**Moment equation in the yaw plane.-** The aerodynamic moment and the thrust moment for the $i^{th}$ engine are shown in figure 17.

> **Figure VI-4. - Moments in Yaw:** Top view. The body reference axes are $x_R$ (to the left) and $y_R$ (down in the figure); the body axes $x_B$ (to the right) and $y_B$ (down in the figure) start at the center of gravity. Along $x_R$, the order is the same as in figure VI-3. Along $y_R$, the gimbal point $y_{gp}$ is the closest to the origin, then $y_{ref}$, then $y_{cg}$. At the aerodynamic reference, $C_A$ points to the left, $C_y$ in the direction of $y_B$, and $C_n$ turns clockwise. At the gimbal point, the thrust $T_R$ points to the right and is turned by $i_y$ toward $y_B$; its components are $T_x$ and $T_y$.

> **Note:** The signs of (VI-19) to (VI-26) fit the figures: $\Delta x$ is positive if the point is in front of the center of gravity, $\Delta z$ if it is below, and $\Delta y$ if it is on the side opposite to $y_B$.

**[p. VI-11, PDF 86]**

The total aerodynamic moment in yaw is

```math
A_{MY} = qS\left(C_n \ell_{RY} + C_Y \Delta x_R - C_A \Delta y_R\right).
\tag{VI-23}
```

The total thrust moment in yaw for the nontrimming engines is

```math
T_{M1Y} = \sum_{i \notin N_T} T_{R_i} \left(\cos i_{p_i} \cos i_{y_i} \Delta y_{p_i} + \sin i_{y_i} \Delta x_{p_i}\right),
\tag{VI-24}
```

and the moment for the trimming engines is

```math
\begin{aligned}
T_{M2Y} = \cos i_p &\sum_{i \in N_T} T_{R_i} \cos i_{p_i} \Delta y_{p_i} \\
+ \sin i_y &\sum_{i \in N_T} T_{R_i} \Delta x_{p_i}.
\end{aligned}
\tag{VI-25}
```

> **Likely typo:** The first factor is $\cos i_y$, not $\cos i_p$: (VI-25) is (VI-24) with the common angle $i_y$ of the trimming engines moved in front of the sum.

The static moment equation in the yaw plane is then given by

```math
M_Y = A_{MY} + T_{M1Y} + T_{M2Y},
\tag{VI-26}
```

where $A_{MY}$ depends on the flap deflections and $T_{M2Y}$ depends on the engine gimbal angles.

## Integration Methods

The number of integrals computed during any particular phase is determined from the options requested by the user. As a minimum, the translational equations of motion are integrated to give the position and velocity of the center of mass of the vehicle. The user may also select additional variables to be integrated. The only restriction is that no more than 30 integrals can be computed per phase.

**[p. VI-12, PDF 87]**

POST contains 3 general purpose integration methods and several special purpose orbital propagation methods. These methods are summarized below.

**Runge-Kutta Methods.-** POST contains two Runge-Kutta integration methos: (1) the standard 4th order method, and (2) a 8th order method. The calculations for these integration methods are based upon the formula

```math
y_{n+1} = y_n + \sum_{i=1}^{s} b_i k_i,
```

where

```math
k_i = h f\left(x_n + c_i h,\; y_n + \sum_{i=1}^{s} a_{ij} k_j\right), \quad i = 1, 2, \cdots, s.
```

> **Likely typo:** The sum in the second formula runs over $j$, not $i$.

These formula are represented by the array

```math
\begin{array}{c|cccc}
c_1 & a_{11} & a_{12} & \cdots & a_{1s} \\
c_2 & a_{21} & a_{22} & \cdots & a_{2s} \\
\vdots & \vdots & \vdots & & \vdots \\
c_s & a_{s1} & a_{s2} & \cdots & a_{ss} \\
\hline
& b_1 & b_2 & \cdots & b_s
\end{array}
```

The coefficients for the two methods are given in Tables VI-1 and VI-2, respectively

Table IV-1

Runge-Kutta 4th order (Kutta)

```math
\begin{array}{c|cccc}
0 & - \\
1/2 & 1/2 & - \\
1/2 & 0 & 1/2 & - \\
1 & 0 & 0 & 1 & - \\
\hline
& 1/6 & 1/3 & 1/3 & 1/6
\end{array}
```

> **Typo:** This table is table VI-1.

**[p. VI-13, PDF 88]**

Runge-Kutta 8th order (Shanks (1966))

| c | a1 | a2 | a3 | a4 | a5 | a6 | a7 | a8 | a9 | a10 | a11 | a12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0.000 | - | | | | | | | | | | | |
| 0.111 | 0.1111 | - | | | | | | | | | | |
| 0.167 | 0.0042 | 0.1250 | - | | | | | | | | | |
| 0.250 | 0.0069 | 0.0000 | 0.1875 | - | | | | | | | | |
| 0.100 | 0.0580 | 0.0000 | 0.0780 | -0.0360 | - | | | | | | | |
| 0.167 | 0.0340 | 0.0000 | 0.0000 | 0.0041 | 0.1286 | - | | | | | | |
| 0.500 | -0.5838 | 0.0000 | 0.0000 | 2.1111 | 3.4722 | -4.5000 | - | | | | | |
| 0.666 | -0.1235 | 0.0000 | 0.0000 | -0.1317 | 0.5144 | 0.0000 | 0.4074 | - | | | | |
| 0.333 | 3.6265 | 0.0000 | 0.0000 | -10.6667 | 19.2901 | 26.0000 | 0.7469 | -0.0833 | - | | | |
| 0.833 | 0.9043 | 0.0000 | 0.0000 | -2.6296 | 4.2438 | 5.6667 | -0.3642 | 0.5000 | 1.000 | - | | |
| 0.833 | 0.8043 | 0.0000 | 0.0000 | 2.6296 | -4.2438 | 6.1667 | 0.6358 | 0.0000 | 0.0000 | 0.1000 | - | |
| 1.000 | -1.9411 | 0.0000 | 0.0000 | 6.9377 | 11.0095 | -14.9268 | 0.0854 | -0.1646 | -0.4390 | -0.2927 | 0.7317 | - |
| **b** | 0.0488 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | 0.2571 | 0.3238 | 0.0321 | 0.0321 | 0.0429 | 0.2143 | 0.0488 |

> **Note:** This is table VI-2; the number is not printed. The column headings and the "b" are added here.

> **Typo:** Five coefficients are misprinted. In a Runge-Kutta method the coefficients of a row add up to its $c$, which gives:
>
> - row 3: 0.0417 (1/24) instead of 0.0042
> - row 4: 0.0625 (1/16) instead of 0.0069
> - row 9: -19.2901 instead of 19.2901
> - row 10: -4.2438 instead of 4.2438
> - row 11: -2.6296 instead of 2.6296
>
> With them, the table meets all conditions up to order 4 and the quadrature conditions up to order 8, within the printed digits. The other conditions of orders 5 to 8 were not checked. Four digits are too few for an 8th order method; the exact fractions are in the paper by Shanks.

### Krogh Variable-Step Variable-Order Integrator

The variable-step length variable-order predictor-corrector developed by F. T. Krogh of the Jet Propulsion Laboratories procedure represents the state-of-the-art in numerical solution of systems of ordinary differential equations. It includes all of the following facilities:

1) A core integrator for advancing the solution from one uniform step to the next consisting of variable order Adams predictor-corrector equations requiring the storage of a difference table for only the highest ordered derivatives;

2) A method to start integration with first-order equations and increase the order to as high a level as numerical stability permits;

3) Algorithms for changing the step size and updating accordingly the difference tables of the highest-order derivatives including appropriate smoothing to prevent numerical instability;

4) Algorithms for deciding when and by how much to change the step size based upon the accuracy requested by the user;

5) Tests for numerical stability of the predictor-corrector order and step size tentatively chosen in the context of the current differential equation set;

**[p. VI-14, PDF 89]**

6) Test for accuracy requests that are so stringent that round-off error prevents their satisfaction;

7) Algorithms for the automatic selection of the core integrator to fit the characteristics of the set of differential equations at hand.

8) An interpolation algorithm for obtaining dependent variable values to the user-specified accuracy at values of the independent variable different from normal integration steps.

The Krogh integrator was developed to meet the conflicting goals of (1) reliability, (2) efficiency (in the sense of minimizing the number of derivative evaluations to obtain a given accuracy), (3) flexibility, (4) low integration overhead, and (5) small storage requirements. The goals are listed in the order in which they are emphasized in the procedures. The package has no equal in reliability. All the user need provide the integrator is his accuracy requirement and a tentative step size that is less than the integration interval. The integrator then uses all eight of its algorithms to provide a solution requiring as few derivative evaluations as possible while remaining within accuracy tolerances.

This documentation restricts itself to algorithms (1), (2), and (8). Algorithm (3) is thoroughly described in Reference 9. Algorithms (4) through (7) are not amenable to rigorous mathematical analysis, but rather have evolved from extensive numerical experimentation by Krogh and his associates at JPL. They are adequately described in the source code and references. Further, to simplify exposition, equations will be given for the single $d^{th}$ order differential equation

> **Doubtful:** The last number of "(1), (2), and (8)" is damaged and looks more like a 3. It is read as 8 because the text below describes algorithm (8), and (3) is said to be described elsewhere.

```math
Y^{(d)} = f\left(t, Y, Y^1, \cdots, Y^{d-1}\right)
\tag*{[1]}
```

The following notation is used:

| | | |
|---|---|---|
| $t$ | independent variable | [2] |
| $h$ | integration step size | [3] |
| $y(t)$ | corrected (final estimated) value of $Y(t)$ | [4] |
| $t_n$ | value of $t$ at current integration step | [5] |
| $t_{n+k}$ | $t_n + kh$ | [6] |
| $y_n, Y_n, y_n^1, \cdots$ | $y(t_n), Y(t_n), y^1(t_n), \cdots$ | [7] |
| $p_n$ | predicted (initial estimated) value of $Y(t_n)$ | [8], printed as [3] |
| $f_n$ | $f(t_n, y_n, y_n^1, \cdots, y_n^{(d-1)})$ | [9] |

> **Note:** The superscript 1 of $Y^1$, $y^1$ and $p^1$ means the first derivative.

**[p. VI-15, PDF 90]**

```math
\nabla^i f_n = \begin{cases}
f_n & \text{for } i = 0 \\
\nabla^{i-1} f_n - \nabla^{i-1} f_{n-1} & \text{for } i = 1, 2, \cdots
\end{cases}
\tag*{[10]}
```

```math
\nabla_p^i f_n = \begin{cases}
f\left(t_n, p_n, p_n^1, \cdots, p_n^{(d-1)}\right) & \text{for } i = 0 \\
\nabla_p^{i-1} f_n - \nabla^{i-1} f_{n-1} & \text{for } i = 1, 2, \cdots
\end{cases}
\tag*{[11]}
```

The predictor and corrector equations of the core integrator are obtained by integrating Newton's interpolating polynomials for the most recent q and q+1 values, respectively, of the highest order derivative, f. For the predictor, f is approximated as the (q-1)th degree polynomial

```math
f_{n+s}^p = \sum_{i=0}^{q-1} \binom{s + i - 1}{i} \nabla^i f_n \approx f(x_n + sh).
\tag*{[12]}
```

Successively integrating approximation [12] from s=0 to s=1 yields the predictor equations.

```math
p_{n+1}^{(d-j)} = \sum_{k=0}^{j-1} \frac{h^k}{k!} y_n^{(d-j+k)} + h^j \sum_{i=0}^{q-1} \gamma_{ij} \nabla^i f_n \quad \text{for } j = 1, 2, \cdots, d
\tag*{[13]}
```

where

```math
\sigma_{i0}(s) = \binom{s + i - 1}{i} \quad \text{for } i = 1, \cdots, q,
\tag*{[14]}
```

```math
\sigma_{ij}(s) = \int_0^s \sigma_{i(j-1)}(r)\,dr \quad \text{for } \begin{aligned} i &= 1, \cdots, q, \\ j &= 1, \cdots, d \end{aligned}
\tag*{[15]}
```

and

```math
\gamma_{ij} = \sigma_{ij}(1) \quad \text{for } \begin{aligned} i &= 1, \cdots, q \\ j &= 1, \cdots, d \end{aligned}
\tag*{[16]}
```

> **Likely typo:** In [14] to [16], $i$ begins at 0: [13] uses $\gamma_{0j}$.

For the corrector, f is approximated as the $q^{th}$ degree polynomial

```math
f_{n+s}^c = f_{n+s}^p + \sigma_{q0}(s) \nabla_p^i f_n \approx f(x_n + sh).
\tag*{[17]}
```

> **Likely typo:** The difference is $\nabla_p^q f_{n+1}$, as in [18]. With it, the polynomial takes the predicted value at $s = 1$.

**[p. VI-16, PDF 91]**

Successively integrating approximation [17] from s=0 to s=1 generates the corrector equations

```math
y_{n+1}^{(d-j)} = p_{n+1}^{(d-j)} + h^j \gamma_{qj} \nabla_p^q f_{n+1} \quad \text{for } j = 1, \cdots, d.
\tag*{[18]}
```

Notice that in the equations [13] and [18] the coefficients $\gamma_{ij}$ are independent of the order, q. Hence, Adam's method has the practical advantage that its order can be increased simply by adding more terms to the predictor and corrector equations without revising their coefficients. Systems of differential equations are handled by applying equations [13] and [18] to each component of the system. Different components may have different values of d and q.

The starting algorithm requires no special techniques such as Runge-Kutta equations or Taylor-series expansions. Instead, q is simply taken as 1 in the normal predictor and corrector equations. There is, nonetheless, a starting phase during which the highest-order derivative evaluation following the calculation of the corrected values of the integrals is skipped. During this starting phase, the values of q and h increase quite rapidly. When numerical stability problems appear during this initial phase, the ordinary corrector equation, [18], is replaced by

```math
y_{n+1}^{(d-j)} = p_{n+1}^{(d-j)} + h^j \alpha \gamma_{ij} \nabla_p^1 f_{n+1} \quad \text{for } j = 1, 2, \cdots, d.
\tag*{[19]}
```

> **Doubtful:** The indices of $\gamma_{ij}$ and $\nabla_p^1$ do not fit together. Either both are 1 ($\gamma_{1j} \nabla_p^1$) or both are $q$ as in [18]; the manual does not say.

Here $\alpha$ is chosen on the closed interval from ¼ to 1 to give optimal stability characteristics.

Algorithms [3] for changing the step size are only equipped to double or halve h. Hence, algorithm [4] for selecting the step size is restricted in the same way. Both procedures are, however, very efficient so that adjustment to the optimal step length occurs as quickly as reliability permits. The two algorithms are described in detail in Reference 11.

Like the predictor and corrector equations, the interpolation equations of algorithm [8] are also generated by successively integrating a $q^{th}$ degree interpolating polynomial for the highest order derivative. Indeed

```math
f_{n+s}^o = \sum_{i=0}^{q} \binom{s + i - 2}{i} \nabla^i f_{n+1} \approx f(x_n + sh)
\tag*{[20]}
```

**[p. VI-17, PDF 92]**

```math
y_{n+s}^{(d-1)} = y_n^{(d-1)} + \sum_{\ell=0}^{q} \rho_{i1} \nabla^\ell f_{n+s}^o \approx Y^{(d-1)}(x_n + sh)
\tag*{[21]}
```

where

```math
\rho_{i1} = \int_0^1 \binom{s + i - 2}{i} ds
\tag*{[22]}
```

Evaluating the differences, $\nabla^\ell f_{n+s}^o$, using definition [20] and substituting the results into definition [21] yields

```math
y_{n+s}^{(d-j)} = y_n^{(d-1)} + \sum_{i=0}^{q} \left[\sum_{\ell=0}^{i} \rho_{\ell 1} \binom{s + i - \ell - 2}{i - \ell}\right] \nabla^i f_{n+1}
\tag*{[23]}
```

Generalizing this procedure to derivatives of lower order produces

```math
y_{n+s}^{(d-j)} = \sum_{k=0}^{j-1} \frac{s^k}{k!} y_n^{(d-j+k)} + h^j \sum_{i=0}^{q-j} \tau_i^j \nabla^i f_{n+1}
\tag*{[24]}
```

for $j = 1, \cdots, d$

where

```math
\tau_i^0(s) = \binom{s + i - \ell - 2}{i}
\tag*{[25]}
```

and

```math
\tau_i^j(s) = \sum_{\ell=0}^{q-j} \rho_{\ell 1} \tau_{(i-\ell+1)(j-1)}(s).
\tag*{[26]}
```

> **Doubtful:** [21] to [26] cannot be used as printed. Besides index errors ($\rho_{i1}$ in [21] is $\rho_{\ell 1}$, the left side of [23] is $d-1$, [25] contains an $\ell$ that is not defined) and missing factors $h$ in [21], [23] and [24], the method only fits $s = 1$: for a constant $f$, the result must be $y_n + shf$, but [23] and [24] give $y_n + hf$ for every $s$. The plus sign in [25] is damaged.

**[p. VI-18, PDF 93]**

**Laplace's method.-** Laplace's method is an iterative technique for propagating the position and velocity (in planet-centered coordinates) of a nonthrusting vehicle in vacuum during flight over a spherical planet. The technique is based on the analytical solution of the two-body equations, and yields the inertial state at time $t + \Delta t$ as a function of the state at time $t$.

The equations used in Laplace's method are:

```math
\left.\begin{aligned}
\underline{r}_I(t + \Delta t) &= f\,\underline{r}_I(t) + g\,\underline{V}_I(t) \\
\underline{V}_I(t + \Delta t) &= \dot{f}\,\underline{r}_I(t) + \dot{g}\,\underline{V}_I(t),
\end{aligned}\right\}
\tag{VI-27}
```

where the scalar coefficients $f$, $g$, $\dot{f}$, and $\dot{g}$ are given in Table VI-3.

Table VI-3 - f and g Series

```math
\begin{array}{c|c|c}
\text{Coefficient} & \text{Elliptical}^\ast & \text{Hyperbolic}^\ast \\
\hline
f & 1 - 2 \dfrac{a}{r_n} \sin^2 \dfrac{\Delta E}{2} & 1 + 2 \dfrac{a}{r} \sinh^2 \dfrac{\Delta E}{2} \\[2ex]
g & \Delta t - \dfrac{1}{n}(\Delta E - \sin\Delta E) & \Delta t - \dfrac{1}{n}(\Delta E - \sinh\Delta E) \\[2ex]
\dot{f} & -\dfrac{\sqrt{\mu a} \sin\Delta E}{r_n r_{n+1}} & \dfrac{-\sqrt{\mu a} \sinh\Delta E}{r_n r_{n+1}} \\[2ex]
\dot{g} & 1 - 2 \dfrac{a}{r_{n+1}} \sin^2 \dfrac{\Delta E}{2} & 1 + 2 \dfrac{a}{r_{n+1}} \sinh^2 \dfrac{\Delta E}{2}
\end{array}
```

\*Note that $r_j = |\underline{r}(t + j \Delta t)|$, and $n = \frac{2\pi}{p}$.

As indicated in the above table, the f and g coefficients are computed analytically from the change in eccentric anomaly during the time period $\Delta t$. This is in contrast to the standard Laplacian method, where these coefficients are infinite series in $\Delta t$. The change in eccentric anomaly is calculated by solving a special version of Kepler's equation via the Newton-Raphson algorithm

```math
\Delta E_{n+1} = \Delta E_n - \frac{F(\Delta E)}{F^1(\Delta E)}, \quad n = 1, 2, \ldots, 10.
\tag{VI-28}
```

**[p. VI-19, PDF 94]**

This algorithm converges rapidly from the initial estimate

```math
\Delta E_0 = n\,\Delta t.
\tag{VI-29}
```

The form of Kepler's equation that is computationally efficient for this application is

```math
F(\Delta E) = \begin{cases}
\left[\dfrac{r_n}{a} - 1\right] \sin\Delta E + 2 \dfrac{\underline{r}_n \cdot \underline{v}_n}{\sqrt{\mu}\,a} \sin^2 \dfrac{\Delta E}{2} + \Delta E - n\,\Delta t, & \text{for } e < 1 \\[2ex]
\left[\dfrac{r_n}{a} - 1\right] \sinh\Delta E - 2 \dfrac{\underline{r}_n \cdot \underline{v}_n}{\sqrt{\mu}\,a} \sinh^2 \Delta E + \Delta E - n\,\Delta t, & \text{for } e > 1.
\end{cases}
\tag{VI-30}
```

The derivative dF/dE used in the Newton-Raphson algorithm is given by

```math
F'(\Delta E) = \begin{cases}
\left[\dfrac{r_n}{a} - 1\right] \cos\Delta E + \dfrac{\underline{r}_n \cdot \underline{v}_n}{\sqrt{\mu}\,a} \sin\Delta E + 1, & \text{for } e < 1 \\[2ex]
\left[\dfrac{r_n}{a} - 1\right] \cosh\Delta E - \dfrac{\underline{r}_n \cdot \underline{v}_n}{\sqrt{\mu}\,a} \sinh\Delta E - 1, & \text{for } e > 1.
\end{cases}
\tag{VI-31}
```

> **Typo:** Checked numerically against two-body orbits:
>
> - (VI-30) and (VI-31): the denominator is $\sqrt{\mu a}$; in the print, the root covers only $\mu$.
> - (VI-30), $e > 1$: the argument of $\sinh^2$ is $\Delta E/2$.
> - (VI-31), $e > 1$: the last term is $+1$, the derivative of $+\Delta E$.
>
> With these changes the column for ellipses is correct with $a > 0$ and $n = \sqrt{\mu/a^3}$. The column for hyperbolas is correct with $a < 0$, $n = -\sqrt{\mu/|a|^3}$ and $\sqrt{\mu|a|}$ in place of $\sqrt{\mu a}$; the manual does not state these signs.

> **Note:** In table VI-3, $r$ in the hyperbolic $f$ is $r_n$. In $n = 2\pi/p$, $p$ is the period, not the semilatus rectum of (VI-12). $F^1$ in (VI-28) is $F'$.

**Encke's method.-** The Encke method used in this program is modified from the usual Encke technique in that it rectifies the reference conic at every integration step and does not use the standard Q-series expansion in calculating the gravitational increment.

The Encke method should be used for orbital problems where small perturbing accelerations, such as the oblateness of the planet, atmospheric drag, or solar electric propulsion, must be included in the simulation. Numerical results indicate that, for problems involving small perturbations from Keplerian motion, Encke's method is approximately four times faster than Cowell methods, which integrate the total acceleration.

The Encke method determines the total motion by summing the motion due to the two-body equations and the motion due to the perturbations to the two-body equations. The position and velocity in the inertial planet-centered system at time $t + \Delta t$ is given by

**[p. VI-20, PDF 95]**

```math
\left.\begin{aligned}
\underline{r}_I(t + \Delta t) &= \underline{r}_2(t + \Delta t) + \Delta\underline{r}(t + \Delta t) \\
\underline{V}_I(t + \Delta t) &= \underline{V}_2(t + \Delta t) + \Delta\underline{V}(t + \Delta t),
\end{aligned}\right\}
\tag{VI-32}
```

where $(\underline{r}_2, \underline{V}_2)$ denotes the Keplerian motion computed by Laplace's equations; that is,

```math
\left.\begin{aligned}
\underline{r}_2(t + \Delta t) &= f\,\underline{r}_2(t) + g\,\underline{V}_2(t) \\
\underline{V}_2(t + \Delta t) &= \dot{f}\,\underline{r}_2(t) + \dot{g}\,\underline{V}_2(t),
\end{aligned}\right\}
\tag{VI-33}
```

and $(\Delta\underline{r}, \Delta\underline{V})$ denotes the numerical solution of the differential equations

```math
\left.\begin{aligned}
\Delta\underline{\dot{r}} &= \Delta\underline{V} \\
\Delta\underline{\dot{V}} &= \left[[IB]^{-1}\left[\underline{A}_{TB} + \underline{A}_{AB}\right] + \underline{G}_I\right] - \underline{g}_2(\underline{r}_2 + \Delta\underline{r}) \\
\Delta\underline{r}(t) &= \Delta\underline{V}(t) = \underline{0},
\end{aligned}\right\}
\tag{VI-34}
```

where $\underline{g}_2(\underline{r}_2 + \Delta\underline{r})$ is the two-body acceleration at $\underline{r}_2 + \Delta\underline{r}$. The Runge-Kutta or Adams-Bashforth method can then be used to solve the above equations.

> **Doubtful:** $\underline{r}_2 + \Delta\underline{r}$ is the actual position. But $\underline{r}_2$ follows the two-body acceleration at $\underline{r}_2$, so for (VI-32) to be the total motion, $\underline{g}_2(\underline{r}_2)$ must be subtracted in (VI-34). The difference is small, because $\Delta\underline{r}$ begins at zero in every step.

**Integration step models.-** The integration step, $\Delta t$, is generally specified in terms of an increment in time. However, this option enables the user to specify the integration step in terms of an input increment in true anomaly. This option is useful in orbital problems where the geometry is easily expressed as a function of true anomaly.

The following equations are then used to calculate $\Delta t$ as a function of $\Delta\theta$.

```math
\left.\begin{aligned}
\theta_2 &= \theta_1 + \Delta\theta \\
E_2 &= 2 \tan^{-1}\left\{\left(\frac{1 - e}{1 + e}\right)^{\frac{1}{2}} \tan\frac{\theta_2}{2}\right\} \\
r_2 &= a(1 - e \cos E_2) \\
\Delta E &= E_2 - E_1 \\
\Delta t &= \sqrt{\frac{a^3}{\mu}} (\Delta E - \sin\Delta E) + \frac{r_2 r_1}{H} \sin\Delta\theta.
\end{aligned}\right\}
\tag{VI-35}
```

In these equations, subscripts 1 and 2 denote current and future values, respectively.

> **Note:** (VI-35) agrees numerically with the two-body solution, with $H = \sqrt{\mu p}$.

**[p. VI-21, PDF 96]**

## Launch Options

There are two specific options for simulating particular launch conditions: (1) hold-down for vertical takeoff, and (2) hold-down for horizontal takeoff. These specialized options are required to simulate certain physical constraints that are not modeled in the equations of motion.

**Holddown for vertical takeoff.-** This option is used to simulate vertical (rocket type) takeoff. When using this option, the relative position and velocity remains constant while the inertial position changes by the Earth rotation. The inertial velocity magnitude remains constant while its direction changes. This model simulates physical constraints that hold the rocket on the launch pad until the rocket is released. The equations used to calculate the accelerations that produce this motion are

```math
\underline{A}_I = \underline{\Omega} \times \underline{V}_I
\tag{VI-36}
```

**Holddown for horizontal takeoff.-** This option is used to simulate horizontal (aircraft type) takeoff. When using this option the vehicle accelerates in the local horizontal plane according to the forces described by the user input. The vertical component of acceleration is internally computed to produce the proper horizontal motion. The equations used are:

```math
\underline{A}_{XG} = [IG]\,\underline{A}_{SI},
\tag{VI-37}
```

```math
\begin{bmatrix} A_V \\ A_H \\ A_C \end{bmatrix} = \begin{bmatrix}
-A_{ZG} \\
\sqrt{A_{XG}^2 + A_{YG}^2} \\
\left(V_{XG}^2 + V_{YG}^2\right) / r_I
\end{bmatrix},
```

and

```math
\underline{A}_I = [IG]^{-1} \underline{A}_{XG}
\tag{VI-38}
```

> **Doubtful:** The step in between is missing: the manual does not say how $A_V$, $A_H$ and $A_C$ change $\underline{A}_{XG}$ before (VI-38). For horizontal motion, the vertical component must be the centripetal acceleration $A_C$, pointing down.
