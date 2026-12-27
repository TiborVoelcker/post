# II. List of Symbols and Abbreviations

*Formulation manual, p. II-1 to II-15 (PDF p. 12 to 26)*

> **Note:** The original writes the letter O in Fortran names as Ø. "---" (no Fortran symbol) is an empty cell here. "mps" is m/s and "fps" is ft/s.

**[p. II-1, PDF 12]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $a$ | SEMJAX | semimajor axis, m (ft) |
| $\underline{A}, A$ |  | component of radius vector perpendicular to Sun vector, m (ft) |
| $\underline{A}_{AB} = (A_{AXB}, A_{AYB}, A_{AZB})$ |  | aerodynamic acceleration in the body frame, mps² (fps²) |
| $[AB]$ | AB(I) | matrix transformation from the A-frame to the B-frame |
| $A_c$ |  | centrifugal acceleration, mps² (fps²) |
| $A_E$ | AR | nozzle exit area of each rocket engine, m² (ft²) |
| $A_H$ | AHORIZ | horizontal acceleration, mps² (fps²) |
| $\underline{A}_{It}$ | AXIT, AYIT, AZIT | accleration of target vehicle in the (ECI) frame, mps² (fps²) |
| $A_i, a_i$ |  | constants |
| $A_M, A_{MP}, A_{MY}$ | AMXB, AMYB, AMZB | total aerodynamic moment about the roll, pitch, yaw axes, N-m (ft-lb) |
| $[A_n]$ | A(I) | Davidon deflection matrix component |
| $A_S$ | ASM | total sensed acceleration, mps² (fps²) |
| $\underline{A}_{SB} = (A_{SXB}, A_{SYB}, A_{SZB})$ | AXB, AYB, AZB | total sensed acceleration in the body frame, mps² (fps²) |
| $\underline{A}_{SI} = (A_{SXI}, A_{SYI}, A_{SZI})$ | ASXI, ASYI, ASZI | total sensed acceleration in the inertial frame, mps² (fps²) |
| $\underline{A}_{TB} = (A_{TXB}, A_{TYB}, A_{TZB})$ |  | thrust acceleration in the body frame, mps² (fps²) |

**[p. II-2, PDF 13]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $A_V$ | AVERT | vertical acceleration, mps² (fps²) |
| $A_{ZL}$ | AZL | azimuth of the $z_L$ axis, rad (deg) |
| $A_{ZI}, A_{ZR}, A_{ZA}$ | AZVELI, AZVELR, AZVELA | azimuth of the inertial, relative, and atmospheric relative velocity vectors, rad (deg) |
| $A_{ZW}$ | AZWT | wind azimuth, rad (deg) |
| $A_{ZT}$ | TKAZMI | azimuth of the slant range vector to the tracking station, rad (deg) |
| $B_i$ |  | boundary for $i^{th}$ constraint |
| $B_n$ | B(I) | Davidon deflection matrix |
| $B(R)$ |  | boundary of region R |
| $B(\hat{\underline{u}})$ |  | local boundary hypersurface |
| $C_A, C_Y, C_N$ | CA, CY, CN | axial, side force, and normal aerodynamic force coefficients |
| $C_{A_0}, C_{Y_0}, C_{N_0}$ |  | component of $C_A$, $C_Y$, $C_N$ that is not multiplied by a mnemonic multiplier |
| $C_D, C_L$ | CD, CL | drag and lift coefficients |
| $C_{D_0}, C_{L_0}$ |  | drag and lift coefficient components that are not multiplied by a mnemonic variable |

**[p. II-3, PDF 14]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $C_M, C_n$ | CM, CW | pitch and yaw moment coefficients |
| $C_S$ | CS | speed of sound, mps (fps) |
| $\underline{C}(\underline{u})$ | E(I) | constraint functions |
| $D$ | DRAG | aerodynamic drag, N (lb) |
| $E$ | ECCAN | eccentric anomaly |
| $[E]$ |  | Euler parameter matrix |
| $\underline{e}$ | ECCEN | eccentricity |
| $\underline{e} = (e_0, e_1, e_2, e_3)$ | EO(I) | Euler parameters |
| $\underline{e}$ | E(I) | active constraint error vector |
| $\tilde{\underline{e}}$ | WE(I) | weighted error vector |
| $F$ | OPTVAR | optimization function |
| $\underline{f}$ |  | nonlinear vector-valued function |
| $\underline{F}_{AB} = (F_{AXB}, F_{AYB}, F_{AZB})$ | FAXB, FAYB, FAZB | aerodynamic forces in the body frame, N (lb) |
| $\underline{F}_{TB} = (F_{TXB}, F_{TYB}, F_{TZB})$ | FTXB, FTYB, FTZB | thrust forces in the body frame, N (lb) |
| $[GA]$ | GA(I) | matrix transformation from the G-frame to the A-frame |
| $GHA, GHAS$ | GHA, GHAS | Greenwich hour angle and Greenwich hour angle of Sun, rad (deg) |
| $\underline{G}_I = (G_{XI}, G_{YI}, G_{ZI})$ | GXI, GYI, GZI | total gravitational acceleration in the ECI-frame, mps² (fps²) |

> **Likely typo:** The eccentricity is a scalar, so $e$ should not be underlined.

**[p. II-4, PDF 15]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\underline{g}_n$ | DG(I) | difference in the gradient vector $\underline{\nabla} F$ between the current and previous iteration |
| $H$ |  | gravitational constant |
| $h$ | ALTITO | oblate altitude, m (ft) |
| $\underline{h} = (h_{XI}, h_{YI}, h_{ZI})$ | ANGMOM | angular momentum, mps² (fps²) |
| $h_a, h_p$ | ALTA, ALTP | altitude of apogee and perigee, km (n mi) |
| $H_B$ | HB | base altitude used in atmospheric calculations, m (ft) |
| $h_c$ | P2 | constraint function |
| $H_g$ | HT | geopotential altitude, m (ft) |
| $H_{R_i}$ |  | heating ratios |
| $h_T$ | TRKHTI | altitude of tracker, m (ft) |
| $h_0$ | P1NET | estimated net cost function |
| $i$ | INC | relative-frame orbital inclination, rad (deg) |
| $[IB]$ | IB(I) | matrix transformation from the ECI-frame to the body frame |
| $[IG]$ | IG(I) | matrix transformation from the ECI-frame to the geographic frame |

> **Likely typo:** The angular momentum should have the unit m²/s (ft²/s).

**[p. II-5, PDF 16]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $[IL]$ | IL(I) | matrix transformation from the ECI-frame to the launch frame |
| $[IP]$ | IP(I) | matrix transformation from the ECI-frame to the planet frame |
| $I_{sp}$ | ISPV | rocket specific impulse, s |
| $[J]$ | ACOB(J) | constraint Jacobian matrix |
| $J_2, J_3, J_4$ | J2, J3, J4 | gravitational constants |
| $\underline{k} = (k_1, k_2, k_3, k_4)$ |  | Runge-Kutta constants |
| $K_i$ |  | constants |
| $L$ | LIFT | aerodynamic lift, N (lb) |
| $[LB]$ | LB(I) | matrix transformation from the launch frame to the body frame |
| $\ell$ | LREF | aerodynamic reference length, m (ft) |
| $M$ | MACH | Mach number |
| $M$ | MEAN | mean anomaly, rad (deg) |
| $\underline{M}$ |  | pitch and yaw moment equations |
| $m$ | MASS | vehicle mass, kg (slug) |
| $M_f$ |  | mnemonic table multiplier for table f |
| $n_a$ | NAC | number of active constraints |

**[p. II-6, PDF 17]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $n_c$ | NDEPV | number of constraints |
| $[P], [\tilde{P}]$ | PROJ(I) | projection operators used in the projected gradient method |
| $p(h)$ | PRES | atmospheric pressure, N/m² (psf) |
| $P_1$ | P1 | weighted optimization variable |
| $P_2$ | P2 | weighted constraint error function |
| $Q$ | TLHEAT | total heat, J/m² (Btu/ft²) |
| $q$ | DYNP | dynamic pressure, N/m² (lb/ft²) |
| $\dot{Q}_{lam}, \dot{Q}_{turb}$ | HEATRT, HTURB | laminar and turbulent heat rate, W/m²/s (Btu/ft²/s) |
| $Q(\hat{\underline{u}}), \tilde{Q}(\hat{\underline{u}})$ |  | linear manifold and its orthogonal complement |
| $R_A$ | RTASC | right ascension of outgoing asymptote, rad (deg) |
| $r_a$ | APORAD | apogee radius, m (ft) |
| $[RB]$ | RB(I) | matrix transformation from the body reference frame to the body frame |
| $R_D$ | DPRNG1 | dot-product range, km (n mi) |
| $R_E, R_P$ | RE, RP | equatorial and polar radius, m (ft) |
| $R_N$ | RN | nose radius, m (ft) |

> **Likely typo:** The pressure is printed as $\rho(h)$ in the original. Chapter IV uses $p(h)$. According to (VIII-25) and p. VIII-7, $Q(\hat{\underline{u}})$ is a linear space, not the manifold $C(\hat{\underline{u}})$.

**[p. II-7, PDF 18]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $R_{NU}$ | REYNO | Reynolds number |
| $\underline{r}_I = (x_I, y_I, z_I)$ | XI, YI, ZI | inertial radius vector from center of planet to the vehicle, m (ft) |
| $r_I$ | GCRAD | geocentric radius, m (ft) |
| $\underline{r}_{It}$ | XIT, YIT, ZIT | radius vector to target vehicle, m (ft) |
| $r_p$ | PGERAD | perigee radius, m (ft) |
| $R_s$ | RS | radius to oblate surface, m (ft) |
| $\underline{r}_{SR}$ |  | slant range vector, m (ft) |
| $\underline{r}_{SRG}$ |  | slant range vector in geographic frame, m (ft) |
| $\underline{r}_{TR}$ |  | radius vector to tracking station, m (ft) |
| $\underline{r}_{VE}$ | XVE, YVE, ZVE | Radius vector of vehicle in vernal equinox system, m (ft) |
| $\underline{s}$ | S(I) | direction of search |
| $\underline{s}^c$ |  | direction of search to satisfy the constraints |
| $S$ | SHADF | shadow function, m (ft) |
| $S_{loss_i}$ | SLOSIJ | space losses for tracking stations, dB |
| $S_{ref}$ | SREF | aerodynamic reference area, m² (ft²) |
| $\underline{s}^o$ |  | direction of search for optimization |
| $T$ | ATEM | atmospheric temperature, °K (°F) |
| $t$ | TIME | time, s |
| $T_j/\delta$ |  | jet engine thrust, N (lb) |

**[p. II-8, PDF 19]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $T_{M1P}$ | TTMYB | total thrust moment for nontrimming engines in the pitch plane, body axis system, N-m (ft-lb) |
| $T_{M2P}$ | TTMZB | total thrust moment for trimming engines in the pitch plane, body axis system, N-m (ft-lb) |
| $T_{M1Y}$ | TMYB | total thrust moment in the yaw plane for nontrimming engines, body axis system, N-m (ft-lb) |
| $T_{M2Y}$ | TMZB | total thrust moment in the yaw plane for the trimming engines, body axis system, N-m (ft-lb) |
| $T^n(y)$ |  | denotes $n^{th}$ order table interpolation on the variable y |
| $T_R$ | THRUST | total rocket thrust for all engines, N (lb) |
| $T_{R_i}$ |  | total resultant rocket thrust for engine i, N (lb) |
| $T_{vac}$ | TVAC | vacuum thrust for rocket engines, N (lb) |
| $T_{SP}$ | TIMSP | time since perigee passage, s |
| $T_{TP}$ | TIMTP | time to next perigee passage, s |
| $U$ |  | gravitational potential function |
| $\underline{u}$ | U(I) | independent variable |

**[p. II-9, PDF 20]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\underline{V}_{AB} = (u_B, v_B, w_B)$ | UB, VB, WB | components of the atmospheric relative velocity vector expressed in the body frame, mps (fps) |
| $\underline{u}_{RI}$ |  | unit vector along the radius vector |
| $\underline{u}_s$ | XSUE, YSUE, ZSUE | unit vector in Sun direction in the vernal equinox system |
| $\underline{u}_{sI}$ | XSI, YSI, ZSI | unit vector in Sun direction in the ECI system |
| $\underline{u}_{VI}$ |  | unit vector along the velocity vector |
| $\Delta\underline{u}$ | DU(I) | change in the independent variables |
| $V_a$ | APVEL | inertial velocity at apogee, mps (fps) |
| $\underline{V}_{AG}$ | UA, VA, WA | atmospheric relative velocity in the G-frame, mps (fps) |
| $\underline{V}_{AI}$ | VAXI, VAYI, VAZI | atmospheric relative velocity vector in the inertial frame, mps (fps) |
| $\underline{V}_I = (V_{XI}, V_{YI}, V_{ZI})$ | VXI, VYI, VZI | inertial velocity vector and its magnitude, mps (fps) |
| $V_I$ | VELI | magnitude of $\underline{V}_I$, mps (fps) |
| $\underline{V}_{IG}$ | U, V, W | inertial velocity in the G-frame, mps (fps) |
| $\underline{V}_{It}$ | VXIT, VYIT, VZIT | velocity of target vehicle in ECI system, mps (fps) |
| $\underline{V}_R$ | VELR | relative velocity, mps (fps) |
| $\underline{V}_{RG}$ | UR, VR, WR | relative velocity in the G-frame, mps (fps) |
| $\underline{V}_{RI} = (V_{RXI}, V_{RYI}, V_{RZI})$ | VRXI, VRYI, VRZI | relative velocity vector in the inertial frame, mps (fps) |

> **Note:** XSUE, YSUE and ZSUE are called XSVE, YSVE and ZSVE in the utilization and the programmer's manual.

**[p. II-10, PDF 21]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\underline{V}_{VE}$ | VXVE, VYVE, VZVE | velocity of vehicle in vernal equinox system, mps (fps) |
| $\underline{V}_{WI} = (V_{WXI}, V_{WYI}, V_{WZI})$ | VWXI, VWYI, VWZI | wind velocity vector in the inertial frame, mps (fps) |
| $V_W$ | VW | wind velocity, mps (fps) |
| $\underline{V}_{WG}$ | UW, VW, WW | wind velocity vector in the G-frame, mps (fps) |
| $V_p$ | PGVEL | perigee velocity, mps (fps) |
| $V_\infty$ | HYPVEL | outgoing asymptote velocity, mps (fps) |
| $\dot{W}$ | WDOT | total time rate of change of vehicle weight, N/s (lb/s) |
| $W_C$ | WEICON | total weight of propellant consumed, N (lb) |
| $W_G$ | WEIGHT | gross vehicle weight, N (lb) |
| $W_{jett}$ | WJETTM | jettison weight, N (lb) |
| $W_{PC}$ |  | weight of propellant consumed per phase, N (lb) |
| $W_{P_i}$ |  | initial propellant weight, N (lb) |
| $\dot{W}_{P_i}^{max}$ |  | maximum flowrate for the $i^{th}$ engine, N/s (lb/s) |
| $W_{PR}$ | WPROP | weight of propellant remaining, N (lb) |
| $W_{stg}$ | WGTSG | vehicle stage weight, N (lb) |
| $[W_u], [W_f], [W_e]$ | WU, WOPT, WE | weighting matrices for $\underline{u}$, $\underline{f}$, and $\underline{e}$ |

**[p. II-11, PDF 22]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $x_B, y_B, z_B$ |  | coordinate axes of the body frame |
| $x_{BR}, y_{BR}, z_{BR}$ |  | coordinate axes of the body reference frame |
| $x_{cg}, y_{cg}, z_{cg}$ | XCG, YCG, ZCG | coordinates of the center of gravity in the body reference system, m (ft) |
| $x_G, y_G, z_G$ |  | components of a vector in the geographic frame, m (ft) |
| $x_I, y_I, z_I$ | XI, YI, ZI | components of the radius vector in the inertial frame, m (ft) |
| $x_i$ |  | general state variable |
| $x_L, y_L, z_L$ |  | coordinate axes of the launch frame |
| $\underline{x}_n$ | GINTJ | state vector at the $n^{th}$ event |
| $x_R, y_R, z_R$ |  | components of the radius vector in the planet frame, m (ft) |
| $x_{ref}, y_{ref}, z_{ref}$ | XREF, YREF, ZREF | coordinates of the aerodynamic reference point in the body reference system, m (ft) |
| $\underline{y}$ | DGENV | general dependent variable |
| $\alpha, \beta, \sigma$ | ALPHA, BETA, BNKANG | aerodynamic angle of attack, sideslip, and bank, rad (deg) |
| $\alpha_T$ | ALPTOT | total angle of attack, rad (deg) |

**[p. II-12, PDF 23]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\gamma_I, \gamma_R, \gamma_A$ | GAMMAI, GAMMAR, GAMMAA | inertial, relative, and atmospheric relative flight path angles, rad (deg) |
| $\gamma_j$ | GAMMA(I) | step-size parameter on the $j^{th}$ trial step |
| $\Delta E$ |  | increment in eccentric anomaly, rad (deg) |
| $\Delta h$ |  | increment in altitude, m (ft) |
| $\Delta t$ | DT | increment in time or integration step size, s |
| $\Delta V$ | DV | increment in velocity, mps (fps) |
| $\Delta V^\ast$ | VIDEAL | ideal velocity, mps (fps) |
| $\Delta V_A$ | DLR | atmospheric velocity loss, mps (fps) |
| $\Delta V_c$ | DVCIR | velocity required to circularize an orbit, mps (fps) |
| $\Delta V_E$ | DVEXS | excess velocity, mps (fps) |
| $\Delta V_G$ | GLR | gravity loss, mps (fps) |
| $\Delta V_M$ | DVMAR | velocity margin, mps (fps) |
| $\Delta V_P$ | ATLR | atmospheric pressure loss, mps (fps) |
| $\Delta V_{TV}$ | TVLR | thrust vector velocity loss, mps (fps) |
| $\delta_A$ | RTASC | right ascension, rad (deg) |
| $\delta_{cone}, \delta_{clock}$ | SCONE, SCLOCK | cone and clock angles of Sun vector in body system, rad (deg) |

> **Doubtful:** $\delta_A$ has the same Fortran symbol and nearly the same definition as $R_A$ on p. II-6. The declination of the outgoing asymptote (DECLIN) may be meant.

**[p. II-13, PDF 24]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\eta$ | ETA | engine throttling parameter |
| $\theta$ | LONG | planet relative longitude, rad (deg) |
| $\theta^\ast$ |  | longitude reference, rad (deg) |
| $\theta_I$ | LONGI | inertial longitude, rad (deg) |
| $\theta_L, \phi_L, A_{ZL}$ | LONL, LATL, AZL | longitude, latitude, and azimuth of L-frame, rad (deg) |
| $\theta_{max}$ | TRUNMX | maximum true anomaly for hyperbolic orbit, rad (deg) |
| $\theta_{T_i}$ | TRKLNI | longitude of tracker i, rad (deg) |
| $\lambda$ | AZREF | azimuth reference, rad (deg) |
| $\lambda$ | STPMAX | maximum admissible step size for the iteration algorithm |
| $\mu$ | MU | gravitational constant, m³/s² (ft³/s²) |
| $\nu$ |  | index |

**[p. II-14, PDF 25]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $\rho$ | ARGV | argument of vehicle (i.e., angular location of vehicle, measured from ascending node in orbital plane), rad (deg) |
| $\rho(h)$ |  | atmospheric density, kg/m³ (slug/ft³) |
| $T$ |  | trajectory propagation |
| $\phi_c$ | GCLAT | geocentric latitude, rad (deg) |
| $\phi_g$ | GDLAT | geodetic latitude, rad (deg) |
| $\phi_I, \psi_I, \theta_I$ | ROLI, YAWI, PITI | inertial roll, yaw, and pitch measured as positive rotations from the L-frame, rad (deg) |
| $\psi_R, \theta_R, \phi_R$ | YAWR, PITR, ROLR | relative yaw, pitch, and roll, measured in a positive sense from the geographic frame, rad (deg) |
| $\Omega$ | LAN | longitude of ascending node, rad (deg) |
| $\Omega_p$ | OMEGA | angular rotation rate of planet about the polar axis, rad/s (deg/s) |
| $\Omega_S$ | RASGM | right ascention of Greenwich meridian, rad (deg) |
| $\omega$ |  | argument of perigee, rad (deg) |
| $\underline{\omega} = (\omega_x, \omega_y, \omega_z)$ | ROLBD, PITBD, YAWBD | inertial angular velocity components about the body axis, rad/s (deg/s) |
| $\underline{\dot{\omega}}$ | ROLBDD, PITBDD, YAWBDD | inertial angular acceleration components about the body axis, rad/s² (deg/s²) |

**[p. II-15, PDF 26]**

| Math symbol | Internal Fortran symbol | Definition |
|---|---|---|
| $(\ )_A$ |  | refers to atmosphere relative variables |
| $(\ )_{cg}$ |  | refers to center of gravity |
| $(\ )_I$ |  | refers to inertial variables |
| $(\ )_n$ |  | refers to $n^{th}$ event |
| $(\ )_p$ |  | refers to thrust application |
| $(\ )_R$ |  | refers to Earth-relative variables |
| $(\ )_{Ref}$ |  | refers to aerodynamic reference point |
| $(\ )_{SL}$ |  | refers to sea-level conditions |
| $(\ )_{vac}$ |  | refers to vacuum conditions |
| $(\ )_W$ |  | refers to wind relative variables |
| $(\ )^\ast$ |  | refers to state from which downrange and crossrange are referenced; refers to optimal conditions |
| $\underline{(\ )}$ |  | denotes vector quantity |
| $(\ )'$ |  | denotes transpose of a vector |
| $\dot{(\ )}$ |  | denotes total derivative with respect to time |
