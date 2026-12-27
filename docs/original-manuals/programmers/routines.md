# Routines of POST

*From the programmer's manual: chapters III, IV and VI, pp. III-2 to VI-5 (PDF 26 to 249).*

A list of the Fortran routines of the original program: name, purpose, and the page with the description. Most routines of chapter III also have a flow chart on that page and the pages after it. The text is close to the original, but slightly shortened.

- **Names:** The letter O is printed as Ø in chapters III and IV, and is a plain O here. The arguments are given where the manual gives them.
- **Overlay:** The program is loaded in parts, called overlays, to save memory. The number shows which part a routine belongs to, and so roughly when it runs. It comes from the index in chapter VI (pp. VI-1 to VI-5, PDF 245 to 249); "-" means that the index does not contain the routine.

| Overlay | Main program | Task |
|---|---|---|
| (0,0) | MASTER | Always loaded: main program and matrix, vector and polynomial routines |
| (1,0) | READAT | Reads the inputs |
| (2,0) | TSPXM | Search and optimization, and routines used by all overlays below |
| (2,1) | DINPT | Reads the stored inputs of the current phase |
| (2,2) | PHZXMI | Initializes a phase |
| (2,3) | PHZXM | Integrates the equations of motion through a phase |
| (2,5) | DELTU | Direction of search |
| (2,6) | ITERO | Prints the iteration summary |

The order in which the routines call each other is on pp. II-6 to II-8 (PDF 14 to 16).

How to read the notes is described in the [README](../README.md).

## Program routines

Chapter III.

| Name | Purpose | Overlay | Page |
|---|---|---|---|
| `AERO` | Calculates the aerodynamic forces and moments in the body coordinate system. | (2,3) | III-2, PDF 26 |
| `AEROHI` | Calculates aeroheating indicators that are functions of angle of attack, sideslip, and Mach number. | (2,3) | III-3, PDF 27 |
| `AERO4` | Calculates the corrections to the lift and drag coefficients (DCLV and DCDV) to be applied to CL and CD to account for viscous interaction effects. | (2,3) | III-4, PDF 28 |
| `ANMPT` | Calculates the vacuum impact point of the vehicle and the oblate planet at the specified altitude (ALTIP). | (2,3) | III-5, PDF 29 |
| `ATMOS` | Determines which atmosphere model is to be used. | (2,0) | III-6, PDF 30 |
| `ATMOS1` | Computes the atmospheric parameters using generalized table lookups. | (2,0) | III-7, PDF 31 |
| `ATMOS2` | Computes the atmospheric parameters based on the 1962 U.S. Standard atmosphere model as a function of geopotential altitude. | (2,0) | III-8, PDF 32 |
| `ATMOS3` | Computes the atmospheric parameters based on the 1963 Patrick AFB atmosphere model. | (2,0) | III-10, PDF 34 |
| `AUXFM` | Calculates the auxiliary variables at the end of each integration step. | (2,3) | III-11, PDF 35 |
| `AUXFMI` | Initializes the auxiliary calculations. | (2,2) | III-13, PDF 37 |
| `BACKOI` | Computes the inertial Euler angles, given the LB matrix. | (2,0) | III-14, PDF 38 |
| `BACKOR` | Computes the relative Euler angles, given the GB matrix. | (2,0) | III-15, PDF 39 |
| `BLKDAT` | Not called explicitly, but presets all internal program values at load time. Certain of these values can be overridden later by input. With listing. | (0,0) | III-16, PDF 40 |
| `CALE` | Calculates the performance index (P1) and the error in the target variables (E(I)). | (2,0) | III-24, PDF 48 |
| `CALES` | Calculates the steering errors. | (2,3) | III-25, PDF 49 |
| `CALSPEC` | Blank routine to be used when special calculations of a temporary nature are required. Called at the end of each integration step from AUXFM. | (2,3) | III-26, PDF 50 |
| `CGM` | Contains the logic for the conjugate gradient method, a second-generation unconstrained optimization technique that has the stability of the steepest-descent method and the convergence properties of the second-order techniques. | (2,5) | III-27, PDF 51 |
| `CLGM` | Contains the executive logic for the closed-loop guidance routines. | (2,3) | III-28, PDF 52 |
| `CLSPFL (NENDFL)` | Closes out profile records and writes a physical end of file on the profile tape for each trajectory. | (2,0) | III-29, PDF 53 |
| `COMBIN` | Determines all combinations of the indices of the active constraints. These are used to determine if any constraints can be dropped, when the number of tight constraints exceeds the number of independent variables. | (2,5) | III-30, PDF 54 |
| `CONIC` | Calculates the Keplerian conic for either elliptic or hyperbolic orbits, based on the value of the orbital energy. | (2,3) | III-31, PDF 55 |
| `CONVO` | Converts the output variables from metric to English, or vice versa, as required. | (2,3) | III-32, PDF 56 |
| `CYCXM` | Performs program-cycling functions, which includes checking for any new phase. | (2,3) | III-33, PDF 57 |
| `CYCXMI` | Initializes the program at the beginning of each new cycle. | (2,2) | III-35, PDF 59 |
| `DATA` | Not called explicitly, but presets the program variables to their stored values at the time overlay (2,0) is called. With listing. | (2,0) | III-36, PDF 60 |
| `DELTU` | Main program of overlay (2,5). Determines the direction of search, based on the search/optimization mode selected by user input. | (2,5) | III-47, PDF 71 |
| `DERIV` | Updates the time references and calls the computational routines. | (2,3) | III-48, PDF 72 |
| `DERVI` | Initializes the time references and calls the routines to initialize the equations of motion. | (2,2) | III-49, PDF 73 |
| `DGAMLAM` | Computes the rate of change in path angle and azimuth relative to the atmosphere. | (2,3) | III-50, PDF 74 |
| `DGM (G)` | Computes the direction of search based on the Davidon deflected gradient method. Used to minimize a scalar-valued function whose gradient vector is given by G(I). | (2,5) | III-51, PDF 75 |
| `DGMP2` | Computes the direction of search for minimizing P2 via the Davidon variable metric method. | (2,5) | III-52, PDF 76 |
| `DICT` | Not called explicitly, but maps the variable names to core locations at the time overlay (1,0) is called. With listing. | (1,0) | III-53, PDF 77 |
| `DINPT` | Reads the previously stored input data from the disc and locates the data for the current phase. | (2,1) | III-65, PDF 89 |
| `DLOOK (NAME)` | Sets the core addresses of the variables (NAME) to be integrated into the integration list. | (2,2) | III-66, PDF 90 |
| `DPRNG` | Calculates the range based on the dot product of the initial position vector of the vehicle and the impact point vector with the oblate planet. | (2,3) | III-67, PDF 91 |
| `DROP` | Drops tight constraints. | (2,5) | III-68, PDF 92 |
| `DTMDL` | Checks the user-specified tables to ensure that the next integration step size is less than or equal to the next time point in any of the tables. | (2,3) | III-69, PDF 93 |
| `DVADDM` | Adds instantaneous delta inertial velocity at the beginning of any phase. | (2,2) | III-70, PDF 94 |
| `DWINDS` | Calculates the rate of change in the wind with respect to the altitude above the surface. | (2,3) | III-71, PDF 95 |
| `DYNS1` | Integrates the equations of motion using the Runge-Kutta method. | (2,3) | III-72, PDF 96 |
| `DYNS2` | Integrates the equations of motion using the predictor-corrector method. | - | III-73, PDF 97 |
| `DYNS3` | Integrates the equations of motion using Laplace's method of integrating orbits about a spherical planet. | (2,3) | III-74, PDF 98 |
| `DYNXA` | Initializes the fourth-order Runge-Kutta integration scheme. | (2,2) | III-75, PDF 99 |
| `DYNXB` | Initializes the fourth-order predictor-corrector integration scheme. | (2,2) | III-76, PDF 100 |
| `DYNXM` | Determines which integration scheme is to be used. | (2,3) | III-77, PDF 101 |
| `DYNXMI` | Selects the integration scheme to be used. | (2,2) | III-78, PDF 102 |
| `DYSI1` | Sets the integration list. | (2,2) | III-79, PDF 103 |
| `EPHEM` | Calculates the Greenwich Hour Angle and the right ascension and declination of the sun. | (2,2) | III-80, PDF 104 |
| `FGAMA (IS)` | Calculates the values of P1 and P2 associated with a particular GAMA in the direction of search by changing the controls according to the equation U(I) = U(I) + GAMA \* DU(I). | (2,0) | III-81, PDF 105 |
| `FOPC` | Contains the fourth-order predictor-corrector integration algorithm. | (2,3) | III-82, PDF 106 |
| `FXRNG2 (T)` | Calculates the crossrange parameter used in the iteration scheme required to determine the crossrange relative to a reference ground track. | (2,3) | III-83, PDF 107 |
| `GABDD` | Computes the maximum step size in the direction of search, STPMAX: the minimum step needed to make one of the inactive inequality constraints become active, based on a linearization of the inactive constraints. | (2,5) | III-84, PDF 108 |
| `GAMLAM` | Calculates the flight path angle and azimuth angle of the atmospheric relative velocity vector. | (2,0) | III-85, PDF 109 |
| `GCNTRL` | Blank routine used for simulating the hardware lags and errors associated with implementing the closed-loop guidance steering commands. | (2,3) | III-86, PDF 110 |
| `GENMIN` | Finds the minimum of the function y, given the pairs (X, Y) and the slope at X = 0. If the pairs are not given, GENMIN generates them automatically. The minimization is based on quadratic and cubic polynomials, whose analytically calculated minimums are used as estimates of the actual minimum. | (2,0) | III-87, PDF 111 |
| `GGUID` | Blank routine to be used for simulating the closed-loop guidance equations being analyzed. | (2,3) | III-90, PDF 114 |
| `GMAG` | Computes the magnitude of the gradient vectors G1(I) and G2(I). | (2,5) | III-91, PDF 115 |
| `GNAV` | Blank routine to be used for simulating the navigation equations for the closed-loop guidance system being analyzed. | (2,3) | III-92, PDF 116 |
| `GRAD` | Computes the gradients of the penalty functions (G1 and G2) with respect to the control parameters. | (2,0) | III-93, PDF 117 |
| `GRADS` | Computes the gradients of the steering constraints with respect to the steering control parameters. | (2,3) | III-94, PDF 118 |
| `GRAV` | Calculates the gravity acceleration vector. | (2,3) | III-95, PDF 119 |
| `GSA` | Generalized Steering Algorithm: computes the necessary values of steering control variables to yield the desired values of the steering constraints. | (2,3) | III-96, PDF 120 |
| `GSENSR` | To be used for simulating the interface between the trajectory simulator (real world) and the guidance sensor (hardware detected) being analyzed. | (2,3) | III-97, PDF 121 |
| `GUIDI` | Initializes the guidance (steering) parameters based on the option selected by the user via the IGUID array. | (2,2) | III-98, PDF 122 |
| `GUIDX (N)` | Returns the commanded angle for channel N, where N = 1, 2, 3, based on the generalized linear feedback guidance (steering) algorithm. | (2,0) | III-99, PDF 123 |
| `GUID1` | Calculates the steering angles based on the user-specified steering option. | (2,0) | III-100, PDF 124 |
| `GUID2` | Calculates the Euler parameter derivatives based on the inertial roll, pitch, and yaw, or the angle-of-attack, sideslip, and bank angle rate commands. | (2,3) | III-101, PDF 125 |
| `HSWGT` | Calculates the total weight of the heat shield by summing the weights of its individual components. | (2,3) | III-103, PDF 127 |
| `IBMTRX` | Calculates the inertial-to-body (IB) matrix, based on the guidance (steering) option selected by user input. | (2,0) | III-104, PDF 128 |
| `INFXM` | Performs the output data processing functions. Also calls subroutine CONIC, depending on the conic calculation option requested by NPC(1). | (2,3) | III-105, PDF 129 |
| `INFXMI` | Determines which variables are to be printed and which variables are to be written on the profile tape. | (2,2) | III-107, PDF 131 |
| `INPUTX` | Prints a summary of the input table data. LISTIN is also checked to determine whether or not to rewind the output file, which eliminates the listing of the input data deck. | (1,0) | III-109, PDF 133 |
| `INTGRL (LIST, NUM, KEY)` | Initializes the list of variables to be integrated, called DYNIL. Also used to turn the integration of variables on or off. | (2,2) | III-110, PDF 134 |
| `IRTBR` | Calculates body rates from inertial Euler angle rates. | (2,0) | III-112, PDF 136 |
| `ITERO` | Main program of overlay (2,6). Prints out the iteration summary as required, which contains all the information relating to the search/optimization algorithm. | (2,6) | III-113, PDF 137 |
| `MASTER` | Main program of overlay (0,0). Decides whether to read input data or execute the problem. | (0,0) | III-114, PDF 138 |
| `MINMYS` | Contains the optimization executive logic for the various options that are available. Phases the various iteration paths by examining various properties of the objective function and the constraint manifolds. | (2,0) | III-115, PDF 139 |
| `MOMENT` | Calculates the total thrust and aerodynamic moments for static trim. | (2,3) | III-116, PDF 140 |
| `MONITR` | Determines the maximum and minimum values of the user-specified monitor variables. | (2,3) | III-117, PDF 141 |
| `MOTENC` | Computes the difference between the total acceleration on the vehicle and the two-body acceleration. | (2,3) | III-119, PDF 143 |
| `MOTIAL` | Initializes the equations of motion. | (2,2) | III-121, PDF 145 |
| `MOTION` | Calculates the equations of motion. | (2,3) | III-122, PDF 146 |
| `NOMHOL` | Initializes the values of all Hollerith variables to the stored values. | (1,0) | III-124, PDF 148 |
| `NOMINL` | Runs the nominal trajectories (one per iteration), saving core at the beginning of each phase. Also calls TEST to determine if the iteration reference has converged or failed to converge. | (2,0) | III-125, PDF 149 |
| `OLGM` | Blank routine to be used for special open-loop guidance (steering) models. The polynomial coefficients or angular values to be used by GUID1 can be calculated in this routine and then used by the user-selected option, based on the IGUID array. | (2,0) | III-128, PDF 152 |
| `OLGOM` | Allows the guidance (steering) option values determined by the IGUID array to be overridden if a specified parameter test has been violated by the commanded angle, for example if QALPHA exceeds an input limit. The program follows the limit until it is no longer violated. | (2,0) | III-129, PDF 153 |
| `PAGER (N)` | Determines when a new page is required prior to printing. The argument is the number of lines to be printed. | (0,0) | III-131, PDF 155 |
| `PBLOCK (N)` | Generates a summary print block for the option requested by the argument N. | (2,3) | III-132, PDF 156 |
| `PGM` | Determines the direction of search when the projected gradient method is used. | (2,5) | III-133, PDF 157 |
| `PHZXM` | Executive routine for overlay (2,3). Controls the integration of the equations of motion and determines whether the parameters MAXTIM, ALTMIN, or ALTMAX have been exceeded; if they have, the trajectory is terminated. | (2,3) | III-134, PDF 158 |
| `PHZXMI` | Executive program of overlay (2,2). Performs the executive function for the phase initialization process. | (2,2) | III-136, PDF 160 |
| `PRNTIC` | Prints a summary of the initial conditions for the current phase. | (2,2) | III-137, PDF 161 |
| `PROP` | Calculates the thrust forces in the body coordinate system, based on the use of either rocket or jet engines. Also determines the value of the throttling parameter required to limit the acceleration when NPC(7) = 1. | (2,3) | III-138, PDF 162 |
| `QMULT` | Multiplies quaternion E1 and quaternion E2 to yield quaternion E3. | (2,2) | III-139, PDF 163 |
| `QRTATE` | Computes the quaternion E that results from rotating through the specified angles, ANGLE, about the specified axes, NAXIS. | (2,2) | III-140, PDF 164 |
| `QUAT1` | Computes the quaternions, given the angle of attack, sideslip, and bank angle. | (2,2) | III-141, PDF 165 |
| `QUAT2` | Computes the quaternions, given the local attitude angles in yaw, pitch, and roll. | (2,2) | III-142, PDF 166 |
| `QUAT3` | Computes the quaternions, given the relative Euler angles. | (2,2) | III-143, PDF 167 |
| `READAT` | Performs the actual processing of the input data. Calls RSEARCH, RGENDAT, RTBLMLT, and RTAB, in this sequence, to read the namelists SEARCH, GENDAT, TBLMLT, and TAB. The sequence can be terminated at any point by setting ENDPHS = 1. | (1,0) | III-144, PDF 168 |
| `REVISE` | Determines the indices of active constraints that are candidates to be dropped, by expanding G1(I) in terms of the elements of the sensitivity matrix. The constraint with the most negative coefficient DFDC(I) is a candidate to be dropped. | (2,5) | III-153, PDF 177 |
| `RGENDA` | Reads namelist GENDAT and checks for any namelist errors. | (1,0) | III-154, PDF 178 |
| `RSCORE` | Checks NXTRUN, IFRUNF(I), and ISCORE to determine if criteria for executing the next case are met. A history of success or failure of previous cases is packed into ISCORE by bit position. IRUNF is returned nonzero if the next case is to be executed. | (1,0) | III-155, PDF 179 |
| `RSEARC` | Reads namelist SEARCH and checks for any namelist errors. | (1,0) | III-156, PDF 180 |
| `RTBLML` | Reads namelist TBLMLT and checks for any namelist errors. | (1,0) | III-157, PDF 181 |
| `RTAB` | Reads namelist TAB and checks for any namelist errors. | (1,0) | III-158, PDF 182 |
| `RUK` | Contains the Runge-Kutta integration algorithm. | (2,3) | III-159, PDF 183 |
| `SAVIC` | Buffers out commons IV and IBKT, which contain the state conditions, to file 2 at the beginning of each phase that contains an independent control variable. Used in running perturbed trajectories in the discrete-parameter mode. | (2,0) | III-161, PDF 185 |
| `SCORE` | Sets the ICASE bit of ISCORE(1) or ISCORE(2) if SOLVED is + or -, respectively. No bit is set if SOLVED = 0. | (1,0) | III-162, PDF 186 |
| `SDM` | Computes the direction of search for minimizing P2 via the classic steepest-descent method. | (2,5) | III-163, PDF 187 |
| `SETIC (NPHASE)` | Resets the initial conditions for the specified phase (NPHASE) equal to their nominal values. | (2,0) | III-164, PDF 188 |
| `SETIV` | Sets the control parameters to the desired values, based on the calculated control corrections. | (2,0) | III-165, PDF 189 |
| `SHRINK (XBKT, IX, IL, IXBKT)` | Shrinks an array XBKT at position IX by IL words, where IXBKT is the total size of the array. | (1,0) | III-166, PDF 190 |
| `SUN` | Calculates the right ascension and declination of the sun for any Julian date (from 1900 January). | (2,2) | III-167, PDF 191 |
| `TEST` | Tests for convergence. | (2,0) | III-168, PDF 192 |
| `TGOEM` | Computes the time-to-go with the next event for each criterion being monitored during the current phase. The smallest value is then selected and returned to CYCXM. | (2,3) | III-169, PDF 193 |
| `TGOEMI` | Loads array IEVNT with the addresses of the events to be monitored during the current phase and specifies the order in which they are to be monitored. | (2,2) | III-170, PDF 194 |
| `TRACKER` | Computes the slant range, angle of elevation, azimuth angle, look angles, and space losses between specified tracker stations and the vehicle. | (2,3) | III-171, PDF 195 |
| `TRAJ` | Propagates a trajectory from the beginning of the specified phase to the final cutoff condition. | (2,0) | III-172, PDF 196 |
| `TRAJX` | Called when the single trajectory option is requested (SRCHM = 0). Calls overlays (2,1), (2,2), and (2,3) in sequence to implement the trajectory simulation desired. | (2,0) | III-173, PDF 197 |
| `TRIM` | Calculates the engine deflection angle required to balance the aerodynamic moments when using rocket engines, or the flap deflection angle required to balance the aerodynamic moments when using jet engines. | (2,3) | III-174, PDF 198 |
| `TRYIT1` | Minimizes the estimated net cost function as a function of the step-size parameter. Sets up the data required by GENMIN, which actually minimizes the function. | (2,0) | III-175, PDF 199 |
| `TRYIT2` | Minimizes the constraint error function P2. | (2,0) | III-176, PDF 200 |
| `TSPXM` | Main program of overlay (2,0). Controls the overall operation of the trajectory simulation routines. | (2,0) | III-177, PDF 201 |
| `TWOBDY` | Solves the orbital equations of motion about a spherical planet using the method of Laplace. | (2,3) | III-178, PDF 202 |
| `UNITDU` | Unitizes the control correction vector and computes the magnitude of the control correction vector. | (2,0) | III-179, PDF 203 |
| `UPDATS` | Updates the sensitivity matrix by deleting those rows that can be dropped. Also computes the projection matrix PROJ(I) and the error map matrix in subroutine PGM to determine the direction of search. | (2,5) | III-180, PDF 204 |
| `UPNOM` | Updates the nominal values of the independent variables according to the direction of search DU(I) and the step size GAMAS. | (2,0) | III-181, PDF 205 |
| `WGTINI` | Initializes the vehicle's weight for the current phase and adds the specified delta velocity if requested by user input. | (2,2) | III-182, PDF 206 |
| `WINDS` | Calculates the components of the wind velocity vector in the Earth-centered inertial coordinate system. | (2,0) | III-183, PDF 207 |
| `WUCAL` | Calculates the weighting matrix for the independent variables. | (2,5) | III-184, PDF 208 |
| `XITER (A, B, C, SIP, CIP, TTMXB)` | Solves the quadratic equation to determine the sine and cosine of the thrust incidence angle (SIP and CIP) and the thrust moment required to balance the moments (TTMXB), given the aerodynamic and thrust moment to be balanced (A) and the components of thrust (B and C). | (2,3) | III-185, PDF 209 |
| `XRNGE1` | Calculates the downrange and crossrange distances, based on relative great circles. | (2,3) | III-186, PDF 210 |
| `XRNGE2` | Calculates the crossrange distance based on a ground track of a reference circular orbit. | (2,3) | III-187, PDF 211 |

> **Note:** Page III-130 (PDF 154) is blank in the scan. By the alphabet it should contain `ORBTR`, whose flow chart is mentioned at `ORBTRT`.

> **Note:** Fortran names have at most 6 characters. The index has `CALSPE` for `CALSPEC`, and the calling sequence has `RSEARCH`, `RGENDAT` and `RTBLMLT` for `RSEARC`, `RGENDA` and `RTBLML`. `TRACKER` is most likely `TRACKM` of the index, which gives the overlay above.

## Service routines

Chapter IV: arithmetic, tables, one-dimensional search and other small tasks.

| Name | Purpose | Overlay | Page |
|---|---|---|---|
| `ABT (A,B,C,L,M,N)` | Computes matrix C as matrix A (L by M) times the transpose of matrix B (M by N). | (0,0) | IV-1, PDF 213 |
| `ADDREL` | Prints a namelist-like statement for a single variable name, for use in ODINEX executed programs. | (2,6) | IV-1, PDF 213 |
| `ANGLE2 (X,Y,ALPHA)` | Computes the angle ALPHA, in degrees, between vectors X and Y. ALPHA is measured counterclockwise from X to Y and can range from 0 to 360 deg. | (0,0) | IV-1, PDF 213 |
| `ATANH (A)` | Computes the angle, from 0 to 2 pi radians, whose arc-tangent is A over B. | (0,0) | IV-1, PDF 213 |
| `BTW (B,W,D,L,M.N)` | Computes matrix D as the transpose of matrix B times matrix W, where L, M, and N are the dimensions of matrices B and W. | (0,0) | IV-1, PDF 213 |
| `BUCKET (B,W,D,L,M,N)` | Rearranges an array X and the corresponding elements of Y in ascending order. N is the number of elements in each array. NP is a pointer indicating the first element of Y that is less than the next element, zero if it does not exist. The ordered arrays are returned as XX and YY. | (0,0) | IV-1, PDF 213 |
| `CONICT` | Calculates the Keplerian conic for the target vehicle. Same flow chart as CONIC. | (2,3) | IV-1, PDF 213 |
| `COSH (A)` | Returns the hyperbolic cosine of A. | (0,0) | IV-1, PDF 213 |
| `CUBMIN (A,XMIN,YMIN)` | Evaluates cubic polynomial coefficients (A), and returns the minimum value of the function (YMIN) and the corresponding value of the argument (XMIN). | (0,0) | IV-1, PDF 213 |
| `CYCYM` | Performs the cycling functions for the variable step/order predictor-corrector integrator. | (2,3) | IV-1, PDF 213 |
| `DIFTAB (TABLE,DELT)` | Computes the derivative of a monovariant table (TABLE) using finite differences over delta X (DELT). | (2,0) | IV-1, PDF 213 |
| `DIGDIF (M,N,NDIF)` | Finds the number of different digits (NDIF) between M and N, where M and N are base-10 numbers. | (2,0) | IV-2, PDF 214 |
| `DISPLY` | Displays certain parameters from the search/optimization algorithm on the cathode-ray tube of the 6400 computer console. | (0,0) | IV-2, PDF 214 |
| `DPOLY3 (A,N)` | Evaluates the derivative of the polynomial A(1) + A(2)\*X + A(3)\*X\*\*2 + A(4)\*X\*\*3, where N is the address of X in the dictionary. | (2,0) | IV-2, PDF 214 |
| `DTAB (XS,YS,N,D)` | Performs the table lookup tasks for double-valued (bivariant) tables. XS and YS are the values of the X and Y arguments, N is the pointer array, and D is the table array. | (2,0) | IV-2, PDF 214 |
| `ERROR (I,J)` | Writes an error message and determines if it is fatal or nonfatal. I and J are Hollerith words. If the first letter in I or J is blank, the error is fatal; otherwise it is nonfatal. | (0,0) | IV-2, PDF 214 |
| `EXPN (IBKT,IX,IL,IXBKT)` | Moves the contents of IBKT from IXBKT down IL locations, and shifts the contents of IBKT from IX down IL locations. IXBKT is the last occupied cell in IBKT. | (1,0) | IV-2, PDF 214 |
| `FITER (FPDATA,IDATA,XN,FN,N,FCT)` | Called by subroutine SOLVE to find the zero of the function by either the Regula Falsi or secant methods. FPDATA and IDATA are the same as for SOLVE. XN is the current value of X, FN the corresponding function value, N the current iteration number, and FCT the external function. | (2,0) | IV-2, PDF 214 |
| `FOPMIN (X,Y,XMIN,YMIN,IERR)` | Calculates the minimum of a polynomial based on four ordered pairs (X,Y). The abscissa value that minimizes this cubic polynomial is returned as XMIN and the corresponding ordinate value as YMIN. | (0,0) | IV-2, PDF 214 |
| `FORMN` | Computes the nutation in right ascension. | (2,2) | IV-2, PDF 214 |
| `GENTAB (TABLE)` | Executive table look-up routine. Determines whether the table is constant-valued, monovariant, bivariant, or trivariant, and calls functions TAB, DTAB, and TRITAB as required. | (2,0) | IV-2, PDF 214 |
| `GSAI` | Sets a flag (ISSEPS=0) to indicate that no steering sensitivity matrix has been calculated. Called once a phase. | (2,2) | IV-2, PDF 214 |
| `INVM (A,N)` | Inverts an N by N matrix A and returns A as the inverse. | (0,0) | IV-3, PDF 215 |
| `IRMTRX (R,V,ETR)` | Computes the transformation matrix (ETR) from ECI coordinates to target-centered relative coordinates, where R = ECI position and V = ECI velocity. | (2,0) | IV-3, PDF 215 |
| `LEVEL` | Calculates the angle of attack and throttling parameter required to maintain level flight. | (2,0) | IV-3, PDF 215 |
| `MADD (A,SA,B,SB,C,K,L)` | Adds matrix A and matrix B to form matrix C, where SA and SB are scalars that are applied to A and B before the addition is performed. The dimensions of A and B are K by L. | (0,0) | IV-3, PDF 215 |
| `MATPY (A,B,C,L,M,N)` | Multiplies matrix A (L by M) by matrix B (M by N) to produce matrix C (L by N). | (0,0) | IV-3, PDF 215 |
| `MTRXM (A,B,C)` | Multiplies matrix A by matrix B to produce matrix C, where the maximum size of A or B is 3 by 3. | (0,0) | IV-3, PDF 215 |
| `MTRXT (A,B,C)` | Multiplies matrix A by the transpose of matrix B to form matrix C, where A, B, and C are 3 by 3 matrices. | (0,0) | IV-3, PDF 215 |
| `MTRXTV (AT,V,W)` | Multiplies the transpose of matrix A by vector V to form vector W, where A is a 3 by 3 matrix and V and W are 3 by 1 vectors. | (0,0) | IV-3, PDF 215 |
| `MTRXV (A,B,C)` | Multiplies a 3 by 3 matrix A by a vector B, and returns the answer as C. | (0,0) | IV-3, PDF 215 |
| `ORBTRT` | Transforms the target orbit parameters to earth centered inertial coordinates. The flow chart is the same as ORBTR. | (2,2) | IV-3, PDF 215 |
| `PAD (A,B,MOD)` | Determines the delta X that produces the most precise derivative without losing significance in being rounded off. In calls 1 to n - 1, A = f(X), B = f(X + ΔX) and MOD = 0; in call n, A = ΔX, B is a dummy and MOD = 1. | (2,0) | IV-3, PDF 215 |
| `POLY (N1,COFI,ARGI)` | Evaluates a polynomial of degree N1 with coefficients COFI as a function of ARGI. | (0,0) | IV-3, PDF 215 |
| `POLY1 (A,X)` | Evaluates a polynomial of degree 1 with coefficients A as a function of X. | (2,0) | IV-4, PDF 216 |
| `POLY2 (A,X)` | Evaluates a polynomial of degree 2 with coefficients A as a function of X. | (2,0) | IV-4, PDF 216 |
| `POLY3 (A,X)` | Evaluates a polynomial of degree 3 with coefficients A as a function of X. | (2,0) | IV-4, PDF 216 |
| `PPT (P,C,M,N,S)` | Computes matrix C as matrix P times the transpose of matrix P, where P is an M by N matrix and S is a scalar that must be set to zero in the calling program. | (0,0) | IV-4, PDF 216 |
| `RRTBR` | Calculates body rates, given relative Euler rates. | (2,0) | IV-4, PDF 216 |
| `REVOAT` | Contains the date of the last program revision. | (0,0) | IV-4, PDF 216 |
| `SERCH (K,IV)` | Locates the address of variable I (Hollerith) with respect to the beginning of the common reference. | (1,0) | IV-4, PDF 216 |
| `SETESN` | Resets the values of all variables in the dictionary to their values at the minus side of event ESNI. | (2,0) | IV-4, PDF 216 |
| `SINH (A)` | Returns the hyperbolic sine of A. | (0,0) | IV-4, PDF 216 |
| `SOLVE (FPDATA, IDATA, XSTAR, FCT)` | Generalized one-dimensional iteration scheme that finds the zero of the function FCT, by the Regula Falsi or secant method. The arguments are listed on the page. | (2,0) | IV-4, PDF 216 |
| `SP (X,Y,N)` | Computes the scalar product of two N-dimensional vectors X and Y. | (0,0) | IV-5, PDF 217 |
| `SREL (LIST)` | Locates the addresses of the variables in the array LIST. Also used to find the addresses of the derivatives and their corresponding integrals. | (1,0) | IV-5, PDF 217 |
| `SVDQ` | Performs the variable step/order predictor-corrector integration. | (2,3) | IV-5, PDF 217 |
| `SVDQI` | Performs the initialization for SVDQ. | (2,3) | IV-5, PDF 217 |
| `TAB (XS,N,X,Y)` | Generalized table look-up for single-valued (monovariant) tables, using linear or cubic interpolation. If the argument lies beyond the table values, extrapolation will occur. Linear interpolation uses the x values immediately above and below the argument, cubic interpolation two on each side. | (2,0) | IV-5, PDF 217 |
| `THPM (X,Y,XMIN,YMIN)` | Fits a quadratic polynomial through three points. Returns the minimum of this polynomial as YMIN and the minimizing value of X as XMIN. | (0,0) | IV-5, PDF 217 |
| `THPOSM (X,Y,DYDX1,XMIN,YMIN)` | Fits a cubic polynomial using three points and the slope of the function. Returns the minimum of the polynomial as YMIN and the minimizing value of X as XMIN. | (0,0) | IV-6, PDF 218 |
| `TPOSM (X,Y,DYDX1,XMIN,YMIN)` | Fits a quadratic polynomial using two points and the slope of the function. Returns the minimum of the function as YMIN and the minimizing value of X as XMIN. | (0,0) | IV-6, PDF 218 |
| `TRITAB (XS,YS,ZS,N,D)` | Trivariant table interpolator that finds F(X\*,Y\*,Z\*). | (2,0) | IV-6, PDF 218 |
| `UNIT (X,XBAR,XMAG)` | Computes the magnitude, XMAG, and unit components XBAR, of a 3-dimensional vector X. | (0,0) | IV-6, PDF 218 |
| `UPNOMS` | Stores the current value of the steering controls (US) into the dictionary. | (2,3) | IV-6, PDF 218 |
| `VCROSS (A,B,C)` | Computes the vector cross-product, C, between two three-dimensional vectors A and B. | (0,0) | IV-6, PDF 218 |
| `VDOT (X,Y)` | Computes the dot product between two three-dimensional vectors X and Y. | (0,0) | IV-6, PDF 218 |
| `ZERO (A,M,N)` | Zeroes the M by N vector A. | (0,0) | IV-6, PDF 218 |
| `EPHEM (DATE, GULIE, GHA, RAS, DECL)` | Computes the Greenwich hour angle, and the right ascension and declination of the sun given the month/day/year date and the floating point Julian date from 1950.0. | (2,2) | IV-6, PDF 218 |
| `FORMIN (CENJUL, GULIE1, RANUT)` | Computes the nutation of the right ascension of the Sun given the true Julian Century and the Julian date. | - | IV-6, PDF 218 |
| `SUN (AJP, ARA, DEC)` | Computes the right ascension and declination of the Sun. | (2,2) | IV-7, PDF 219 |
| `RUK8` | Performs eighth-order Runge-Kutta integration. | - | IV-7, PDF 219 |

> **Likely typo:** The arguments of `BUCKET` are the same as those of `BTW` above it. The text describes the arrays X and Y, their size N, the pointer NP and the results XX and YY.

> **Likely typo:** `ATANH (A)` has one argument, but the text speaks of A over B. It fits a routine with two arguments, probably `ATAN3`, which is only in the index. By its name, `ATANH` is the hyperbolic arc tangent.

> **Likely typo:** `REVOAT` is `REVDAT` in the index, which fits "date of last program revision".

> **Doubtful:** `GSAI` sets the flag ISSEPS here, but the flow chart of `GSA` calls it ISTEPS (p. III-96, PDF 120).

## Routines without a description

These are only in the index or in the calling sequence.

| Name | Overlay | Called by (pp. II-6 to II-8) |
|---|---|---|
| `ARTBR` | (2,0) | - |
| `ATAN3` | (0,0) | - |
| `DYSI2` | (2,2) | - |
| `NMLTER` | (1,0) | RSEARCH, RGENDAT, RTBLMLT, RTAB |
| `ORBTR` | (2,2) | MOTIAL |
| `TMOTM` | (2,3) | MOTION or MOTENC; calls GRAV |
