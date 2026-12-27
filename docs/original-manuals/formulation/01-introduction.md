# I. Introduction

*Formulation manual, p. I-1 to I-4 (PDF p. 8 to 11)*

**[p. I-1, PDF 8]**

POST is a general purpose FORTRAN program for simulating and optimizing point mass trajectories of aerospace type vehicles. The program can be used to solve a wide variety of performance and mission analysis problems for atmospheric and orbital vehicles. For example, typical applications of POST are outlined in Table I-1.

**Table I-1. - Typical Applications of POST**

| Type of Mission | Type of Vehicle | Optimization Variables | Typical Constraints: Equality | Typical Constraints: Inequality | CPU Time Required to Solve Problems, min |
|---|---|---|---|---|---|
| Ascent to Near-Earth Orbit | Titan IIIC & D&E, Space Shuttle, Single Stage to Orbit (VTO and HTO) | Payload, Weight at Burnout Fuel, Burntime, Ideal Velocity, Initial Weight | Radius, Flight Path Angle, Velocity | Dynamic Pressure, Accelerations | 2 → 20 |
| Ascent to Synchronous Equatorial Orbit | Titan IIIC, Shuttle/Tug | Payload | Apogee, Perigee, Inclination | Dynamic Pressure, Angle of Attack, Pitch Rates | 3 → 50 |
| Ascent Abort | Space Shuttle | Abort Interval | Landing Site Longitude and Latitude | Acceleration, Dynamic Pressure | 2 → 5 |
| ICBM Ballistic Missile | Titan II, Minuteman I & II, Safeguard | Payload, Miss Distance | Latitude, Longitude, Crossrange, Downrange | Flight Path Angle at Entry, Acceleration during Entry | 2 → 20 |
| Reentry | Space Shuttle, X-24C, Single Stage to Orbit | Heat Rate, Total Heat, Crossrange | Latitude, Longitude, Crossrange, Downrange | Heat Rate, Acceleration | 3 → 15 |
| Orbital Maneuvers | Transtage, Space Tug, IUS, Solar Electrical Propulsion | Payload, Fuel | Radius, Velocity, Flight Path Angle, Argument of Perigee, Period, Apogee, Perigee | Attitude Angles, Perigee Altitude | 0.5 → 10 |
| Aircraft Performance | X-24B and C, Space Shuttle Subscale, Subsonic Jet Cruise, Hypersonic Bombers and Interceptors | Mach Number, Cruise Time, Payload | Downrange, Crossrange, Dynamic Pressure, Velocity and Mach Altitude | Dynamic Pressure, Dynamic Pressure at Max Altitude | 0.1 → 5 |

One of the key features of POST is an easy to use NAMELIST-type input procedure. This feature significantly reduces input deck set-up time (and costs) for studies that require the normal large amount of input data. In addition, the general applicability of POST is further enhanced by a general-purpose discrete parameter targeting and optimization capability. This capability can be used to solve a broad spectrum of problems related to the performance characteristics of aerospace vehicles.

The basic simulation flexibility is achieved by decomposing the trajectory into a logical sequence of simulation segments.

**[p. I-2, PDF 9]**

These trajectory segments, referred to as phases, enable the trajectory analyst to model both the physical and the nonphysical aspects of the simulation accurately and efficiently. By segmenting the mission into phases, each phase can be modeled and simulated in a manner most appropriate to that particular flight regime. For example, the planet model, the vehicle model, and the simulation options can be changed in any phase to be compatible with the level of detail required in that phase.

Every computational routine in the program can be categorized according to five basic functional elements. These elements are: the planet model, the vehicle model, the trajectory simulation model, the auxiliary calculations module, and the targeting and optimization module. The planet model is composed of an oblate spheroid model, a gravitational model, an atmosphere model, and a winds model. These models define the environment in which the vehicle operates. The vehicle model comprises mass properties, propulsion, aerodynamics and aeroheating and a navigation and guidance model. These models define the basic vehicle simulation characteristics. The trajectory simulation models are the event-sequencing module that controls the program cycling, table interpolation routines, and several standard numerical integration techniques. These models are used in numerically solving the translational and rotational equations of motion. The auxiliary calculations module provides for a wide variety of output calculations. For example, conic parameters, range calculations, and tracking data are among the many output variables computed. The targeting and optimization module provides a general discrete parameter iteration capability. The user can select the optimization variable, the dependent variables, and the independent variables from a list of more than 400 program variables. An accelerated projected gradient algorithm is used as the basic optimization technique. This algorithm is a combination of Rosen's projection method for nonlinear programming and Davidon's variable metric method for unconstrainted optimization. In the targeting mode, the minimum norm algorithm is used to satisfy the trajectory constraints. The cost and constraint gradients required by these algorithms are computed as first differences calculated from perturbed trajectories. To reduce the costs of calculating numerical sensitivities, only that portion of the trajectory influenced by any particular independent variable is reintegrated on the perturbed runs. This feature saves a significant amount of computer time when targeting and optimization is performed.

POST is operational on several computer systems as described in the tabulation.

**[p. I-3, PDF 10]**

| Location | Computer | Operating System |
|---|---|---|
| Martin Marietta Corporation, Denver, Colorado | CDC 6400, 6500 | SCOPE 3.4.1 |
| Martin Marietta Corporation, Michoud, Louisiana | UNIVAC 1110 | EXEC 8 |
| Langley Research Center, Hampton, Virginia | CDC 6600 | SCOPE 3.2 |
| Johnson Spacecraft Center, Houston, Texas | UNIVAC 1108 | EXEC 8 |
| Goddard Spaceflight Center, Greenbelt, Maryland | IBM 370-192 | OS |
| Marshall Spaceflight Center, Huntsville, Alabama | UNIVAC 1108 | EXEC 2 |

Basic program macrologic is outlined in figure I-1, which illustrates the linkage between the simulation and the iteration modules.

**[p. I-4, PDF 11]**

> **Figure I-1.- Program Macrologic** (flow chart):
>
> 1. Start. Read card input data.
> 2. Search/optimization? If yes, go to 5. If no, run the "Trajectory Simulation Logic" (3) once.
> 3. Trajectory Simulation Logic:
>    1. Read input data for the current phase.
>    2. Initialize equations of motion for current phase.
>    3. Integrate equations of motion for current integration interval.
>    4. Perform auxiliary calculations.
>    5. Compute integration interval for next step.
>    6. Print.
>    7. End of phase? If no, go to 3.3.
>    8. End of problem? If no, go to 3.1.
> 4. End of job? If no, go to 1 (read the next input data). If yes: end.
> 5. Integrate nominal trajectory (runs 3).
> 6. Targeting Optimization Logic:
>    1. Convergence tests met? If yes, go to 4.
>    2. Integrate perturbed trajectories for sensitivity matrix (runs 3).
>    3. Compute direction of search.
>    4. Run trial step trajectories.
>    5. Update independent variables.
>    6. Print iteration summary. Go to 6.1.
