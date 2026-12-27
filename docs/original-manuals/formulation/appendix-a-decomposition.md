# Appendix A. Decomposition by Partitioning into Full-Rank Subproblems

*Formulation manual, p. A-1 to A-7 (PDF p. 144 to 150)*

> **Note:** $\biguplus$ is the ordered union, see the footnote on p. A-1. $\delta$ is a constrained derivative and $\partial$ a partial derivative.

**[p. A-1, PDF 144]**

Consider a trajectory consisting of $s$ mission segments each of which may consist of one or more phases. Suppose that each segment has its own physical control vector, $\underline{u}^k$, containing $m_k$ components and its own constraint vector $\underline{c}^k$ having $n_k$ components. Let $\underline{v}^k$ be the target value of the constraint vector for segment $k$. Finally, suppose there are $n$ constraints $C_i$, which are best associated with the mission as a whole rather than any particular segment. Let $V_i$ denote the target values of these constraints. The problem is then

```math
\left.
\begin{aligned}
&\text{minimize:} \\
&F\left( \biguplus_{k=1}^{s} \underline{u}^k \right) = \sum_{k=1}^{s} f^k \left( \biguplus_{\ell=1}^{k} \underline{u}^\ell \right) \\
&\text{subject to:} \\
&v_i^k = c_i^k \left( \biguplus_{\ell=1}^{k} \underline{u}^\ell \right) \quad \text{for } k = 1, \ldots, s; \text{ for } i = 1, \ldots, n_k \\
&V_i = C_i \left( \biguplus_{k=1}^{s} \underline{u}^k \right) \quad \text{for } i = 1, \ldots, n.
\end{aligned}
\right\} \tag{1}
```

*Footnote 1:* The notation $\biguplus_{k=1}^{s}$ denotes the ordered union of the indexed quantity immediately to its right.

When numerous segments are present with varying degrees of influence on the overall objective, $F$, solution of problem [1] in a single piece by means of any existing equality-constraint minimization procedure becomes impractical if not impossible. By solving coordinated sets of subproblems representing the individual segments, the decomposition procedure is able to solve problem [1] routinely. The decomposition technique thus both imitates and extends the intuitive approach of the experienced trajectory designer.

**[p. A-2, PDF 145]**

The process of decomposing a problem by partitioning it into full-rank subproblems is based upon two fundamental ploys. The first is the use in each segment of certain key control variables to satisfy the constraints of that segment. Thus segment $k$ is made into a full-rank subproblem by designating $n_k$ of the physical control vector components as subproblem variables and using them to satisfy the $n_k$ constraints of that segment. The remaining control vector components of segment $k$ are grouped together with similar variables from the other segments. This collection of controls, together with the overall mission objective, $F$, and constraints, $\underline{C}$, are made into a master problem of minimization subject to equality constraints. This partitioning of the original problem lends itself well to computation. The subproblems, which must be re-solved for each new choice of master problem controls, are solved by the highly efficient Newton-Raphson procedure. The master-problem, which serves to coordinate the subproblem solutions, uses the equally efficient but more time-consuming accelerated projected-gradient algorithm.

The second fundamental ploy is use of constraint target values of the various subproblems as master-problem independent variables. To obtain an optimum composite trajectory from a set of mission segments, the mission analyst typically varies the segment aim points parametrically and chooses the endpoint combination that results in the lowest overall cost. Indeed, in trajectory analysis the decision "where to go" is usually more important than "how to get there." By using subproblem constraint targets as master-problem controls the decomposition procedure automates the analyst's successful design approach.

The successful convergence of the decomposition procedure demands a reasonable partitioning of the original controls and constraints into the master-problem and subproblem categories. To be more precise, the subproblem controls and constraints must be so chosen that each subproblem will have a solution for any set of subproblem constraint target values that might reasonably arise during the master-problem iteration process. Thus, for a given subproblem, the controls that have the most substantial effect on that subproblem's constraint set should be chosen. Similarly if a particular constraint cannot be assigned to any subproblem whose controls can achieve its satisfaction, it should be designated a master-problem constraint. Finally, the number of master-problem constrains should be held to a minimum. Indeed the master-problem should be kept as simple as possible because each of its iterations requires the re-solution of all the subproblems.

**[p. A-3, PDF 146]**

The decomposition procedure maintains simulation flexibility in obtaining master-problem control sensitivity information by using numerical differencing. Solution of the master-problem by descent requires constrained derivatives--quotients of dependent perturbations in the master-problem objectives and constraints by independent perturbations in the master-problem controls assuming that the subproblem controls adjust uniquely to keep the subproblem targeted. These derivatives could be approximated by the numerical differencing of master-problem trajectories consisting of iteratively targeted subproblems. This approach, however, must be rejected because it is both susceptible to numerical error and demanding in computational effort. Instead formulas are used that relate the constrained derivatives to the partial derivatives of the master-problem objective and constraints with respect to all of the physical controls of the original problem. These partial derivatives are approximated conveniently by numercial differencing of the master-problem trajectories without subproblem targeting. Thus, the need for deriving variational equations for each simulated trajectory is eliminated for a reasonable computational price. Any trajectory that can be simulated, can be shaped with no additional analytical effort.

To precisely define the procedure, considerable nomenclature must be established. Most of the user supplied parameters have already been defined. Two, however, remain. The first is $p_k$, the number of subproblem constraint target values from segment $k$ which are to be used as master-problem independent variables. The second is $q_k$, the number of master-problem constraints arising from segment $k$.

Consider next the procedure's working variables. To simplify notation, the subproblem and master-problem controls are given distinct literal symbols and resequenced. Indeed, let $y_j^k$ denote the jth subproblem control arising from segment $k$ and $z_j^k$ be the jth master-problem control from that segment. Similarly, the segment constraint target values are assigned new symbols to distinguish those that are to be held fixed from those that are to be used as master-problem independent variables. Indeed, let $r_i^k$ denote the ith constraint target value from segment $k$ that is to be used as a master-problem independent variable, and $t_i^k$, the ith constraint target value to be held fixed for that segment. Finally, the master-problem constraint vector is resequenced so that its first $q_1$ components denoted by $\underline{C}^1$ arise from the first subproblem, and the next $q_2$ components denoted by $\underline{C}^2$ arise from the second subproblem, and so forth. In terms of this new notation, the original problem [1] becomes

**[p. A-4, PDF 147]**

```math
\left.
\begin{aligned}
&\text{minimize:} \\
&F\left[ \biguplus_{k=1}^{s} \left( \underline{r}^k \cup z^k \right) \right] = f\left[ \biguplus_{k=1}^{s} \left( \underline{y}^k \cup z^k \right) \right] \\
&\text{subject to:} \\
&\underline{C}^\ell \left[ \biguplus_{k=1}^{s} \left( \underline{r}^k \cup z^k \right) \right] = \underline{C}^\ell \left[ \biguplus_{k=1} \left( \underline{y}^k \cup z^k \right) \right] \quad \text{for } \ell = 1, \ldots, s
\end{aligned}
\right\} \tag{2}
```

where:

- $\underline{r}^k$ is a master-problem independent variable
- $\underline{z}^k$ is a master-problem independent variable
- $\underline{y}^k \left[ \biguplus_{k=1}^{s} \left( \underline{r}^k \cup \underline{z}^k \right) \right]$ is the unique vector of subproblem independent variables for subproblem $k$, satisfying that subproblem's constraint set for the current set of master-problem independent variables.

> **Note:** The upper limit of the last union in [2] is missing in the original. It is $s$, as in the others.

To solve problem [2], a procedure must first be established for solving the subproblems, that is, for determining the unique $\underline{y}^k$ given the $\underline{r}^k$ and $\underline{z}^k$. As noted above, the Newton-Raphson algorithm for solving full-rank systems of nonlinear equations is the technique selected. To start the iterative solution, the user must input a good estimate, $\left( \underline{y}^k \right)_o$, for the physical-control vector of subproblem $k$, which approximately yield the constraint target values for that subproblem. The procedure, then, successively refines this estimate using the Newton-Raphson recursion formula

```math
\left( \underline{y}^k \right)_{\nu+1} = \left[ \underline{y}^k - \left( A^{kk} \right)^{-1} \left( \underline{c}^k - \underline{v}^k \right) \right]_\nu \tag{3}
```

where

```math
A^{\ell k} = \frac{\partial \underline{c}^k}{\partial \underline{y}^\ell} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell
\end{aligned} \tag{4}
```

> **Likely typo:** The indices on the right side of [4] are swapped. It should be $\partial \underline{c}^\ell / \partial \underline{y}^k$, as in [6], [12], [13], [16] and [17]. With $k \le \ell$, the constraints of a segment can only depend on the controls of the same or an earlier segment.

**[p. A-5, PDF 148]**

After the first set of subproblems are solved, the converged subproblem control values from one subproblem set are used as the starting estimates for the next subproblem set. Further, the Jacobian matrix, $A^{kk}$, is updated from one iteration to the next only if the old Jacobian does not reduce the constraint errors in norm by a user specified fraction, $\rho$.

The equality constrained minimization that is the master-problem is carried out by the projected gradient algorithm already familiar to POST users. The only new technique involved is the computation of the constrained derivatives in terms of the partial derivatives of the master-problem objective and constraints with respect to all of the physical controls of the original problem. First, the perturbation of the subproblem independent variables caused by perturbations in the master-problem independent variables must be determined. Both master-problem physical controls and subproblem constraint target values must be considered. Once these constrained derivatives of the subproblem independent variables are determined, they can be used to calculate the desired constrained derivatives of the master-problem objective and constraints with respect to all of the master-problem independent variables.

The constrained derivatives of the subproblem controls are all derived from the basic subproblem equation

```math
A^{\ell\ell} \, \underline{y}^\ell = \underline{r}^\ell - \sum_{k=1}^{\ell-1} A^{\ell k} \, \underline{y}^k - \sum_{k=1}^{\ell} B^{\ell k} \, \underline{z}^k \quad \text{for } \ell = 1, \ldots, s \tag{5}
```

where

```math
B^{\ell k} = \frac{\partial \underline{c}^\ell}{\partial \underline{z}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s. \\
&\text{for } k = 1, \ldots, \ell
\end{aligned} \tag{6}
```

The constrained derivatives with respect to the master-problem physical controls are given by the equation

```math
\frac{\delta \underline{y}^\ell}{\delta \underline{z}^k} = -\left( A^{\ell\ell} \right)^{-1} \left[ B^{\ell k} + \sum_{o=k}^{\ell-1} A^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{z}^k} \right] \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell.
\end{aligned} \tag{7}
```

**[p. A-6, PDF 149]**

> **Doubtful:** Many of the small $\ell$ on this page are damaged in the scan. They are filled in to match the equations on p. A-5 and A-7.

The constrained derivatives with respect to the subproblem constraint target values are computed from the two formulas

```math
\frac{\delta \underline{y}^k}{\delta \underline{r}^k} = \left( A^{kk} \right)^{-1} E_{n_k}^{p_k} \quad \text{for } k = 1, \ldots, s \tag{8}
```

where $E_{n_k}^{p_k}$ is the matrix consisting of the first $p_k$ columns of the identity matrix of order $n_k$,

```math
\frac{\delta \underline{y}^\ell}{\delta \underline{r}^k} = -\left( A^{\ell\ell} \right)^{-1} \sum_{o=k}^{\ell-1} A^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{r}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s. \\
&\text{for } k = 1, \ldots, \ell - 1
\end{aligned} \tag{9}
```

The constrained derivatives of the master-problem objective with respect to both the master-problem physical controls and the subproblem constraint target values follow from the "chain-rule" for differentiation. They are computed as

```math
\frac{\delta F}{\delta \underline{z}^k} = \sum_{\ell=k}^{s} \left[ b^{\ell k} + \sum_{o=k}^{\ell} a^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{z}^k} \right] \quad \text{for } k = 1, \ldots, s, \tag{10}
```

and

```math
\frac{\delta F}{\delta \underline{r}^k} = \sum_{\ell=k}^{s} \sum_{o=k}^{\ell} a^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{r}^k} \quad \text{for } k = 1, \ldots, s, \tag{11}
```

where

```math
a^{\ell k} = \frac{\partial f^\ell}{\partial \underline{y}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell,
\end{aligned} \tag{12}
```

and

```math
b^{\ell k} = \frac{\partial f^\ell}{\partial \underline{z}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s. \\
&\text{for } k = 1, \ldots, \ell
\end{aligned} \tag{13}
```

**[p. A-7, PDF 150]**

Finally, the constrained derivatives of the master-problem constraints with respect to the master-problem physical controls and the subproblem constraint target values follow from a straightforward application of the "chain rule." They are related to the appropriate partial derivatives by the equations

```math
\frac{\delta \underline{C}^\ell}{\delta \underline{z}^k} = D^{\ell k} + \sum_{o=k}^{\ell} G^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{z}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell,
\end{aligned} \tag{14}
```

and

```math
\frac{\delta \underline{C}^\ell}{\delta \underline{r}^k} = \sum_{o=k}^{\ell} G^{\ell o} \frac{\delta \underline{y}^o}{\delta \underline{r}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell,
\end{aligned} \tag{15}
```

where

```math
D^{\ell k} = \frac{\partial \underline{C}^\ell}{\partial \underline{z}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k + 1, \ldots, \ell,
\end{aligned} \tag{16}
```

> **Likely typo:** "$k + 1$" should be $k = 1$, as in the other equations.

and

```math
G^{\ell k} = \frac{\partial \underline{C}^\ell}{\partial \underline{y}^k} \quad
\begin{aligned}
&\text{for } \ell = 1, \ldots, s \\
&\text{for } k = 1, \ldots, \ell.
\end{aligned} \tag{17}
```
