# Inputs of POST

*From the utilization manual: chapter 9, pp. 9.A.0.1 to 9.C.0.6 (PDF 283 to 312), with additions from chapters 4 to 6.*

A list of all inputs of the original program: name, unit, default ("stored value") and meaning. The sections 9.A to 9.C of the manual contain the whole list; the order here is the one of the manual.

- **Units:** The unit in parentheses is the metric one. "decimal", "integer" and "Hollerith" are types and stand where the manual gives no unit. Hollerith is the text type of Fortran, `6HALPHA ` is the text `ALPHA ` with 6 characters. "n/d" means nondimensional.
- **Names:** Several names in one row belong to one entry of the manual. The letter O in names such as `CDOT` and `GO` is printed as a letter, not as a zero.
- **Flags:** The lists do not give the values of the flags. They are in [Values of the flags](#values-of-the-flags), with their own pages.
- **Defaults:** Some defaults differ from the listing in the programmer's manual, see [Defaults in the program listing](#defaults-in-the-program-listing).

How to read the notes is described in the [README](../README.md).

Contents: [SEARCH](#namelist-search) · [SEARCH, trajectory decomposition](#namelist-search-trajectory-decomposition) · [GENDAT](#namelist-gendat) · [TBLMLT](#namelist-tblmlt) · [TAB](#namelist-tab) · [Values of the flags](#values-of-the-flags) · [Defaults in the program listing](#defaults-in-the-program-listing) · [Differences to the index](#differences-to-the-index)

## Namelist SEARCH

Section 9.A: control of the run, targeting and optimization.

**[p. 9.A.0.1, PDF 283]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `CDENS` | slugs/ft³ per kg/m³ | 0.00194031965 | Atmospheric density conversion constant. |
| `CFORCE` | N/lb | 4.4482216152605 | Force (thrust and aerodynamic) conversion constant. |
| `CHEAT` | J/BTU | 1054.35026448888 | Aeroheating conversion constant. |
| `CMASS` | kg/slug | 14.5939029 | Mass conversion constant. |
| `CMPFT` | m/ft | 0.3048 | Length conversion constant. |
| `CONEPS(1)` | deg | 89.9 | Convergence tolerance on the angle between the optimization variable gradient and its projection onto the plane tangent to the intersection of the constraint (dependent variable) surfaces. |
| `CONEPS(2)` | n/d | 0.10 | The minimum allowable percentage change in the magnitude of the control parameters between successive iterations. |
| `CONEPS(3)` | n/d | 0.10 | The minimum allowable percentage change in P1 on successive iterations. |

**[p. 9.A.0.2, PDF 284]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `CONEPS(4)` | n/d | 0.10 | The minimum allowable percentage change in P2 on successive iterations. |
| `CONEPS(5)` | n/d | 0.10 | The minimum percentage change in the values of G2MAG on successive iterations. |
| `CONSEX(1)` | decimal | 1.0E-6 | Percentage difference between two consecutive optimization trial steps before curve fit process is terminated. |
| `CONSEX(2)` | decimal | 0.001 | Percentage difference between two consecutive targeting trial steps before curve fit process is terminated. |
| `CPRES` | lb/ft² per N/cm² | 0.0208854347 | Atmospheric pressure conversion constant. |
| `CTEMP` | °F per °C | 1.8 | Atmospheric temperature conversion constant. |
| `DEPPH(I)`, I=1,25 | decimal | 9000 | The event at which dependent variable (target) I is to be satisfied. |
| `DEPTL(I)`, I=1,25 | same as DEPVAL | 1.0 | The desired accuracy level within which DEPVR(I) is considered to be satisfied. |
| `DEPVAL(I)`, I=1,25 | same as the variable in DEPVR(I) | 0.0 | The desired value of DEPVR(I). The values of DEPVAL are input in English units if IOFLAG=0 or 1, and in metric units if IOFLAG=2 or 3. |
| `DEPVR(I)`, I=1,25 | Hollerith | 0.0 | The Hollerith name of dependent variable I. |

> **Typo:** The unit of `CPRES` must be lb/ft² per N/m². The value 0.0208854347 fits only that, and the listing in the programmer's manual says "LB/FT\*\*2 PER NEWTONS/METERS\*\*2" (p. III-19, PDF 43).

**[p. 9.A.0.3, PDF 285]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `ENDJOB` | integer | 0 | End-of-job flag. |
| `ENDPRB` | integer | 0 | End-of-problem flag. |
| `FITERR(1)` | decimal | 1.0E-6 | Percentage difference between two consecutive optimization trial values before curve fit process is terminated. |
| `FITERR(2)` | decimal | 0.001 | Percentage difference between two consecutive targeting trial values before curve fit process is terminated. |
| `FTPNM` | ft/nmi | 6076.1155 | Distance conversion constant. |
| `IDEB` | integer | 0 | Controls trial step printout. Used primarily for debugging problems that fail to converge. |
| `IDEPVR(I)`, I=1,25 | integer | 0 | Flag to indicate the type of constraint desired for DEPVR(I). |
| `IFDEG(I)`, I=1,25 | integer | 0 | Controls 360 - 0 degree discontinuity in DEPVR(I). For example, if DEPVR(I) = 6HTRUAN, and DEPVAL = 359.95, a discontinuity exists near the desired value, and IFDEG should be used. |
| `IFRUNF(J)`, J=1,5 | integer | 0 | An array containing the run numbers to be used in conjunction with the variable NXTRUN to determine which run is to be made next. |
| `INDPH(I)`, I=1,25 | decimal | 0.0 | Phase at which INDVR(I) is to be initiated. |
| `INDVR(I)`, I=1,25 | Hollerith | 0.0 | Hollerith name of the Ith independent variable used for the search process. |
| `IOFLAG` | integer | 0 | Input/output units flag. |

**[p. 9.A.0.4, PDF 286]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `IPRO` | integer | 0 | Controls print out of trajectories during search/optimization. |
| `LISTIN` | integer | 2 | Controls summary-of-input printout. |
| `MAXITR` | integer | 10 | Maximum number of iterations during search/optimization. |
| `MODEW` | integer | 1 | Controls type of weighting to be used for the independent variables. |
| `MULTRF` | integer | 1 | A flag to indicate how the input data for the current run is to be formed when running multiple runs. |
| `NDEPV` | integer | 0 | Number of dependent variables to be satisfied for the search/optimization. |
| `NINDV` | integer | 0 | Number of independent variables to be used for control in the search/optimization process. |
| `NPAD(1)` | decimal | 9.0 | Desired average of minimum and maximum number of digits different between respective dependent and optimization variable values to be achieved by adjusting PERT(I). |
| `NPAD(2)` | decimal | 4.0 | Number of significant figures different between nominal and perturbed dependent or optimization variable value below which the variable is ignored in selecting minimum and maximum required for PERT adjustment. |
| `NPAD(3)` | decimal | 14.4494 | Number of significant figures different between nominal and perturbed dependent or optimization variable values, above which the variable is ignored in selecting minimum and maximum required for PERT adjustment. |

**[p. 9.A.0.5, PDF 287]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `NXTRUN` | integer | 1 | A flag to indicate whether or not this is the next run when using the search/optimization option. |
| `OPT` | decimal | 0.0 | Flags the type of optimization to be performed. |
| `OPTPH` | decimal | 900.0 | Phase at which the variable specified by OPTVAR is to be optimized. |
| `OPTVAR` | Hollerith | 0.0 | Hollerith name of the variable to be optimized. |
| `PCTCC` | decimal | 0.3 | Maximum percentage change in the magnitude of the control vector, U(I) during an optimization step (not used for targeting). |
| `PDLMAX` | decimal | 2.0 | Magnitude of difference between NPAD(1) and average of minimum and maximum number of digits different between respective dependent and optimization variables, above which a second perturbed trajectory is propagated to more accurately approximate the sensitivities. |
| `PERT(I)`, I=1,25 | same as the variable specified by INDVR(I) | 1.0E-4 | Perturbation on the independent variable, INDVR(I) whose value is currently U(I). Used to determine the sensitivity DE(J)/DU(I). |
| `P2MIN` | decimal | 1.0 | The problem is considered targeted if P2 (the magnitude of the error vector E(I)) is less than P2MIN. |
| `SRCHM` | integer | 0 | Controls the technique used for search/optimization. |
| `STMINP` | decimal | 0.1 | Maximum percentage that a trial step is allowed to be reduced by based upon the curve fit. |

**[p. 9.A.0.6, PDF 288]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `TABL(I)`, I=1,25 | Hollerith | 0 | The name of the table containing the Y argument to be used. |
| `TABLY(I)`, I=1,25 | integer | 0 | The index of the Y argument. The first Y argument is designated as 1, the second as 2, etc. |
| `U(I)`, I=1,25 | same as the variable specified by INDVR(I) | 0.0 | Initial values to be used for the variables specified by INDVR(I) at phase INDPH(I). |
| `WCON` | decimal | 100.0 | Weighting constant for P2 when OPT is nonzero and SRCHM is not equal to four. |
| `WOPT` | decimal | 1.0 | Weighting for the optimization variable. Should be approximately one over the normal value of OPTVAR. |
| `WU(I)`, I=1,25 | same as the variable specified by INDVR(I) | 0.0 | Independent variable weighting used if MODEW=0. WU(I) < 1.0/U(I): more sensitive. WU(I) = 1.0/U(I): same as MODEW=1. WU(I) > 1.0/U(I): less sensitive. |

## Namelist SEARCH, trajectory decomposition

Section 5.F. These inputs are missing in section 9.A and in the index. The method is described in [appendix A of the formulation manual](../formulation/appendix-a-decomposition.md).

**[p. 5.F.0.3, PDF 81]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `CONEPM(2)` | n/d | 0.01 | The minimum allowable decimal percentage change in the magnitude of the master problem control parameter vector on successive iterations. |
| `CONEPM(3)` | n/d | 0.01 | The minimum allowable decimal percentage change in P1M on successive iterations. |
| `CONEPM(3)` | n/d | 0.01 | The minimum allowable decimal percentage change in P2M on successive iterations. |
| `CONSXM(I)`, I=1,2 | n/d | 1.0E-6, 0.001 | The relative change in the master problem control parameter vector magnitude on two successive trial steps for optimization and targeting, respectively, below which the curve-fitting process is terminated. |
| `DEPVRM(I)`, I=1,10 | Hollerith | 0.0 | The Hollerith name of master problem dependent variable I. |
| `DEPPHM(I)`, I=1,10 | decimal | 9000 | The event at which master problem dependent variable I is to be satisfied. |
| `DEPTLM(I)`, I=1,10 | same as DEPVLM(I) | 1.0 | The desired accuracy level within which DEPVRM(I) is considered to be satisfied. |

> **Likely typo:** The second `CONEPM(3)` must be `CONEPM(4)`. `CONEPS(3)` and `CONEPS(4)` have the same meaning for P1 and P2.

**[p. 5.F.0.4, PDF 82]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `DEPVLM(I)`, I=1,10 | same as the variable in DEPVRM(I) | 0.0 | The desired value of DEPVRM(I). The values of DEPVLM are input in English units if IOFLAG=0 or 1, and in metric units if IOFLAG=2 or 3. |
| `FESNM` | decimal | 9000 | The final event sequence number for the master problem. |
| `FITERM(I)`, I=1,2 | decimal | 1.0E-6, 0.001 | The relative difference between predicted and actual values of master problem P1M and P2M, respectively, below which the curve-fitting process is terminated. |
| `GAMAXM` | decimal | 10. | The maximum stepsize allowed for each master problem iteration. |
| `IDEBM` | integer | 0 | Master problem trial step output flag for debugging runs that fail to converge.<br>**0:** do not print trial step summaries.<br>**1:** print trial step summaries. |
| `INDPHM(I)`, I=1,10 | decimal | 0.0 | The event at which INDVRM(I) is to be initiated. |
| `INDVRM(I)`, I=1,10 | Hollerith | 0.0 | The Hollerith name of master problem independent variable I. |
| `IPROM` | integer | 0 | A flag to control the printout of trajectories for the master problem iteration.<br>**-1:** only print the converged master problem trajectories.<br>**0:** print the nominal and converged master problem trajectories.<br>**2:** print all master problem trajectories. |
| `MAXITM` | integer | 10 | The maximum number of iterations for the master problem. |

**[p. 5.F.0.5, PDF 83]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `MODEWM` | integer | 1 | Master problem weighting mode flag.<br>**0:** use input control weighting factors, i.e., WUM(I).<br>**1:** use automatic control weighting where WUM(I) = 1./UM(I). |
| `NDEPVM` | integer | 0 | The number of master problem dependent variables (constraints). |
| `NINDVM` | integer | 0 | The number of master problem independent variables (controls). A maximum of 5 can be specified for each sub-problem. |
| `NOPTVM` | integer | 0 | The number of sub-problem optimization variables to be used. |
| `OPTM` | integer | 0 | Master problem optimization mode indicator.<br>**-1:** minimize the master problem optimization variable.<br>**0:** no optimization.<br>**1:** maximize the master problem optimization variable. |
| `OPTPHM(I)`, I=1,5 | decimal | 9000 | The event number at which to evaluate the optimization variable for the Ith sub-problem. |
| `OPTVRM(I)`, I=1,5 | Hollerith | 0.0 | The Hollerith name of the optimization variable for the Ith sub-problem. |
| `PCTCCM` | decimal | 0.05 | The maximum allowable decimal percentage change in the magnitude of the master problem control variables during any given iteration. |
| `PERTM(I)`, I=1,10 | same as the variable specified by INDVRM(I) | 1.0E-4 | The additive perturbation on UM(I) used to calculate the partials of OPTVRM and DEPVRM with respect to INDVRM. |

> **Doubtful:** `MODEWM` = 0 uses the input weighting factors WUM(I), but the input on the next page is called `WFCM(I)`, and WUM(I) is an output (p. 5.F.0.8, PDF 86). Probably `WFCM(I)` is meant here.

**[p. 5.F.0.6, PDF 84]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `SGFESN(I)`, I=1,5 | decimal | 0 | The final event sequence number for sub-problem I. |
| `SRCHMM` | integer | 0 | The search mode indicator for the master problem.<br>**0:** no master problem iteration.<br>**1:** use projected gradient mode.<br>**2:** use accelerated projected gradient mode. |
| `STMP1M`, `STMP2M` | decimal | 0.1 | The maximum relative reduction in the step length allowed in curve fitting the master problem variables P1M and P2M. |
| `UM(I)`, I=1,10 | same as the variable specified by INDVRM(I) | 0.0 | The initial values of the master problem control variables contained in INDVRM(I). |
| `WFCM(I)`, I=1,10 | decimal | 0.0 | The weighting factor for master problem control parameter I. |
| `WOPTM(I)`, I=1,5 | decimal | 1.0 | The weighting factor for master problem optimization variable I used to compute P1M. Input as approximately one over the estimated value of OPTVRM. |

## Namelist GENDAT

Section 9.B: inputs of the simulation, for each phase.

**[p. 9.B.0.1, PDF 289]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `AEXP` | n/d | 0.64 | Axial exponent. Used in calculation of viscous corrections if NPC(8)=4. |
| `ALPARG`, `BETARG`, `BNKARG` | Hollerith | TIMES | The names of the variables to be used as arguments in the cubic polynomials for angle of attack, sideslip and bank. Used if IGUID(1)=-1 or 0. |
| `ALPPC(I)`, `BETPC(I)`, `BNKPC(I)`, I=1,4 | decimal | 0. | Angle of attack (ALPHA), sideslip (BETA), and bank (BNKANG) polynomial coefficients, respectively. |
| `ALPHA`, `BETA`, `BNKANG` | deg | 0. | Initial values of angle of attack, sideslip, and bank, respectively. |
| `ALTA` | nmi (km) | 0. | Initial apogee altitude. Used if NPC(3)=5. |
| `ALTAT` | nmi (km) | 0. | The altitude of apogee of the target vehicle. Used if MVEHF(2)=3. |
| `ALTIP` | ft (m) | 0. | The desired altitude at impact when using the analytical impact option, i.e., if NPC(29)=1,2,3. |
| `ALTITO` | ft (m) | 0. | Initial altitude above the oblate planet. Used if NPC(4)=2 and if ALTITO is not input. |
| `ALTMAX` | ft (m) | 1.E20 | Maximum altitude, i.e., the trajectory will terminate if the value of oblate altitude (ALTITO) exceeds this value. |
| `ALTMIN` | ft (m) | -5000. | Minimum altitude, i.e., the trajectory will terminate if the value of oblate altitude (ALTITO) becomes less than |

> **Likely typo:** `ALTITO` is used "if `GCRAD` is not input", as section 6.A.12 says (p. 6.A.12.2, PDF 132).

> **Note:** The definition of `ALTMIN` is cut off at the end of the page. Section 6.A.6 ends it with "this value." (p. 6.A.6.6, PDF 115).

**[p. 9.B.0.2, PDF 290]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `ALTP` | nmi (km) | 0. | Initial perigee altitude. Used if NPC(3)=5. |
| `ALTPT` | nmi (km) | 0. | The altitude of perigee of the target vehicle. Used if MVEHF(2)=3. |
| `ALTREF` | nmi (km) | 100. | Altitude of the reference circular orbit for use in computing the crossrange relative to the ground track of the reference orbit. Used if NPC(12)=3. |
| `ARGP` | deg | 0. | Initial argument of perigee. Used if NPC(3)=5. |
| `ARGPT` | deg | 0. | The argument of perigee of the target vehicle. Used if MVEHF(2)=3. |
| `ARP(I)`, I=1,10 | ft² (m²) | 0. | The surface area of panel I. Used if NPC(26)=1. |
| `ASMAX` | g | 3.0 | Sensed (measurable) acceleration limit. |
| `ATMOSK(I)`, I=1,2 | decimal | 1. | Atmospheric constants used to compute the speed of sound (CS) and the atmospheric density (DENS), respectively. |
| `AZL` | deg | 0. | The azimuth of the launch centered inertial (L) coordinate system measured clockwise from north. |
| `AZREF` | deg | 0. | The azimuth reference for use in computing DWNRNG and CRRNG. Used if NPC(12)=1,2,3. |
| `AZVELA` | deg | 0. | Initial azimuth angle of the velocity relative to the atmosphere. Used if NPC(3)=3. |
| `AZVELI` | deg | 0. | Initial azimuth angle of the inertial velocity vector. Used if NPC(3)=2. |

**[p. 9.B.0.3, PDF 291]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `AZVELR` | deg | 0. | Initial azimuth angle of the relative velocity vector. Used if NPC(3)=4. |
| `AZWB` | deg | 180. | Wind azimuth bias. Used if NPC(6)=1. |
| `CINF` | n/d | 1.0 | Chapman-Rubesin viscosity coefficient. Used if NPC(8)=4. |
| `CLCDMX` | decimal | 0. | The value of the maximum lift to drag ratio for cruise flight used to compute downrange (DWNRNG) by means of the Breguet equation. Used if NPC(12)=4. |
| `CRITR` | Hollerith | TIME | The name of the event criteria variable. |
| `DALPHA`, `DBETA`, `DBANK` | deg | 0. | The desired values of ALPHA, BETA, and BNKANG at the events specified by DESN(I), I=1,3. |
| `DATE(I)`, I=1,3 | decimal | 1HU | The date (month,day,year) for which the zero hour (midnight) values of GHA, RAS, and DECL are desired. If DATE is not input (or is input as 1HU) the input values of GHA, GHAS, and DECL will be used. |
| `DECL` | deg | 0. | The declination of the Sun (obtainable from an ephemeris table). |
| `DEPTLS(I)`, I=1,4 | decimal | 1.0 | The tolerances on the dependent steering variables. |
| `DEPVLS(I)`, I=1,4 | decimal | 0. | The desired values of the dependent steering variables. |
| `DEPVRS(I)`, I=1,4 | Hollerith | 0 | The Hollerith names of the dependent steering variables. |

**[p. 9.B.0.4, PDF 292]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `DESN(I)`, I=1,3 | decimal | the next primary event number | The event numbers at which the angles DYAW, DPITCH, and DYAW or DALPHA, DBETA, and DBANK are to be attained. |
| `DESNE` | decimal | the next primary event number | The event number at which the value of the throttling parameter (ETA) is to attain the desired value. |
| `DETA` | decimal | 0. | The desired value of the throttling parameter (ETA) at the event specified by DESNE. Used if NPC(22)=3. |
| `DGF(I)`, I=1,3 | Hollerith | 0 | The name of the variable to be controlled in channel I by the linear feedback guidance equations. |
| `DLTMAX` | sec | 1.0E10 | The maximum allowable stepsize when using the variable step/order integrator, i.e., when NPC(2)=2. |
| `DLTMIN` | sec | 0.0 | The minimum allowable stepsize when using the variable step/order integrator, i.e., when NPC(2)=2. |
| `DRGPK(I)`, I=1,3 | decimal | 0.0 | The scale factor applied to DRAGP(I) to yield DRGPP(I). |
| `DT` | sec | 1.0 | The integration interval (stepsize). |
| `DTG` | sec | 1.0 | The general guidance cycle time for the general guidance options. |
| `DTIMR(J)`, J=1,4 | sec | 0. | The derivative of time reference J. This input activates the integration of TIMRF(J) when input nonzero. |
| `DTM` | decimal | 1. | A multiplier on the integration interval (DT) to be used in computing the integration interval for the perturbed trajectories and the trial step trajectories. |

> **Likely typo:** The third angle at `DESN(I)` must be DROLL. The text names DYAW twice, also in section 6.B.2 (p. 6.B.2.7, PDF 203).

**[p. 9.B.0.5, PDF 293]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `DVIMAG` | ft/sec (m/s) | 0. | The amount of delta inertial velocity to be added when using the instantaneous velocity addition option. Used if NPC(9)=3. |
| `DVMARR` | ft/sec (m/s) | 0.0 | The delta velocity margin required. Used if NPC(23)=1,3. |
| `DVPCT` | decimal | 0. | The decimal percentage of the root-sum-square of the ideal velocities of the various stage to be used in computing the required margin when NPC(23)=2. |
| `DVXI(I)`, I=1,3 | ft/sec (m/s) | 0. | The delta ECI inertial velocity components between the pursuer and target vehicles, i.e., DVXI(I) = VXI(I) - VXIT(I). Used if MVEHF(2)=1. |
| `DVXRT(I)`, I=1,3 | ft/sec (m/s) | 0. | The target centered velocity components of the pursuer vehicle relative to the target vehicle. Used if MVEHF(2)=2. |
| `DXI(I)`, I=1,3 | ft (m) | 0. | The delta ECI position components between the pursuer and target vehicles, i.e., DXI(I) = XI(I) - XIT(I). Used if MVEHF(2)=1. |
| `DXRT(I)`, I=1,3 | ft (m) | 0. | The target centered position components of the pursuer vehicle relative to the target vehicle. The orientation of XRT(2) is along the positive radius vector to the target vehicle, XRT(1) is formed as XIT(I) cross VXIT(I), and XRT(3) completes a right-hand system. Used if MVEHF(2)=2. |
| `DYAW`, `DPITCH`, `DROLL` | deg | 0. | The desired values of the yaw, pitch, and roll angles at the events specified by DESN(I), I=1,3. |

**[p. 9.B.0.6, PDF 294]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `ELEMIN` | deg | 0.0 | The minimum elevation angle (ELEVJ) below which the printout for tracker J will be suppressed. Used if NPC(28)=2,3. |
| `ENDJOB` | integer | 0 | End-of-job flag. |
| `ENDPHS` | integer | 0 | End-of-phase flag. |
| `ENDPRB` | integer | 0 | End-of-problem flag. |
| `EPSINT` | decimal | 1.0 | Absolute error tolerance on the local integration error. The same error tolerance is to be used for all differential equations in the system. Used if NPC(2)=2. |
| `ETA` | decimal | 1.0 | The initial value of the throttling parameter when using NPC(22)=3. |
| `ETAARG` | Hollerith | TIMES | The name of the variable to be used as the argument for the ETA polynomial. Used if NPC(22)=0,1. |
| `ETAPC(I)`, I=1,4 | decimal | 1.0, 3\*0. | Throttling parameter (ETA) polynomial coefficients. Used if NPC(22)=0 or 1. |
| `EVENT(1)` | decimal | 0. | The event sequence number for the current phase. |
| `EVENT(2)` | decimal | 0. | The type of event. |
| `FESN` | decimal | 100. | The final event sequence number for the current problem. |
| `FID(J)`, J=1,2 | Hollerith | UD265 FILE I.D. 0000 | The two word (20 characters) file identification to be written on the profile tape. |
| `GAMMAA` | deg | 0. | Initial atmospheric relative flight path angle. Used if NPC(3)=3. |
| `GAMMAI` | deg | 0. | Initial value of inertial flight path angle. Used if NPC(3)=2. |

**[p. 9.B.0.7, PDF 295]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `GAMMAR` | deg | 0. | Initial relative flight path angle. Used if NPC(3)=4. |
| `GCLAT` | deg | 0. | Initial geocentric latitude. Used if NPC(4)=2 and if GDLAT is not input. |
| `GCRAD` | ft (m) | 0. | Initial geocentric radius. Used if NPC(4)=2 and if ALTITO is not input. |
| `GDERV(J)`, J=1,10 | Hollerith | 0 | The name of general integration variable J. |
| `GDLAT` | deg | 0. | Initial geodetic latitude. Used if NPC(4)=2 and if GCLAT is not input. |
| `GHA` | deg | 0. | The Greenwich hour angle. The angle between the vernal equinox and the Greenwich meridian at midnight on the day of launch (obtainable from an ephemeris table). |
| `GHAS` | deg | 180. | The Greenwich hour angle of the Sun. GHAS is the angle between the Greenwich meridian at midnight and the Sun on the day of launch. |
| `GINT(J)`, J=1,10 | decimal | 0. | The value of the integral of general integration variable J. |
| `GO` | ft/sec² (m/s²) | 32.174 | Weight to mass conversion factor. |
| `GVRI(J)`, J=1,10 | decimal | 0. | The constant valued input variables for use with the general guidance options. |
| `GXP(I)`, `GYP(I)`, `GZP(I)`, I=1,15 | ft (m) | 0. | Location of the engine gimbal in body reference (XBR,YBR,ZBR) system for engine I. Used if NPC(10)=1, 2, or 3. |
| `HEATK(I)`, I=1,3 | decimal | 1., 17600., 26000. | Coefficients used in computing Chapman's heating rate. Used if NPC(15)=1,3,4. |

**[p. 9.B.0.8, PDF 296]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `HRAT(I)`, I=1,10 | decimal | 0. | The heat ratio for panel I with respect to the reference total heat (TLHEAT). |
| `IDGF(I)`, I=1,3 | integer | 0 | A flag to indicate that the linear feedback guidance for channel I is to be initialized. |
| `IDRGP(I)`, I=1,3 | integer | 0 | A flag to indicate that the value of DRGPP(I) at the beginning of the current phase is to be saved as the variable DRGPS(I). |
| `IENGA(J)`, J=1,15 | integer | 1 | A flag to indicate whether or not to calculate the throttle setting for engine J using the acceleration limit equations. |
| `IENGT(J)`, J=1,15 | integer | 1 | A flag to indicate whether or not to calculate the incidence angles for engine J using the static trim equations. |
| `IGF(J)`, J=1,6 | integer | 0 | The array of input flags for use with the general guidance options. |
| `IGUID(1)` | integer | 0 | Type of guidance (steering) desired, i.e., body rates, aerodynamic angles, or Euler angles. |
| `IGUID(2)` | integer | 0 | Attitude channel selector. |
| `IGUID(3)` | integer | 0 | Flag to specify the steering option when commanding all channels simultaneously using aerodynamic angle of attack, sideslip, and bank. |
| `IGUID(4)` | integer | 0 | Euler angle steering (inertial or relative). |
| `IGUID(5)` | integer | 1 | Aerodynamic angle rate/inertial body rate combinations flag. |

**[p. 9.B.0.9, PDF 297]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `IGUID(6)` | integer | 0 | Separate channel options for angle of attack. |
| `IGUID(7)` | integer | 0 | Separate channel options for side slip angle. |
| `IGUID(8)` | integer | 0 | Separate channel option for bank angle. |
| `IGUID(9)` | integer | 0 | Separate channel option for yaw angle. |
| `IGUID(10)` | integer | 0 | Separate channel option for pitch angle. |
| `IGUID(11)` | integer | 0 | Separate channel option for roll angle. |
| `IGUID(12)` | integer | 2 | Inertial body rate initialization flag. |
| `IGUID(13)` | integer | 1 | Yaw reference option flag. |
| `IGUID(14)` | integer | 0 | General open or closed loop guidance option. |
| `IGUID(15)` | integer | 0 | General open loop guidance override option. |
| `INC` | deg | 0. | Initial inclination angle. Used if NPC(3)=5. |
| `INCPCH`, `INCYAW` | deg | 0. | Initial thrust incidence angles in pitch and yaw for the engines that are to be used to trim the vehicle. |
| `INCT` | deg | 0. | The inclination of the target vehicle. Used if MVEHF(2)=3. |
| `INDVRS(I)`, I=1,4 | Hollerith | 0 | The Hollerith names of the independent steering variables. The number of INDVRS must equal NDEPVS. |

**[p. 9.B.0.10, PDF 298]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `ISPV(I)`, I=1,15 | sec | 1.0E11 | Vacuum specific impulse for engine I. Used if NPC(21)=1. |
| `ITAP(I)`, I=1,10 | integer | 0 | A flag to indicate which weight per unit area table (WUAIT) is to be used for panel I. Used if NPC(26)=1. |
| `IWPF(I)`, I=1,15 | integer | 0 | Flag to indicate which engines are to be included in the specific flowrate integration obtained when NPC(27)=1. |
| `J2`, `J3`, `J4` | decimal | 1.0823E-3, 0., 0. | Second, third, and fourth harmonics in the gravity potential function. Used if NPC(16)=0. |
| `JTKFLG(I)`, I=1,5 | integer | 0. | A flag to indicate whether tracker I is to be used when calculating tracker parameters, i.e., if NPC(28)=1,2,3. |
| `KDG(I)`, I=1,3 | decimal | 1. | The displacement gain for channel I to be used in the linear feedback guidance equations. |
| `KRG(I)`, I=1,3 | decimal | 1. | The rate gain for channel I to be used in the linear feedback guidance equations. |
| `LAN` | deg | 0. | Initial longitude of the ascending node measured east of the XI axis. Used if NPC(3)=5. |
| `LANT` | deg | 0. | The longitude of the ascending node of the target vehicle. Used if MVEHF(2)=3. |
| `LATL` | deg | GDLAT | Latitude of the launch centered inertial (L) coordinate system. |
| `LATREF`, `LONREF` | deg | 0. | Reference latitude and longitude for use in computing the various range parameters. Used if NPC(12)=1,2,3,4. |

**[p. 9.B.0.11, PDF 299]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `LONG` | deg | 0. | Initial east longitude relative to the prime meridian. Used if NPC(4)=2 and if LONGI is not input. |
| `LONGI` | deg | 0. | Initial longitude east of the XI axis. Used if NPC(4)=2, and LONG is not input. |
| `LONL` | deg | LONGI | Inertial east longitude of the launch centered inertial (L) coordinate system. |
| `LREF` | ft (m) | 0. | Reference length used in the static trim equations, NPC(10)=1,2,3, and in the calculation of Reynolds number. |
| `LREFY` | ft (m) | 0. | Reference length in yaw. Used in the yaw static trim equations. |
| `MAXITS` | integer | 4 | Maximum number of iterations for the generalized steering algorithm per integration pass. |
| `MAXTIM` | sec | 1.E10 | Maximum trajectory time. |
| `MDL` | integer | 1 | The event criteria model to be used. |
| `MONF(J)`, J=1,2,3 | Hollerith | 0. | The name of the variable to be used as the functional inequality. |
| `MONX(I)`, I=1,10 | Hollerith | 0. | The name of the variable to be monitored for maximum and minimum values. |
| `MONY(I)`, I=1,10 | Hollerith | 0. | The name of the variable whose value is to be determined when MONX(I) reaches the maximum and minimum values. |
| `MU` | ft³/sec² (m³/s²) | 1.4076539E+16 | Gravitational constant of the attracting planet. |
| `MVEHF(1)` | integer | 0 | Multiple vehicle option flag. |

**[p. 9.B.0.12, PDF 300]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `MVEHF(2)` | integer | 0 | Target vehicle initialization option flag. |
| `NDEPVS` | integer | 0 | The number of dependent steering variables. NDEPVS must be less than or equal to 4. |
| `NENG` | integer | 1 | The number of thrusting engines (either rocket or jet). Used if NPC(9)=1,2. |
| `NEQS(J)`, J=1,3 | integer | 0 | The type of boundary to be considered for the functional inequality when using NPC(11)=1. |
| `NEWSTG` | integer | 0 | A flag to indicate the beginning of a new stage when calculating the velocity margin. |
| `NPC(1)` | integer | 0 | Conic calculation flag. |
| `NPC(2)` | integer | 1 | Integration method flag. |
| `NPC(3)` | integer | 4 | Velocity vector initialization flag. |
| `NPC(4)` | integer | 2 | Position vector initialization flag. |
| `NPC(5)` | integer | 2 | Atmosphere model flag. |
| `NPC(6)` | integer | 0 | Atmospheric winds flag. |
| `NPC(7)` | integer | 0 | Acceleration limit option flag. |
| `NPC(8)` | integer | 1 | Aerodynamic coefficient type flag. |
| `NPC(9)` | integer | 0 | Propulsion type flag. |
| `NPC(10)` | integer | 0 | Static trim option flag. |
| `NPC(11)` | integer | 0 | Functional inequality constraints option flag. |
| `NPC(12)` | integer | 0 | Crossrange and downrange option flag. |

**[p. 9.B.0.13, PDF 301]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `NPC(13)` | integer | 0 | Propellant jettison option flag. |
| `NPC(14)` | integer | 0 | Hold down option flag. |
| `NPC(15)` | integer | 0 | Aeroheating rate option flag. |
| `NPC(16)` | integer | 0 | Gravity model option flag. |
| `NPC(17)` | integer | 0 | Weight jettison option flag based FMASST. |
| `NPC(18)` | integer | 0 | Trajectory termination flag. |
| `NPC(19)` | integer | 1 | Flag to control printing of input conditions for each phase. |
| `NPC(20)` | integer | 0 | Flag to specify the type of special integration step size (DT) prediction to be used. |
| `NPC(21)` | integer | 0 | Flag to indicate the method by which flowrate is to be computed for rocket engines. |
| `NPC(22)` | integer | 0 | Throttling parameter input option flag. |
| `NPC(23)` | integer | 0 | Flag which controls the velocity margin calculations. |
| `NPC(24)` | integer | 0 | General integration variable flag. |
| `NPC(25)` | integer | 0 | Velocity loss calculation flag. |
| `NPC(26)` | integer | 0 | Special aeroheating calculations flag. |
| `NPC(27)` | integer | 0 | Activation flag for the option to integrate the flowrate of selected engines. |
| `NPC(28)` | integer | 0 | Tracking station option flag. |
| `NPC(29)` | integer | 0 | Analytical vacuum impact point calculation flag. |

**[p. 9.B.0.14, PDF 302]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `NPC(30)` | integer | 0 | Weight calculation option flag. |
| `NPC(31)` | integer | 0 | A flag to activate the vernal equinox, sun-shadow and sun angle option. |
| `NPC(32)` | integer | 0 | The parachute drag option flag. |
| `NPC(I)`, I=33,35 | integer | 0 | Not used. |
| `NSPEC(J)`, J=1,5 | integer | 0 | The array of input flags for use in the special calculations routine (CALSPEC). |
| `NTIMES` | integer | 0 | The number of times to repeat the event being input. The event must be a roving event, i.e., EVENT(2)=1, and ROVET must be input. |
| `OMEGA` | rad/sec | 7.29211E-5 | Rotation rate of the attracting planet. |
| `PARIF(I)`, I=1,3 | decimal | 0.0 | The parachute inflation factor for parachute I. If PARIF(I) = 0.0, then DIARP(I) = 0.0. |
| `PERTS(I)`, I=1,4 | decimal | 1.0E-4 | Perturbation size for the independent steering variables. |
| `PGCLAT` | deg | 0. | Initial geocentric latitude of perigee. Measured positive in the northern hemisphere. Used if NPC(3)=5. |
| `PGCLTT` | deg | 0. | The geocentric latitude of perigee of the target vehicle. Used if MVEHF(2)=3. |
| `PINC` | sec | 0. | Print interval. |
| `PRNC` | sec | 1HU | Profile tape write interval. |
| `PRNT(I)`, I=1,198 | Hollerith | 0. | Print variable names. |

> **Note:** `1HU` is a Hollerith constant, the letter U. The program uses it as the mark for "not input" (`NULL` in the programmer's manual, p. V-14, PDF 234).

**[p. 9.B.0.15, PDF 303]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `PWPROP` | lb (N) | 0. | The value of the propellant consumed by the engines specified by IWPF(I). |
| `RE` | ft (m) | 20925741. | Equatorial radius of the attracting planet. |
| `RHOSL` | slugs/ft³ (kg/m³) | 0.0023769 | Sea level density used in computing Chapman's heating rate. Used if NPC(15)=1,3,4. |
| `RN` | ft (m) | 1.0 | Nose radius used in computing Chapman heating rate. Used if NPC(15)=1,3,4. |
| `ROLARG`, `PITARG`, `YAWARG` | Hollerith | TIMES | The names of the variables to be used as arguments in the cubic polynomials for roll, pitch, and yaw. Used if IGUID(1)=-1,1,2. |
| `ROLI`, `YAWI`, `PITI` | deg | 0. | The initial values of the inertial Euler attitude angles of the vehicle with respect to the launch pad (L) coordinate system. |
| `ROLPC(I)`, `PITPC(I)`, `YAWPC(I)`, I=1,4 | decimal | 0. | Roll, pitch, and yaw angle polynomial coefficients, respectively. Used if IGUID(1)=-1,1 or 2. |
| `ROVET(I)`, I=1,10 | decimal | 0.0 | The input array containing the values of the criteria variable at which the repeating roving events are to occur. |
| `RP` | ft (m) | 20855590. | Polar radius of the attracting planet. Used if NPC(16)=0. |
| `SPECI(J)`, J=1,9 | decimal | 0. | The constant valued input variables for use in the special calculations routine (CALSPEC). |
| `PSL` | lb/ft² (N/m²) | varies based on NPC(5) | Sea level atmospheric pressure used in computing jet engine thrust and flowrate. |

**[p. 9.B.0.16, PDF 304]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `SREF` | ft² (m²) | 0. | The aerodynamic reference area used to compute the aerodynamic forces when NPC(8)=1,2 and the moments if NPC(8)=1,2 and NPC(10)=1,2,3. |
| `TIME` | sec | 0. | The initial value of trajectory time. |
| `TIMREF` | decimal | 0. | The reference time to be used for the inertial range calculations. Used if NPC(12)=2. |
| `TIMRF(J)`, J=1,4 | sec | 0. | Time reference J. |
| `TITLE(I)`, I=1,10 | Hollerith | 0. | A 10 word title to be used for problem/phase identification. |
| `TOL` | same as the criteria variable | 1.E-6 | The desired accuracy tolerance for the specified criteria variable (CRITR). |
| `TRKGLT(I)`, I=1,5 | decimal | 0. | The geodetic latitude of tracker I. Measured positive if in the northern hemisphere. Used if NPC(28)=1,2,3. |
| `TRKHIT(I)`, I=1,5 | decimal | 0. | The height of tracker I above the oblate planet. Used if NPC(28)=1,2,3. |
| `TRKLON(I)`, I=1,5 | decimal | 0. | The longitude of tracker I measured positive east of the Greenwich meridian. Used if NPC(28)=1,2,3. |
| `TRKNAM(I)`, I=1,5 | Hollerith | 0 | The name of tracker I. This is a 10 character identification which is printed with the tracker print block. Used if NPC(28)=1,2,3. |
| `TRPM` | sec | 0. | The time of reference past midnight. This is usually the launch time for ascent problems or the time of epoch for rendezvous problems. |

> **Note:** The units of the tracker positions are printed as "decimal", without the actual unit.

**[p. 9.B.0.17, PDF 305]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `TRUAN` | deg | 0. | Initial true anomaly. Used if NPC(3)=5. |
| `TRUANT` | deg | 0. | The true anomaly of the target vehicle. Used if MVEHF(2)=3. |
| `TSL` | °R (K) | varies based on NPC(5) | Sea level atmospheric temperature used in computing jet engine thrust and flowrate. |
| `US(I)`, I=1,4 | decimal | 0. | The initial guess for the values of the independent steering variables. |
| `VALUE` | decimal | 1.E10 | The value of the criteria variable (CRITR) at which the event is to occur. |
| `VELA` | ft/sec (m/s) | 0. | Initial atmospheric relative velocity. Used if NPC(3)=3. |
| `VELI` | ft/sec (m/s) | 0. | Initial value of inertial velocity. Used if NPC(3)=2. |
| `VELR` | ft/sec (m/s) | 0. | Initial relative velocity. Used if NPC(3)=4. |
| `VINFI` | n/d | 0.007 | Inviscid value of rarefaction parameter. Used if NPC(8)=4. |
| `VXI(J)`, J=1,3 | ft/sec (m/s) | 0. | The initial values of the inertial velocity vector components along the XI, YI, and ZI axes. Used if NPC(3)=1. |
| `VXIT(I)`, I=1,3 | ft/sec (m/s) | 0. | The ECI velocity components of the target vehicle. Used if MVEHF(2)=0,2. |
| `WEICON` | lb (N) | 0. | The initial value of the amount of propellant consumed. |
| `WGTSG` | lb (N) | 0. | The vehicle gross weight (excluding WPLD) at the beginning of the phase in which WGTSG is input. |

**[p. 9.B.0.18, PDF 306]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `WJETT` | lb (N) | 0. | The weight to be jettisoned at the beginning of the phase in which WJETT is input. |
| `WPLD` | lb (N) | 0. | The payload weight. |
| `WPROPI` | lb (N) | 0. | The initial weight of propellant. |
| `XI(J)`, J=1,3 | ft (m) | 0. | The initial vehicle position vector components along the XI, YI, and ZI axes. Used if NPC(4)=1. |
| `XIT(I)`, I=1,3 | ft (m) | 0. | The ECI position components of the target vehicle. Used if MVEHF(2)=0,2. |
| `XMAX(I)`, I=1,10 | decimal | -1.0E20 | The initial value of XMAX(I). |
| `XMIN(I)`, I=1,10 | decimal | +1.0E20 | The initial value of XMIN(I). |
| `YAWR`, `PITR`, `ROLR` | deg | 0. | The initial values of the relative Euler angles of the vehicle with respect to the local geographic (G) coordinate system. |
| `YXMN(I)`, I=1,10 | decimal | +1.0E20 | The initial value of YXMN(I). |
| `YXMX(I)`, I=1,10 | decimal | -1.0E20 | The initial value of YXMX(I). |

## Namelist TBLMLT

Section 6.C: multipliers of the tables. Section 9 does not list them.

**[p. 6.C.0.1, PDF 239]**

Each table has a numeric multiplier with the default 1.0. Its name is the name of the table with M in place of the last T: the multiplier of `PREST` is `PRESM`.

Some aerodynamic tables also have a mnemonic multiplier, the Hollerith name of an output variable. The value from the table is multiplied by this variable. `ONE` means that the value is used as it is.

| Table | Name | Default | Probable value if constant valued or monovariant tables are input |
|---|---|---|---|
| `CADPT` | `CADPNM` | DFLP | DFLP |
| `CADYT` | `CADYNM` | DFLY | DFLY |
| `CAT` | `CANM` | ONE | ALPHA or ALPTOT |
| `CDDPT` | `CDDPNM` | DFLP | DFLP |
| `CDDYT` | `CDDYNM` | DFLY | DFLY |
| `CDT` | `CDNM` | ONE | ALPHA |
| `CLDPT` | `CLDPNM` | DFLP | DFLP |
| `CLT` | `CLNM` | ONE | ALPHA |
| `CMAT` | `CMANM` | ONE | ALPHA |
| `CMDPT` | `CMDPNM` | DFLP | DFLP |
| `CNAT` | `CNANM` | ONE | ALPHA |
| `CNDPT` | `CNDPNM` | DFLP | DFLP |
| `CWBT` | `CWBNM` | ONE | BETA |
| `CWDYT` | `CWDYNM` | DFLY | DFLY |
| `CYBT` | `CYBNM` | ONE | BETA |
| `CYDYT` | `CYDYNM` | DFLY | DFLY |

## Namelist TAB

Section 9.C: tables. Each table is the input `TABLE` of its own namelist TAB: name, type, names of the arguments, number of values, type of interpolation, then the values. Tables are constant or have one, two or three arguments; the interpolation is linear or cubic, and step tables are possible with one argument. The layout is described in section 6.D (pp. 6.D.0.1 to 6.D.0.6, PDF 241 to 246; PDF 245 and 246 are swapped).

> **Note:** PDF 309 and 310 are swapped. The tables below follow the page numbers of the manual.

**[p. 9.C.0.1, PDF 307]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `AEIT`, I=1,15 | ft² (m²) | 0. | Table of exit area for engine I when using rocket engines, i.e., if NPC(9)=1. |
| `ALPHAT`, `BETAT`, `BANKT` | deg | 0. | Tables of angle of attack, sideslip, and bank. Used if IGUID(1)=0, and IGUID(3)=2. |
| `ATEMT` | °R (K) | 0. | Atmospheric temperature table. Used if NPC(5)=1. |
| `AZWT` | deg | 0. | Wind azimuth table. Used in conjunction with VWT when NPC(6)=1. |
| `CADPT`, `CADYT` | per deg | 0. | Tables of incremental aerodynamic axial force coefficients due to flap deflections. Used in the aerodynamic force equations if NPC(8)=1 and in the static trim equations if NPC(10)=1,2,3. |
| `CAIOT` | n/d | 0. | Table of inviscid axial coefficient at maximum L/D. Used if NPC(8)=4. |
| `CAOT` | n/d | 0. | Axial force coefficient table for zero alpha. Used if NPC(8)=1. |
| `CAT` | n/d | 0. | Axial force coefficient table. Used if NPC(8)=1. |
| `CDDPT`, `CDDYT` | per deg | 0. | Tables of incremental aerodynamic drag force coefficients due to flap deflections. Used in the aerodynamic force equations if NPC(8)=2 and in the static trim equations if NPC(10)=1,2,3. |

**[p. 9.C.0.2, PDF 308]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `CDOT` | n/d | 0. | Drag force coefficient table for zero alpha. Used if NPC(8)=2. |
| `CDPIT`, I=1,3 | n/d | 0.0 | The drag coefficient table for parachute I. |
| `CDT` | n/d | 0. | Drag force coefficient table. Used if NPC(8)=2. |
| `CLDPT` | per deg | 0. | Table of incremental aerodynamic lift force coefficient due to the flap deflection in pitch. Used in the aerodynamic force equations if NPC(8)=2 and in the static trim equations if NPC(10)=1,2,3. |
| `CLOT` | n/d | 0. | Lift force coefficient table for zero alpha. Used if NPC(8)=2. |
| `CLT` | n/d | 0. | Lift force coefficient table. Used if NPC(8)=2. |
| `CMAT`, `CWBT` | n/d | 0. | Tables of aerodynamic pitching and yawing moment coefficients. Used in the static trim equations, i.e., if NPC(10)=1,2,3. |
| `CMDPT`, `CWDYT` | per deg | 0. | Tables of incremental aerodynamic pitching and yawing moment coefficients due to flap deflections. Used in the static trim equations, i.e., if NPC(10)=1,2,3. |
| `CMOT`, `CWOT` | n/d | 0. | Tables of aerodynamic pitching and yawing moment coefficients for zero alpha and beta. Used in the static trim equations, i.e., if NPC(10)=1,2,3. |

**[p. 9.C.0.3, PDF 310]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `CNAT` | n/d | 0. | Normal force coefficient table. The normal force coefficient slope can be input as CNAT if the mnemonic multiplier CNANM = 5HALPHA, is input in namelist TBLMLT. Used if NPC(8)=1. |
| `CNDPT` | per deg | 0. | Table of incremental aerodynamic normal force coefficient due to the flap deflection in pitch. Used in the aerodynamic force equations if NPC(8)=1 and in the static trim equations if NPC(10)=1,2,3. |
| `CNOT` | n/d | 0. | Normal force coefficient table for zero alpha. Used if NPC(8)=1. |
| `CST` | ft/sec (m/s) | 0. | Speed of sound table. Used if NPC(5)=1. |
| `CYBT` | n/d | 0. | Side force coefficient table. The side force coefficient slope can be input as CYBT if the mnemonic multiplier CYBNM = 4HBETA, is input in namelist TBLMLT. |
| `CYDYT` | per deg | 0. | Table of incremental aerodynamic side force coefficient due to the flap deflection in yaw. Used in the aerodynamic force equations and in the static trim equations if NPC(10)=1,2,3. |
| `CYOT` | n/d | 0. | Side force coefficient table for zero beta. |
| `DENKT` | decimal | 0. | A density multiplier table which is used to simulate density dispersions. The density from the atmosphere model being used will be multiplied by the table look-up value of DENKT which must be input as the desired decimal percentage change in density: DENS = DENS\*(1.0 + DENKT). |

**[p. 9.C.0.4, PDF 309]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `DENST` | slugs/ft³ (kg/m³) | 0. | Atmospheric density table. Used if NPC(5)=1. |
| `ETAT` | n/d | 0. | Table of the throttling parameter. Used if NPC(22)=2. |
| `FLJT`, J=1,2,3 | same as the variable in MONF(J) | 0. | The value of the boundary of the functional inequality as a function of the table argument. |
| `FMASST` | decimal | 0. | A table which is used in conjunction with NPC(17) to determine the value of WJETTM. |
| `GDFIT`, I=1,3 | decimal | 0. | The desired profile for the variable specified by DGF(I), I=1,3, when using the linear feedback guidance option. |
| `GENVIT`, I=1,2 | decimal | 0. | The tables used to calculate the generalized dependent variables DGENV, PGENV, RGENV, and SGENV. |
| `GNMXIT`, `GNMNIT`, I=1,3 | deg | 360., -360. | The maximum and minimum profiles for the commanded angle in channel I when using the linear feedback guidance option. |
| `GNOMIT`, I=1,3 | deg | 0. | The nominal profile for the commanded angle in channel I when using the linear feedback guidance option. |
| `HTRTT` | BTU/ft²-sec (W/m²) | 0. | The table of aeroheating rate as a function of the input arguments if NPC(15)=2, or a multiplier to be used in calculating heating rate if NPC(15)=3,4,5. |

**[p. 9.C.0.5, PDF 311]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `PIJT`, `YIJT`, J=1,15 | deg | 0. | Tables of the thrust vector incidence angles in pitch and yaw for engine J. |
| `PREST` | lb/ft² (N/m²) | 0. | Atmospheric pressure table. Used if NPC(5)=1. |
| `TVCIT`, I=1,15 | lb (N) | 0. | Vacuum thrust table for engine I when using rocket engines, i.e., if NPC(9)=1, or net thrust over the atmospheric pressure ratio when using jet engines, i.e., if NPC(9)=2. |
| `VWT` | ft/sec (m/s) | 0. | Wind speed table. Used in conjunction with AZWT when NPC(6)=1. |
| `VWUT`, `VWVT`, `VWWT` | ft/sec (m/s) | 0. | Tables of wind speed components in the north, east, and vertical directions. Used if NPC(6)=2. |
| `WDIT`, I=1,15 | lb/sec or lb/sec/lb (N/s or N/s/N) | 0. | Flowrate table for engine I when using rocket engines, i.e., if NPC(9)=1 and NPC(21)=0. Or specific fuel consumption when using jet engines, i.e., if NPC(9)=2. |
| `WGTJT`, J=1,2 | lb (N) | 0. | Tables used to compute weight when NPC(30)=1. |
| `WGTDJT`, J=1,2 | lb/sec (N/s) | 0. | Tables used to compute flow rate when NPC(30)=2. |
| `WUAIT`, I=1,2 | lb/ft² (N/m²) | 0. | Tables of weight per unit area. Two tables are provided to enable two materials of different density to be considered. The table to be used for each panel is specified by the input variable ITAP(I) in namelist GENDAT. Used if NPC(26)=1. |

**[p. 9.C.0.6, PDF 312]**

| Name | Unit | Default | Meaning |
|---|---|---|---|
| `XCGT`, `YCGT`, `ZCGT` | ft (m) | 0. | Tables of center-of-gravity location along the XBR, YBR, and ZBR axes, respectively, when using the static trim option, i.e., if NPC(10)=1,2,3. |
| `XREFT`, `YREFT`, `ZREFT` | ft (m) | 0. | Tables of the aerodynamic reference (or center-of-pressure) location along the XBR, YBR, and ZBR axes, respectively, when using the static trim option, i.e., if NPC(10)=1,2,3. |
| `YAWT`, `PITT`, `ROLT` | deg | 0. | Tables of yaw, pitch, and roll angles. Used if IGUID(1)=1,2 and IGUID(4)=2. |
| `ZLALPT` | deg | 0. | Zero-lift angle of attack table. Used if NPC(8)=4. |

## Values of the flags

From chapters 4 to 6, shortened. If a flag is not listed here, the manual gives no values for it.

### Namelist SEARCH

| Name | Values | Page |
|---|---|---|
| `IDEB` | **0:** print only the iteration summaries.<br>**1:** print the central processor (CP) time required for each trajectory, the trial step summaries, and the iteration summaries. | 5.E.0.1, PDF 75 |
| `IDEPVR(I)` | **0:** equality constraint.<br>**1:** inequality constraint with an upper bound.<br>**-1:** inequality constraint with a lower bound. | 5.B.0.1, PDF 53 |
| `IFDEG(I)` | **0:** no correction made.<br>**1:** if ABS(E(I)) is greater than 180.0, set E(I) = E(I) plus or minus 180.0. | 5.B.0.2, PDF 54 |
| `IFRUNF(J)` | Not input or zero: the previous run number will be used in conjunction with NXTRUN. | 4.B.0.3, PDF 37 |
| `IOFLAG` | Input/output units.<br>**0:** English/English.<br>**1:** English/metric.<br>**2:** metric/English.<br>**3:** metric/metric. | 4.A.0.2, PDF 34 |
| `IPRO` | **-1:** only print the final trajectory generated during targeting/optimization.<br>**0:** same as -1, and first nominal.<br>**1:** same as -1, and all nominals.<br>**2:** print all trajectories (nominals, perturbed, and trial steps). | 4.A.0.2, PDF 34 |
| `LISTIN` | **-1:** no summary.<br>**0:** table summary only.<br>**1:** table and namelist summary.<br>**2:** namelist summary only. | 4.A.0.2, PDF 34 |
| `MODEW` | **0:** use input weighting, WU(I).<br>**1:** automatic control weighting, WU(I) = 1.0/U(I). | 5.A.0.3, PDF 51 |
| `MULTRF` | **1:** the input data for this run is the data for the first run plus all input changes for this and all previous runs.<br>**2:** the data for the first run plus only the input changes for this run.<br>**3:** this run is a completely independent run. | 4.B.0.3, PDF 37 |
| `NPAD(1)` | Increasing the value causes PERT(I) to become larger, decreasing it causes PERT(I) to become smaller. The option is disabled if NPAD(1) is input greater than 15. | 5.B.0.2, PDF 54 |
| `NXTRUN` | **1:** proceed with this run only if any of the runs in the array IFRUNF(J) was successful.<br>**2:** proceed only if the first nominal trajectory on any of the runs in IFRUNF(J) failed.<br>**3:** proceed regardless of the success or failure of any of the runs in IFRUNF(J). | 4.B.0.4, PDF 38 |
| `OPT` | **0:** no optimization.<br>**-1:** minimize OPTVAR.<br>**+1:** maximize OPTVAR. | 5.C.0.1, PDF 57 |
| `SRCHM` | **0:** no search/optimization, ignore all search/optimization input.<br>**1:** steepest descent method to minimize P2.<br>**2:** conjugate gradient method to minimize P2.<br>**3:** Davidon method to minimize P2.<br>**4:** projected gradient method to minimize P2; if OPT is nonzero, OPTVAR will be optimized subject to P2 less than P2MIN. This technique (4) should be used for all search/optimization. | 5.D.0.14, PDF 72 |

### Runs, phases and events

| Name | Values | Page |
|---|---|---|
| `ENDJOB`, `ENDPHS`, `ENDPRB` | **0:** not the end.<br>**1:** end of the job, phase or problem being input (required for each job, phase, problem). The index lists them as inputs of all namelists. | 6.A.6.6, PDF 115<br>6.A.6.7, PDF 117 |
| `EVENT(1)` | XXX.000: primary event. XXX.X00: secondary event. | 6.A.6.5, PDF 116 |
| `EVENT(2)` | **0:** non-roving (ordered) event.<br>**1:** primary roving event. | 6.A.6.5, PDF 116 |
| `MDL` | **1:** ignore the sign of the derivative.<br>**2:** initiate the event only if the derivative of CRITR is positive.<br>**3:** only if the derivative of CRITR is negative. | 6.A.6.5, PDF 116 |
| `NTIMES` | **0:** do not repeat the event. Positive number: repeat the event NTIMES using option 1 of ROVET. Negative number: repeat the event NTIMES using option 2 of ROVET. | 6.A.6.5, PDF 116 |
| `ROVET(I)` | Option 1: ROVET(1) = X, ROVET(2) = DX, where X is the value of CRITR on the first occurrence and X + N\*DX the value on the N-th repetition. Option 2: ROVET(I) is the value of CRITR for the I-th occurrence, up to ROVET(NTIMES+1); limited to 9 repetitions. | 6.A.6.5, PDF 116<br>6.A.6.6, PDF 115 |
| `MVEHF(1)` | **0:** single vehicle option.<br>**1:** two vehicle option. | 4.C.0.1, PDF 39 |
| `MVEHF(2)` | Input of the target vehicle.<br>**0:** ECI position and velocity components XIT(I), VXIT(I).<br>**1:** target centered delta ECI components DXI(I), DVXI(I).<br>**2:** ECI components of the target vehicle XIT(J), VXIT(J) and target centered relative components of the pursuer DXRT(J), DVXRT(J).<br>**3:** orbit parameters INCT, ALTPT, ALTAT, TRUANT, ARGPT, LANT, and PGCLTT. | 4.C.0.1, PDF 39 |

### Program control array NPC

| Name | Values | Page |
|---|---|---|
| `NPC(1)` | Conic.<br>**0:** do not calculate conic parameters.<br>**1:** calculate at the end of each integration step but do not print the conic block.<br>**2:** calculate and print only at phase changes.<br>**3:** calculate at the end of each integration step and print with each printout. | 6.A.5.1, PDF 107 |
| `NPC(2)` | Integration method.<br>**1:** fourth order Runge-Kutta.<br>**2:** variable step/order predictor-corrector.<br>**3:** Laplace conic integration (spherical planet, J2, J3, J4 zero).<br>**4:** Encke's method (oblate planet).<br>**5:** eighth order Runge-Kutta.<br>**6:** Encke's method applied to eighth order Runge-Kutta. | 6.A.15.1, PDF 139<br>6.A.15.2, PDF 140 |
| `NPC(3)` | Initial velocity.<br>**1:** Earth centered inertial components VXI(J).<br>**2:** inertial, local horizontal (G) frame: GAMMAI, VELI, AZVELI.<br>**3:** atmospheric relative, G frame: GAMMAA, VELA, AZVELA.<br>**4:** Earth relative, G frame: GAMMAR, VELR, AZVELR.<br>**5:** orbital parameters INC, ALTP, ALTA, TRUAN, ARGP, LAN, and PGCLAT (NPC(4) is not used). | 6.A.12.1, PDF 131 |
| `NPC(4)` | Initial position.<br>**1:** Earth centered inertial components XI(J).<br>**2:** spherical coordinates: GCLAT or GDLAT, LONG or LONGI, ALTITO or GCRAD. | 6.A.12.1, PDF 131 |
| `NPC(5)` | Atmosphere.<br>**0:** none.<br>**1:** general atmosphere using input tables PREST, ATEMT, CST, DENST and constants ATMOSK(I).<br>**2:** 1962 standard atmosphere.<br>**3:** 1963 Patrick AFB atmosphere. | 6.A.4.1, PDF 103 |
| `NPC(6)` | Winds.<br>**0:** none.<br>**1:** tables of wind speed (VWT), wind azimuth (AZWT), and vertical component (VWWT).<br>**2:** tables of northerly (VWUT), easterly (VWVT), and vertical (VWWT) components. | 6.A.4.1, PDF 103 |
| `NPC(7)` | **0:** no acceleration limit.<br>**1:** limit acceleration to ASMAX by calculating the required throttle parameter (ETAL). | 6.A.18.1, PDF 149 |
| `NPC(8)` | Aerodynamic coefficients.<br>**0:** none.<br>**1:** tables of axial (CAOT, CAT), normal (CNOT, CNAT), and side force (CYOT, CYBT) coefficients.<br>**2:** drag (CDOT, CDT), lift (CLOT, CLT), and side force (CYOT, CYBT).<br>**4:** same as 2, except that viscous corrections are added to CL and CD. | 6.A.1.1, PDF 91 |
| `NPC(9)` | Propulsion.<br>**0:** no thrust.<br>**1:** NENG rocket engines: TVCIT and either WDIT or ISPV(I), based on NPC(21).<br>**2:** NENG jet engines: TVCIT and WDIT.<br>**3:** instantaneous delta velocity addition using DVIMAG and ISPV.<br>**4:** instantaneous delta velocity addition using WPROPI and ISPV. | 6.A.18.1, PDF 149 |
| `NPC(10)` | Static trim.<br>**0:** none.<br>**1:** in pitch only.<br>**2:** in yaw only.<br>**3:** in both pitch and yaw. | 6.A.21.1, PDF 161 |
| `NPC(11)` | **0:** no functional inequality constraints.<br>**1:** compute the functional inequality constraints FVALI, I=1,2,3, based on the table input of the inequality boundary (FLIT, I=1,2,3). | 6.A.7.1, PDF 119 |
| `NPC(12)` | Crossrange (CRRNG) and downrange (DWNRNG).<br>**0:** do not calculate.<br>**1:** based on relative great circles.<br>**2:** based on inertial great circles.<br>**3:** relative to the ground track of the reference circular orbit defined by ALTREF and AZREF.<br>**4:** zero out CRRNG and compute DWNRNG using the Breguet range equation for cruise flight. | 6.A.19.1, PDF 157 |
| `NPC(13)` | Remaining propellant (WPROP).<br>**0:** do not jettison.<br>**1:** jettison at the beginning of the current phase.<br>**2:** save the amount remaining at the end of the previous phase to be jettisoned at a later time.<br>**3:** jettison the amount saved by NPC(13)=2. | 6.A.24.1, PDF 171 |
| `NPC(14)` | **0:** no hold down.<br>**1:** integrate the equations of motion based on holding the vehicle down.<br>**2:** horizontal takeoff model. | 6.A.11.1, PDF 129 |
| `NPC(15)` | Aeroheating rate.<br>**0:** do not calculate.<br>**1:** HEATRT and TLHEAT using Chapman's equation for stagnation point heating.<br>**2:** heating rate from the table HTRTT.<br>**3:** product of options 1 and 2.<br>**4:** only turbulent heating rate (HTURBD) and heat (HTURB), with HTRTT as a multiplier.<br>**5:** both HEATRT and HTURBD as in options 3 and 4.<br>**6:** HEATRT as the maximum centerline heat rate. | 6.A.2.1, PDF 97 |
| `NPC(16)` | Gravity.<br>**0:** oblate planet, input J2, J3, J4, RE, RP, MU, and OMEGA.<br>**1:** spherical planet of radius RE, input RE and MU. | 6.A.10.1, PDF 127 |
| `NPC(17)` | **0:** not used.<br>**1:** WJETTM = WPROPI/FMASST - WPROPI.<br>**2:** set WJETT equal to WJETTM.<br>**3:** set WJETTM equal to the table look-up of FMASST. | 6.A.24.2, PDF 172 |
| `NPC(18)` | **0:** do not terminate the trajectory.<br>**1:** terminate the trajectory upon reaching the current event. | 6.A.6.7, PDF 117 |
| `NPC(19)` | **0:** do not print input condition summaries.<br>**1:** print them for each phase. | 6.A.16.2, PDF 143 |
| `NPC(20)` | **0:** none.<br>**1:** use the argument values of the monovariant tables which have TABLE(2)=-1 as integration times. The arguments of these tables must be a time parameter. | 6.A.15.2, PDF 140 |
| `NPC(21)` | Flowrate of rocket engines.<br>**0:** table look-up of WDIT.<br>**1:** compute from vacuum thrust and vacuum specific impulse ISPV(I). | 6.A.18.2, PDF 150 |
| `NPC(22)` | Throttling parameter (ETA).<br>**0:** cubic polynomial with the value of ETA at the time of the request as constant term, coefficients ETAPC(I), I=2,4.<br>**1:** same, but the constant term is ETAPC(1).<br>**2:** table ETAT.<br>**3:** piecewise linear function, reaching DETA at the event DESNE; the initial value is input as ETA. | 6.A.18.2, PDF 150 |
| `NPC(23)` | Velocity margin DVMAR.<br>**0:** do not compute.<br>**1:** DVEXS = DVMAR - DVMARR.<br>**2:** the same with DVMARR = DVPCT\*SQRT(SSVIDL + (VIDEAL - SIDEAL)\*\*2).<br>**3:** DVEXS = DVMAR - SQRT(SSVIDL + DVMARR\*\*2). | 6.A.26.1, PDF 177<br>6.A.26.2, PDF 178 |
| `NPC(24)` | **0:** not used.<br>**1:** integrate the variables specified by GDERV(I), I=1,10, to form the integrals GINTJ, J=1,10. | 6.A.9.1, PDF 125 |
| `NPC(25)` | Velocity losses.<br>**0:** do not calculate.<br>**1:** calculate VIDEAL, DLR, TVLR, ATL, and GLR but do not print the block.<br>**2:** same, print only at phase changes.<br>**3:** same, print at each print time. | 6.A.25.1, PDF 175 |
| `NPC(26)` | **0:** no special aeroheating calculations.<br>**1:** ten panel vehicle model based on heating ratios referenced to TLHEAT obtained using NPC(15).<br>**2:** special aeroheating indicators for launch vehicle ascent: stagnation point (AHI), bottom (HTBT), top (HTTP), right (HTRT), and left side (HTLF). | 6.A.2.1, PDF 97<br>6.A.2.2, PDF 98 |
| `NPC(27)` | **0:** inactive.<br>**1:** active; IWPF(I) must also be input. | 6.A.18.3, PDF 151 |
| `NPC(28)` | Tracking stations.<br>**0:** do not use.<br>**1:** compute for as many as 5 stations at the end of each integration step.<br>**2:** compute only at phase changes and print the block.<br>**3:** compute at the end of each integration step and print with each regular printout. | 6.A.23.1, PDF 167 |
| `NPC(29)` | Vacuum impact points.<br>**0:** do not compute.<br>**1:** at the end of each integration step.<br>**2:** only at phase changes, with print block.<br>**3:** at the end of each integration step, with print block at each regular printout. | 6.A.3.1, PDF 101 |
| `NPC(30)` | **0:** do not use.<br>**1:** WEIGHT = WGT1T + WGT2T.<br>**2:** WDOT = WGTD1T + WGTD2T. | 6.A.27.1, PDF 181 |
| `NPC(31)` | **0:** do not activate.<br>**1:** activate the vernal equinox, sun-shadow and sun angle option. | 6.A.28.2, PDF 184 |
| `NPC(32)` | Parachute drag.<br>**0:** do not compute.<br>**1:** compute with VELAP = VELA at the beginning of the current phase.<br>**2:** compute with VELAP = current value of VELA. | 6.A.29.2, PDF 188 |

### Guidance (steering)

| Name | Values | Page |
|---|---|---|
| `IGUID(1)` | **-1:** inertial body rate polynomials, see IGUID(5) and IGUID(12).<br>**0:** angle of attack, sideslip, and bank, see IGUID(2), IGUID(3) or IGUID(6) to IGUID(8).<br>**1:** inertial Euler angles ROLI, YAWI, PITI with respect to the L frame, see IGUID(2), IGUID(4) or IGUID(9) to IGUID(11).<br>**2:** relative Euler angles YAWR, PITR, ROLR with respect to the G frame, see also IGUID(13). | 6.B.1.1, PDF 193<br>6.B.2.4, PDF 200<br>6.B.3.4, PDF 208<br>6.B.4.4, PDF 216 |
| `IGUID(2)` | **0:** calculate all attitude angles based upon the same type of functional relationship.<br>**1:** calculate each attitude angle separately as specified by IGUID(6) to IGUID(8) or IGUID(9) to IGUID(11). It is not possible to intermix ALPHA, BETA, and BNKANG with yaw, pitch, and roll. | 6.B.2.4, PDF 200 |
| `IGUID(3)` | ALPHA, BETA, BNKANG.<br>**0:** third order polynomials with the constant terms set equal to the current values.<br>**1:** same, but the constant terms are the input values.<br>**2:** tables ALPHAT, BETAT, BANKT.<br>**3:** piecewise linear functions of the CRITR variable at the events DESN(I).<br>**4:** linear feedback to make the variable specified by DGF(I) follow the profile GDFIT.<br>**5:** same as 0, but the constant terms are the desired incremental values. | 6.B.2.5, PDF 201 |
| `IGUID(4)` | Yaw, pitch, roll.<br>**0:** third order polynomials with the constant terms set equal to the current values of YAWR, PITR, ROLR or YAWI, PITI, ROLI.<br>**1:** same, but the constant terms are the input values.<br>**2:** tables YAWT, PITT, ROLT.<br>**3:** piecewise linear functions of the CRITR variable at the events DESN(1), DESN(2), DESN(3).<br>**4:** linear feedback to make the variable specified by DGF(I) follow the profile GDFIT.<br>**5:** same as 0, but the constant terms are the desired incremental values. | 6.B.3.4, PDF 208<br>6.B.3.5, PDF 209 |
| `IGUID(5)` | Polynomials.<br>**1:** ROLBD, PITBD, YAWBD.<br>**2:** BNKDOT, PITBD, YAWBD.<br>**3:** ROLBD, ALPDOT, YAWBD.<br>**4:** ROLBD, PITBD, BETDOT.<br>**5:** BNKDOT, ALPDOT, YAWBD.<br>**6:** ROLBD, ALPDOT, BETDOT.<br>**7:** BNKDOT, PITBD, BETDOT.<br>**8:** ALPDOT, BETDOT, BNKDOT.<br>**9:** YAWRD, PITRD, ROLRD.<br>**10:** ROLBD and YAWBD, with ALPDOT computed to drive ALPHA to DALPHA at the beginning of the next primary phase. | 6.B.1.2, PDF 194 |
| `IGUID(6)`, `IGUID(7)`, `IGUID(8)` | ALPHA, BETA, BNKANG separately.<br>**0 to 5:** same as when IGUID(3) = 0 to 5. | 6.B.2.6, PDF 202 |
| `IGUID(9)`, `IGUID(10)`, `IGUID(11)` | Yaw, pitch, roll separately.<br>**0 to 5:** same as when IGUID(4) = 0 to 5. | 6.B.3.5, PDF 209<br>6.B.3.6, PDF 210 |
| `IGUID(12)` | **1:** initialize body rates using ALPHA, BETA, and BNKANG.<br>**2:** using ROLI, YAWI, and PITI. | 6.B.1.2, PDF 194 |
| `IGUID(13)` | Reference from which YAWR is measured clockwise.<br>**1:** geographic north.<br>**2:** the atmospheric relative velocity vector azimuth angle.<br>**3:** the inertial velocity vector azimuth angle. | 6.B.4.6, PDF 218 |
| `IGUID(14)` | **0:** do not use.<br>**1:** general open loop guidance programmed in subroutine OLGM.<br>**2:** general closed loop guidance programmed in subroutine CLGM. | 6.B.6.2, PDF 226<br>6.B.8.2, PDF 230 |
| `IGUID(15)` | **0:** do not use.<br>**1:** general open loop guidance override model in subroutine OLGOM. | 6.B.7.2, PDF 228 |
| `IDGF(I)` | **0:** do not initialize channel I.<br>**1:** initialize channel I (whenever a different function DGF is input for that channel). | 6.B.2.7, PDF 203 |
| `DGF(I)` | Channel 1 corresponds to ALPHA or yaw, channel 2 to BETA or pitch, channel 3 to BNKANG or roll. | 6.B.2.7, PDF 203 |
| `IGF(1)`, `IGF(2)` | For the open loop approximation to linear sine. IGF(1) = 0: do not initialize the pitch axis, 1: initialize it to the current program value. IGF(2) = 1: pitch plane steering only, 2: pitch and yaw plane steering. | 6.B.9.2, PDF 232 |
| `GVRI(1)` to `GVRI(5)` | For the open loop approximation to linear sine: ARO (FPSS), BR, ANO (FPSS), BN, and the desired rate limit. | 6.B.9.1, PDF 231<br>6.B.9.2, PDF 232 |
| `NDEPVS` | **0:** generalized acceleration steering is not active.<br>**1 to 4:** active with NDEPVS variables. | 6.B.10.2, PDF 235 |

### Other flags

| Name | Values | Page |
|---|---|---|
| `IDRGP(I)` | **0:** do not compute DRGPS(I).<br>**1:** DRGPS(I) = DRGPP(I). | 6.A.29.2, PDF 188 |
| `IENGA(J)` | **0:** use only the input throttle setting based on the value of NPC(22).<br>**1:** calculate the throttle setting required to limit the acceleration to ASMAX; NPC(7)=1 must also be input. | 6.A.18.4, PDF 152 |
| `IENGT(J)` | **0:** use only the input incidence angles from tables PIJT and YIJT.<br>**1:** calculate them from the static trim equations; NPC(10)=1,2,3 must also be input. | 6.A.21.2, PDF 162 |
| `IWPF(I)` | **0:** do not include engine I.<br>**1:** include engine I. | 6.A.18.4, PDF 152 |
| `JTKFLG(I)` | **0:** do not use tracker I.<br>**1:** use tracker I. | 6.A.23.1, PDF 167 |
| `NEQS(J)` | **-1:** lower bound.<br>**1:** upper bound. | 6.A.7.2, PDF 120 |
| `NEWSTG` | **0:** not the beginning of a new stage. Otherwise save VIDEAL as SIDEAL and set SSVIDL to:<br>**1:** SSVIDL + (VIDEAL - SIDEAL)\*\*2.<br>**2:** 0.0.<br>**3:** DVMARR\*\*2.<br>**4:** DVEXS\*\*2 if DVEXS > 0.0, else 0.0. | 6.A.26.1, PDF 177<br>6.A.26.2, PDF 178 |
| `PINC` | **0:** print at the end of each integration step. Otherwise a multiple of the integration interval (DT). | 6.A.16.2, PDF 143 |
| `PRNC` | **0:** write at the end of each integration step. Greater than zero: a multiple of DT. An input activates the profile tape. | 6.A.17.2, PDF 148 |

> **Doubtful:** The table on p. 6.A.26.2 (PDF 178) also allows `NPC(23)` = 4, but the text before it describes only 1 to 3.

## Defaults in the program listing

The programmer's manual prints the DATA statements which set the defaults (pp. III-18 to III-23, PDF 42 to 47, and pp. III-39 to III-46, PDF 63 to 70). It does not name every input. Where it does, it agrees with the lists above except for these inputs. The manual does not say which of the two is newer.

| Name | Utilization manual | Listing | Page of the listing |
|---|---|---|---|
| `DEPPH(I)` | 9000 | 900.0 | III-22, PDF 46 |
| `NPAD(1)`, `NPAD(2)`, `NPAD(3)` | 9.0, 4.0, 14.4494 | 10, 5, 10 | III-23, PDF 47 |
| `WU(I)` | 0.0 | 1.0 | III-23, PDF 47 |
| `LREF` | 0. | 1.0 | III-41, PDF 65 |
| `MAXITS` | 4 | 0 | III-39, PDF 63 |
| `WGTSG` | 0. | 1.E-10 | III-41, PDF 65 |
| `XMAX(I)`, `XMIN(I)` | -1.0E20, +1.0E20 | -1.0E10, 1.0E10 | III-39, PDF 63 |
| `TRKNAM(I)`, `TRKGLT(I)`, `TRKLON(I)`, `TRKHIT(I)` | 0 | Four stations are preset: PATRICK (28.22655, 279.40002, 49.0), CAPE KEN (28.41338, 279.40723, 34.0), GRAND BAHA (26.62278, 281.65167, 45.0), ALTANT FLD (34.8155, 283.64607, 22.0) | III-43, PDF 67 |

`GCLAT`, `GCRAD`, `LONG`, `LATREF`, `LATL`, `LONL`, `PSL` and `TSL` are set to 1HU ("not input") in the listing, which fits the lists: the program then uses the other input, or computes the value. In the same way, `DESN(I)` and `DESNE` are 0 in the listing, and the program then uses the next primary event.

The utilization manual also contradicts itself once: `ISPV(I)` is 1.0E11 in section 9.B, but the table on p. 6.A.26.2 (PDF 178) gives 0. for `ISPV(1)`. The listing has 1.E11.

## Differences to the index

The index of variables (section 10.B, pp. 10.B.0.1 to 10.B.0.18, PDF 347 to 364) marks `PJETTS` and `TVAC` as inputs. The text defines both as outputs, which the program calculates (p. 6.A.24.4, PDF 174, and p. 6.A.18.6, PDF 153), so they are not in the lists above.
