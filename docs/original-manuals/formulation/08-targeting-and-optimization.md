# VIII. Targeting and Optimization

*Formulation manual, p. VIII-1 to VIII-27 (PDF p. 116 to 142)*

**[p. VIII-1, PDF 116]**

POST uses an accelerated projected gradient algorithm (PGA) as the basic targeting/optimization technique. PGA is a combination of Rosen's projection method for nonlinear programming (refs. 3, 4, and 5) and Davidon's variable metric method for unconstrained optimization (ref. 6). The program also contains backup single-penalty function methods that use steepest descent, conjugate gradients, and/or the Davidon method. These standard gradient method are well documented in references 6 and 7 and are only briefly described in the following discussion.

> **Note:** The reference numbers seem to be shifted by one. In the [list of references](09-references.md), Rosen is 4 and 5, Glassman 6, Davidon 7, and Fletcher and Powell 8.

The projected gradient algorithm is an iterative technique designed to solve a general class of nonlinear programming problems. PGA employs cost-function and constraint gradient information to replace the multidimensional optimization problem by an equivalent sequence of one-dimensional searches. In this manner, it solves a difficult multidimensional problem by solving a sequence of simpler problems. In general, at the initiation of the iteration sequence, PGA is primarily a constraint-satisfication algorithm. As the iteration process proceeds, the emphasis changes from constraint satisfaction to cost-function reduction. The logic used to effect this changeover process will be discussed below.

Since numerous analytical developments of this technique are available (see refs 3, 4, and 5), this presentation will primarily emphasize the geometrical aspects of the algorithm. This geometric interpretation clearly motivates the equations and logic contained in PGA, and a basic understanding of these concepts is usually sufficient to enable the user to efficiently use the algorithm.

## Problem Formulation

The projected gradient method solves the following nonlinear programming problem:

Determine the values of the independent variables, $\underline{u}$, that minimize the cost function (optimization variable)

```math
F(\underline{u}), \tag{VIII-1}
```

**[p. VIII-2, PDF 117]**

subject to the constraints (dependent variables)

```math
\underline{c}(\underline{u}) \ge \underline{0}, \tag{VIII-2}
```

where $\underline{u} \in R^m$; $\underline{c}$ is a vector-valued function, i.e., $\underline{c}: R^m \to R^n$; and $F$ is a scalar-valued function, i.e., $F: R^m \to R^1$.

The algorithm is actually more versatile than this simple formulation might indicate. In order to maximize any particular function, say $W(\underline{u})$, all that is required is to define $F(\underline{u}) = -W(\underline{u})$ and determine the minimum of $F(\underline{u})$. The equality constraint case is also contained within the above formulation since constraint equations of the form

```math
c_j(\underline{u}) = 0 \tag{VIII-3}
```

are special cases of Eq (VIII-2).

In the trajectory optimization, the cost function and the constraints are not explicitly a function of the independent variables, but rather depend explicitly on the state variables $\underline{r}_I$, $\underline{V}_I$, $m$, and $Q$. The explicity equations relating the state (dependent) variables to the independent variables are the integrals

```math
\left.
\begin{aligned}
\underline{r}_I &= \underline{r}_{I_o} + \int \underline{V}_I \, dt \\
\underline{V}_I &= \underline{V}_{I_o} + \int \left[ [IB]^{-1} [\underline{A}_{TB} + \underline{A}_{AB}] + \underline{G}_I \right] dt \\
m &= m_o + \int \dot{m} \, dt \\
Q &= \int \dot{Q} \, dt.
\end{aligned}
\right\} \tag{VIII-4}
```

**[p. VIII-3, PDF 118]**

If $\underline{x}_n$ denotes the above state variables of the system being simulated at the $n^{th}$ event, and $\underline{x}_n^+$ and $\underline{x}_n^-$ denote the value of $\underline{x}_n$ on the plus and minus sides of that event, then

```math
\underline{x}_{n+1}^- = T_n\left[ \underline{x}_n^+, \underline{u}_n \right], \tag{VIII-5}
```

where $\underline{u}_n$ are the independent variables in phase $n$, and $T_n$ represent the solution of the state differential equations over phase $n$. The values of the state variables on the positive side of event $n$ are then

```math
\underline{x}_n^+ = \underline{x}_n^- + \Delta\underline{x}_n \tag{VIII-6}
```

where $\Delta\underline{x}_n$ represents the discontinuity in state (e.g., velocity impulse at the $n^{th}$ event).

The cost function and the trajectory constraints are computed at the positive side of the specified events, and are therefore given by

```math
F(\underline{u}) = f\left( \underline{x}_{\nu_f}^+ \right) \tag{VIII-7}
```

and

```math
\underline{c}(\underline{u}) = \begin{bmatrix}
\underline{c}_{\nu_1} \left( \underline{x}_{\nu_1}^+ \right) \\
\vdots \\
\underline{c}_{\nu_j} \left( \underline{x}_{\nu_j}^+ \right)
\end{bmatrix}, \tag{VIII-8}
```

where $\nu_f$ denotes the event at which the optimization variable is specified and $\nu_j$ denotes the events at which the dependent variables are specified. This generality enables the program to solve problems in which intermediate constraints are defined, as well as problems where the cost function is not specified at the final event.

**[p. VIII-4, PDF 119]**

The trajectory propagator, $T_n$, can represent either numerical integration or analytical Keplerian equations.

## Fundamental Concepts and Nomenclature

To facilitate the discussion of the projected gradient algorithm, the following nomenclature and basic concepts will be introduced.

A real k-dimensional Euclidean vector space is denoted by $R^k$, and $\underline{x}$ denotes a column matrix whose elements are $x_i$, where $i = 1, 2, \ldots, k$. The vector inequality $\underline{x} \ge 0$ implies $x_i \ge 0$ for each $i$, and $A'$ denotes the transpose of the real matrix $A$.

The cost gradient is an m-vector of partial derivatives denoted as $\underline{\nabla} F$ or $\partial F / \partial\underline{u}$, and is defined as

```math
(\underline{\nabla} F)_j = \frac{\partial F}{\partial u_j}. \tag{VIII-9}
```

The gradient to the $i^{th}$ constraint is similarly represented.

The Jacobian matrix of the constraint vector function with respect to the independent variable is a matrix whose $i^{th}$ row is the gradient vector $\underline{\nabla} c_i$. This matrix is denoted as

```math
J(\underline{u}) = \frac{\partial \underline{c}}{\partial \underline{u}} \tag{VIII-10}
```

and contains $n$ rows and $m$ columns. Clearly,

```math
J_{ij} = \frac{\partial c_i}{\partial u_j}. \tag{VIII-11}
```

**[p. VIII-5, PDF 120]**

The $j^{th}$ constraint is said to be active at $\hat{\underline{u}}$ if and only if

a)

```math
c_j(\hat{\underline{u}}) < 0, \tag{VIII-12}
```

An active constraint is said to be unconstraining if and only if

b)

```math
c_j(\hat{\underline{u}}) = 0 \text{ and } r_j = \left[ (SS')^{-1} S\underline{g} \right]_j \le 0. \tag{VIII-13}
```

> **Note:** $\underline{g}$ is not defined here. According to the next paragraph, it is the gradient of the cost function, $\underline{\nabla} F$.
>
> **Doubtful:** (VIII-12) shows a plain $<$. Constraints with $c_j = 0$ are treated as active in (VIII-13), so $\le$ may be meant. The scan shows no line below the sign.

Condition a) implies that the $j^{th}$ constraint is either violated at $\hat{\underline{u}}$, while b) indicates that the negative of the cost function gradient "points" outside the feasible region.

The *sensitivity matrix* is that matrix whose rows are the gradients to the active constraints, and is denoted by

```math
S(\underline{u}) = \frac{\partial \underline{e}}{\partial \underline{u}}, \tag{VIII-14}
```

where $\underline{e}$ is the $n_a$-vector of active constraints. Equality constraints are always active and thus are loaded into the upper elements of the $\underline{e}$. Thus, $\underline{e}$ is essentially the *error vector* for the active constraints. The *error function* is defined to be

```math
E(\underline{u}) = \underline{e}'\underline{e}. \tag{VIII-15}
```

The sensitivity matrix, $S$, is obtained from the Jacobian matrix, $J$, simply by deleting those rows that correspond to inactive constraints.

Corresponding to each constraint function $c_i(\underline{u})$ is a *boundary hypersurface*, $B_i$, defined by

```math
B_i = \left\{ \underline{u} : c_i(\underline{u}) = 0 \right\}. \tag{VIII-16}
```

Clearly, $B_i$ is an $m-1$ dimensional nonlinear manifold. It can, however, be approximated at each point $\hat{\underline{u}}$ in $R^m$ by an $m-1$ dimensional linear manifold

```math
C_i(\hat{\underline{u}}) = \left\{ \underline{u} : \underline{\nabla} c_i'(\hat{\underline{u}}) \, (\underline{u} - \hat{\underline{u}}) + c_i(\hat{\underline{u}}) = \underline{0} \right\}. \tag{VIII-17}
```

**[p. VIII-6, PDF 121]**

The *feasible region* for the $i^{th}$ inequality constraint is the half-space in the independent-variable space defined by the set

```math
R_i = \left\{ \underline{u} ; c_i(\underline{u}) \ge 0 \right\}, \tag{VIII-18}
```

while the complete feasible region for all of the constraints is

```math
R = \bigcap_{i=1}^{n} R_i. \tag{VIII-19}
```

The boundary of the complete feasible region must be

```math
B(R) = \bigcup_{i=1}^{n} (B_i \cap R) \tag{VIII-20}
```

The intersection in the preceding equation is required to select from the unbounded boundary, $B_i$, of the feasible region of the $i^{th}$ constraint that portion which is adjacent to the feasible region, $R$, for all of the constraints.

At any particular $\hat{\underline{u}} \in R^m$ it is useful to define the *local boundary* hypersurface, $B(\hat{\underline{u}})$, to the complete feasible region as the intersection of the active constraints at $\hat{\underline{u}}$. Let $N(\hat{\underline{u}})$ denote the set of indices of the $\hat{n}_a$ tight constraints at $\hat{\underline{u}}$. Then, symbolically,

```math
B(\hat{\underline{u}}) = \bigcap_{i \in K(\hat{\underline{u}})} B_i \tag{VIII-21}
```

Clearly $B(\hat{\underline{u}})$ is an $m-k_a$ dimensional nonlinear manifold in the m-dimensional independent variable space.

An $m-k_a$ dimensional linear manifold $C(\hat{\underline{u}})$ approximating $B(\hat{\underline{u}})$ is the intersection of the active linearized constraints at $\hat{\underline{u}}$; that is,

> **Note:** The original mixes two notations: $N(\hat{\underline{u}})$ and $K(\hat{\underline{u}})$ are the same set, and $k_a$ is the same as $\hat{n}_a$, the number of active constraints.

**[p. VIII-7, PDF 122]**

```math
C(\hat{\underline{u}}) = \bigcap_{i \in K(\hat{\underline{u}})} C_i(\underline{u}) \tag{VIII-22}
```

```math
= \left\{ \underline{u} : S(\hat{\underline{u}}) (\underline{u} - \hat{\underline{u}}) + \underline{e}(\hat{\underline{u}}) = \underline{0} \right\} \tag{VIII-23}
```

Now let $\tilde{Q}(\hat{\underline{u}})$ denote the linear space spanned by the gradients to the active constraints; that is,

```math
\tilde{Q}(\hat{\underline{u}}) = \left\{ \underline{u} : \exists \; \alpha_1, \ldots, \alpha_{n_a} \text{ for which } \underline{u} = \sum_{i=1}^{k_a} \alpha_j S_{ij}(\hat{\underline{u}}) \right\} \tag{VIII-24}
```

> **Likely typo:** The sum runs over $i$, so the coefficient should be $\alpha_i$ instead of $\alpha_j$.

and let $Q(\hat{\underline{u}})$ denote the orthogonal complement to $\tilde{Q}(\hat{\underline{u}})$; that is,

```math
R^m = Q(\hat{\underline{u}}) \oplus \tilde{Q}(\hat{\underline{u}}). \tag{VIII-25}
```

It can be shown that $Q(\hat{\underline{u}})$ is the unique linear space that can be translated to obtain the linear manifold $C(\hat{\underline{u}})$.

Furthermore there exist unique orthogonal projection operators $P(\hat{\underline{u}})$ and $\tilde{P}(\hat{\underline{u}})$ that resolve any vector in the independent-variable space into its corresponding components in $Q(\hat{\underline{u}})$ and $\tilde{Q}(\hat{\underline{u}})$, respectively; that is, for any $\underline{u} \in R^m$

```math
\underline{u} = P(\hat{\underline{u}})\underline{u} + \tilde{P}(\hat{\underline{u}})\underline{u}, \tag{VIII-26}
```

where

```math
P(\hat{\underline{u}})\underline{u} \in Q(\hat{\underline{u}}) \text{ and } \tilde{P}(\hat{\underline{u}})\underline{u} \in \tilde{Q}(\hat{\underline{u}}). \tag{VIII-27}
```

In particular,

```math
\tilde{P} = S'(SS')^{-1} S \tag{VIII-28}
```

and

```math
P = I - \tilde{P}. \tag{VIII-29}
```

**[p. VIII-8, PDF 123]**

An additional concept is the idea of problem scaling. The purpose of problem scaling is to increase the efficiency of the targeting/optimization algorithms by transforming the original problem into an equivalent problem that is numerically easier to solve.

To numerically scale a problem, two general types of scaling are required: (1) independent-variable scaling, and (2) dependent-variable scaling. Independent-variable scaling is accomplished by defining a positive diagonal scaling matrix, $W_u$, such that, the *weighted independent variables* are given by

```math
\tilde{\underline{u}} = \left[ W_u \right] \underline{u}. \tag{VIII-30}
```

Simularly, dependent-variable weighting is accomplished by defining an optimization-variable scale factor, $W_F$, and a positive, diagonal, dependent-variable scaling matrix, $W_e$, such that the *weighted optimization variable* is

```math
P_1 = W_F F(\underline{u}) \tag{VIII-31}
```

and the *weighted dependent variables* are given by

```math
\tilde{\underline{c}}(\underline{u}) = \left[ W_e \right] \underline{c} \left( W_u^{-1} \tilde{\underline{u}} \right), \tag{VIII-32}
```

yielding a *weighted error function*

```math
P_2 = \tilde{\underline{e}}'\tilde{\underline{e}} \; (\gamma). \tag{VIII-33}
```

The program contains several options for computing the independent-variable weighting matrix. However, the option most often used is the percentage scaling matrix

```math
\left[ W_u \right]_{ii} = \frac{1}{|u_i|}. \tag{VIII-34}
```

> **Doubtful:** The bars around $u_i$ are almost gone in the scan, only a trace of the left one is left. The text above asks for a *positive* matrix, which needs the bars.

**[p. VIII-9, PDF 124]**

The dependent-variable weighting matrix is always computed as the reciprocal of the constraint tolerances, and is given by

```math
\left[ W_e \right]_{ii} = \frac{1}{\epsilon_i}, \tag{VIII-35}
```

where $\epsilon_i$ is the tolerance for the $i^{th}$ constraint. The optimization scale factor is merely input so that $P_2$ is approximately equal to one.

> **Likely typo:** The scale factor $W_F$ only appears in $P_1$ (VIII-31), so $P_1$ is probably meant instead of $P_2$.

For simplicity, the following discussion of the algorithm assumes an appropriately scaled problem. However, the scaled equations can be obtained by making the following simple substitutions:

- $\underline{u}$ replaced by $\tilde{\underline{u}}$
- $F$ replaced by $P_1$
- $\underline{c}$ replaced by $\tilde{\underline{c}}$
- $E$ replaced by $P_2$
- $S$ replaced by $\left[ W_e \right] [S] \left[ W_u \right]^{-1}$
- $\underline{\nabla} F$ replaced by $W_F W_u^{-1} \underline{\nabla} F$.

> **Doubtful:** The $E$ in the list is damaged in the scan. It fits the error function (VIII-15) and (VIII-33).

The final key concept employed by PGA is the idea of a direction of search. Heuristically, the direction of search is nothing more than a particular line in the independent-variable space along which the constraint error is reduced, or along which the cost-function is decreased. In a more precise sense, the direction of search at $\hat{\underline{u}}$ is a half-ray emanating from $\hat{\underline{u}}$. Thus, for any positive scalar, $\gamma$, the equation

```math
\underline{u} = \hat{\underline{u}} + \gamma\hat{\underline{s}} \tag{VIII-36}
```

sets the limits of this half-ray and represents "movement" in the direction $\hat{\underline{s}}$ from $\hat{\underline{u}}$. This is illustrated in figure VIII-1.

**[p. VIII-10, PDF 125]**

> **Figure VIII-1.- Direction of Search in the Independent-Variable Space:** Axes $u_1$, $u_2$, $u_3$. Two arrows from the origin point to $\hat{\underline{u}}$ and $\underline{u}$. A third arrow, $\gamma\hat{\underline{s}}$, points from $\hat{\underline{u}}$ to $\underline{u}$.

If $\hat{\underline{s}}$ is a unit vector, then $\gamma$ represents the actual distance "moved" in the direction $\hat{\underline{s}}$. This concept of direction-of-search is particularly important since it enables the m-dimensional nonlinear programming problem to be replaced by a sequence (hopefully finite) of one-dimensional minimizations. What remains to be explained then is: (1) how to select the direction-of-search; and (2) how to determine the step size in that direction. All "direct" optimization methods employ this concept and, hence, differ only in their answers to the two preceding questions. The technique by which $\underline{s}_n$ and $\gamma_n$ are selected by PGA will be described in subsequent sections.

## Direction of Search

The projected gradient method uses two basic search directions. For this discussion, they will be termed the constraint and optimization directions, respectively. PGA proceeds by taking successive steps in one or the other of these two directions. The computation of each of these search directions is described below at a particular point $\hat{\underline{u}}$ in the independent-variable space where $\hat{n}_a$ of the constraints are active.

**[p. VIII-11, PDF 126]**

### Constraint direction

The constraint direction depends critically on the number of active constraints. Three cases are distinguished below:

1) **Case 1.-** If $\hat{n}_a < m$, then that unique control correction $\Delta\hat{\underline{u}}$ is sought, which solves the linearized constraint equation

```math
S(\hat{\underline{u}}) \, \Delta\underline{u} + \underline{e}(\hat{\underline{u}}) = \underline{0} \tag{VIII-37}
```

and minimizes the length of $\Delta\underline{u}$. The solutions to the preceding vector equations define the $m-\hat{n}_a$ dimensional linear manifold $C(\hat{\underline{u}})$, which approximates the local boundary at $\hat{\underline{u}}$ as described in detail in the preceding section. The desired minimum norm correction, $\Delta\hat{\underline{u}}$, is then the vector of minimum length in the indepdendent-variable space from $\hat{\underline{u}}$ to the linear manifold $C(\hat{\underline{u}})$. Analytically, it is given as

```math
\Delta\hat{\underline{u}} = -S'[SS']^{-1} \underline{e}(\hat{\underline{u}}). \tag{VIII-38}
```

This correction is illustrated in figure VIII-2.

The direction of search then is simply taken to be this minimum-norm correction to the locally active linearized constraints; that is,

```math
\underline{s}^c(\hat{\underline{u}}) = \Delta\hat{\underline{u}}. \tag{VIII-39}
```

> **Figure VIII-2.- Illustration of Minimum-Norm Constraint, Direction for $\hat{n}_a = 2 < m = 3$:** Two planes (first and second linearized constraint) intersect in a line, $C(\hat{\underline{u}})$. The minimum-norm correction $\Delta\hat{\underline{u}}$ goes from the point $\hat{\underline{u}}$ to this line, perpendicular to it.

**[p. VIII-12, PDF 127]**

2) If $\hat{n}_a = m$, then the linearized local boundary $C(\hat{\underline{u}})$ reduces to a single point. Thus, there is a unique solution to the linearized constraint equations without the additional requirement that the length of the independent-variable correction be minimized. The minimum-norm correction formula then reduces to the familar Newton-Raphson formula for solving $m$ equations in $m$ unknowns; namely

```math
\Delta\hat{\underline{u}} = -S^{-1} \, \underline{e}(\hat{\underline{u}}). \tag{VIII-40}
```

The Newton-Raphson correction is illustrated geometrically in figure VIII-3.

> **Figure VIII-3.- Illustration of Newton-Raphson Constraint, Direction for $\hat{n}_a = m = 3$:** Three planes (first, second and third linearized constraint) intersect in a single point, $C(\hat{\underline{u}})$. The Newton-Raphson correction $\Delta\hat{\underline{u}}$ goes from $\hat{\underline{u}}$ to this point.

The direction of search is taken to be this unique correction vector satisfying the linearized constraints; that is,

```math
\underline{s}^c(\hat{\underline{u}}) = \Delta\hat{\underline{u}}. \tag{VIII-41}
```

**[p. VIII-13, PDF 128]**

3) If $\hat{n}_a > m$, then $C(\hat{\underline{u}})$ is empty, since a simultaneous solution of all of the linearized constraint equations does not exist. Hence, an entirely new method for choosing the search direction must be devised. PGA deals with this problem by seeking the unique independent-variable correction $\Delta\hat{\underline{u}}$ that minimizes the sum of the squares of the deviations from the linearized constraints. Thus, the function

```math
f(\Delta\underline{u}) = \left| S(\hat{\underline{u}}) \, \Delta\underline{u} + \underline{e}(\hat{\underline{u}}) \right|^2 \tag{VIII-42}
```

is minimized with respect to $\Delta\underline{u}$. Gauss demonstrated that the formula for this "least squares" correction is

```math
\Delta\hat{\underline{u}} = -(S'S)^{-1} \, S'\underline{e}(\hat{\underline{u}}). \tag{VIII-43}
```

Figure VIII-4 illustrates the least-squares correction pictorially. As in the preceding two cases, the search direction is then taken to be this optimal correction; that is,

```math
\underline{s}^c(\hat{\underline{u}}) = \Delta\hat{\underline{u}}. \tag{VIII-44}
```

> **Figure VIII-4.- Illustration of Least-Squares Constraint, Direct for $n_a = 4 > m = 3$:** Four planes form a pyramid, so they have no common point. The least-squares correction $\Delta\hat{\underline{u}}$ goes from $\hat{\underline{u}}$ to a point inside the pyramid.

**[p. VIII-14, PDF 129]**

### Optimization direction

When the number of active constraints is less than the number of independent variables, it is then possible to reduce the nonminimal cost-function. Obviously the steepest descent direction, $-\underline{\nabla} F(\hat{\underline{u}})$, would be the best local search direction for reducing the cost function. Such a direction, however, would generally produce unacceptable constraint violations. To avoid this difficulty PGA orthogonally projects the unconstrained negative gradient, $-\underline{\nabla} F(\hat{\underline{u}})$, into a direction parallel to the local linearized constraint boundary $C(\hat{\underline{u}})$. By searching in the direction of this negative-projected gradient the algorithm can guarantee that there is no further constraint violation than that of $\hat{\underline{u}}$ for the case of linear constraints. To calculate this direction, it is only necessary to apply to the unconstrained negative gradient the projection operator $P(\hat{\underline{u}})$, which maps any vector in the independent-variable space into its component in $Q(\hat{\underline{u}})$, the unique linear space that can be translated into coincidence with the linear manifold $C(\hat{\underline{u}})$. Thus,

```math
\left.
\begin{aligned}
\underline{s}^o(\hat{\underline{u}}) &= -P(\hat{\underline{u}}) \, \underline{\nabla} F(\hat{\underline{u}}) \\
&= -[I - \tilde{P}(\hat{\underline{u}})] \, \underline{\nabla} F(\hat{\underline{u}}) \\
&= -[I - S'(SS')^{-1} S(\hat{\underline{u}})] \, \underline{\nabla} F(\hat{\underline{u}})
\end{aligned}
\right\} \tag{VIII-45}
```

The direction of search for the accelerated projected gradient method is

```math
\underline{s}_n^o(\hat{\underline{u}}) = -H_n \, P \, \underline{\nabla} F(\hat{\underline{u}}) \tag{VIII-46}
```

where

```math
H_0 = I \tag{VIII-47}
```

and

```math
\left.
\begin{aligned}
H_n &= H_{n-1} + A_n + B_n, \text{ where } n = 2 \\
A_n &= \left[ \Delta\underline{x}_n \, \Delta\underline{x}_n' \right] / \Delta\underline{x}_n' \, \underline{g}_n, \\
B_n &= -\left[ H_{n-1} \, \underline{g}_n \underline{g}_n' H_{n-1}' \right] / \underline{g}_n' H_{n-1} \underline{g}_n, \\
\Delta\underline{x}_n &= \underline{u}_n - \underline{u}_{n-1}, \\
\underline{g}_n &= \underline{\nabla} F(\underline{u}_n) - \underline{\nabla} F(\underline{u}_{n-1}).
\end{aligned}
\right\} \tag{VIII-48}
```

> **Likely typo:** "where $n = 2$" should probably be $n \ge 2$, as in Davidon's method on p. VIII-16.
>
> **Note:** Here, $\underline{g}_n$ is the *change* of the gradient between two iterations. In (VIII-13), $\underline{g}$ is the gradient itself.

**[p. VIII-15, PDF 130]**

Figure VIII-5 illustrates the direction of the negative-projected gradient for the case of a single active constraint.

> **Figure VIII-5.- Direction of Negative-Projected Gradient for $n_a = 1$ and $m = 3$ (Feasible region is that region inside paraboloid, above lower plane, and below upper plane; cost-function is vertical height):** A paraboloid of revolution (the sole active constraint) between two horizontal planes (the first and second inactive constraint). A tangent plane touches the paraboloid at $\underline{u}$ (the linearized approximation to the sole active constraint). From there, the unconstrained negative gradient points straight down, and the negative projected gradient points down along the tangent plane.

If there are no equality constraints, and if all the inequality constraints are inactive, then $S$ is the zero matrix and the direction of search becomes the standard deflected gradient direction

```math
\underline{s}^o(\hat{\underline{u}}) = -H_n \, \underline{\nabla} F(\hat{\underline{u}}). \tag{VIII-49}
```

Similarly, if the single-penalty-function methods are used, then the directions of search that minimize

```math
P_2 = F + W \, \underline{e}'\underline{e} \tag{VIII-50}
```

are:

1) Steepest-descent method

```math
\underline{s}^o(\hat{\underline{u}}) = -\underline{\nabla} P_2(\hat{\underline{u}});
```

> **Note:** $P_2$ is used for two different things: the weighted error function in (VIII-33), and the cost function with the penalty term here.

**[p. VIII-16, PDF 131]**

2) Conjugate gradient method (steepest-descent starter)

```math
\underline{s}_n^o = -\underline{\nabla} P_2 \, \underline{u}_n + \left[ \frac{\underline{\nabla} P_2'(\underline{u}_n) \, \underline{\nabla} P_2(\underline{u}_n)}{\underline{\nabla} P_2'(\underline{u}_{n-1}) \, \underline{\nabla} P_2(\underline{u}_{n-1})} \right] \underline{s}_{n-1}, \text{ where } n > 2,
```

> **Likely typo:** The first term should be the gradient *at* $\underline{u}_n$, so $-\underline{\nabla} P_2(\underline{u}_n)$. The parentheses are missing. It is also likely that $n \ge 2$ is meant, as in the next method.

3) Davidon's method (steepest-descent starter)

```math
\underline{s}_n^o = -H_n \, \underline{\nabla} P_2(\underline{u}_n), \text{ where } n \ge 2
```

and

```math
H_n = H_{n-1} + A_n + B_n,
```

where $A_n$ and $B_n$ have the same definitions as in the accelerated projected gradient mode.

## Step-Size Calculation

At any particular point $\hat{\underline{u}}$ in the independent-variable space, the PGA algorithm proceeds by reducing the multidimensional problem to a one-dimensional search along the constraint direction to minimize the sum of the squares of the constraint violations, or along the optimization direction to minimize the estimated net cost-function. In either case, once the initial point $\hat{\underline{u}}$ and the direction of search $\hat{\underline{s}}$ are specified, the problem reduces to the numerical minimization of a function of a single variable--namely, the step size. PGA performs this numerical minimization via polynominal interpolation, based on function values along the search ray and the function's value and slope at the starting point. Consider then, in detail, the calculation of this latter pair of quantities for the respective functions associated with the constraint and optimization directions.

### Constraint direction

The function to be minimized along the constraint direction, $\hat{\underline{s}}^c$, is the sum of the squares of the constraint violations; namely

```math
h_c(\gamma) = \left| \underline{e}\left( \hat{\underline{u}} + \gamma\hat{\underline{s}}^c \right) \right|^2. \tag{VIII-51}
```

> **Doubtful:** The equation is damaged in the scan. $\gamma$, the bars and the square are almost gone. They follow from the text and from (VIII-52).

**[p. VIII-17, PDF 132]**

Clearly

```math
h_c(0) = \left| \underline{e}(\hat{\underline{u}}) \right|^2. \tag{VIII-52}
```

Differentiation via the chain rule yields

```math
h_c'(0) = 2\underline{e}'(\hat{\underline{u}}) S(\hat{\underline{u}}) \hat{\underline{s}}^c. \tag{VIII-53}
```

Recall that the search direction $\hat{\underline{s}}^c$ was obtained as an independent-variable correction either satisfying all the linearized constraint equations if $\hat{n}_a \le m$, or minimizing their violation if $m < \hat{n}_a$. Thus, if the constraints are reasonably linear, a good initial estimate for the $\gamma$ minimizing $h_c$ is one.

### Optimization direction

The function to be minimized along the optimization direction, $\hat{\underline{s}}^o$, is the estimated net cost-function which is defined as

```math
h_o(\gamma) =
\underbrace{F\left( \hat{\underline{u}} + \gamma\hat{\underline{s}}^o \right) - F(\hat{\underline{u}})}_{(1)}
+ \underbrace{\underline{\nabla}'F(\hat{\underline{u}}) \left[ -S'(SS')^{-1} \, \underline{e}\left( \hat{\underline{u}} + \gamma\hat{\underline{s}}^o \right) \right]}_{(2)}. \tag{VIII-54}
```

(1): change in cost-function produced by step of length $\gamma$ along $\hat{\underline{s}}^o$

(2): linearized approximation to change in cost-function required to perform minimum-norm correction back to the feasible region

Clearly

```math
h_o(0) = -\underline{\nabla}'F(\hat{\underline{u}}) \, S'(SS')^{-1}(\hat{\underline{u}}) \, \underline{e}(\hat{\underline{u}}). \tag{VIII-55}
```

By expanding $h_o$ in a Taylor series in $\gamma$ about $\gamma = 0$, and by making use of the fact that $\tilde{P}\hat{\underline{s}}^o = \underline{0}$ since $\hat{\underline{s}}^o$ lies in $Q(\hat{\underline{u}})$, it can be shown that

```math
h_o'(0) = \underline{\nabla}'F(\hat{\underline{u}}) \, \hat{\underline{s}}^o. \tag{VIII-56}
```

These properties of $h_o$ are illustrated in figure 25.

> **Note:** "Figure 25" is figure VIII-6.

**[p. VIII-18, PDF 133]**

> **Figure VIII-6.- Properties of Estimated Net Cost Function:** The cost index over the step length $\gamma$, with three curves.
> - "Change in cost function along direction of search" starts at the origin and falls, with a decreasing slope.
> - "Estimated change in cost function due to constraint correction" starts above the origin with slope 0 and rises faster and faster.
> - "Estimate net cost function" is the sum of both. It starts at the same point as the second curve, with the same slope as the first curve ("equal slopes"). It falls until its minimum at $\gamma_o$ ("optimal step length") and then rises.

Both the constraint and optimization directions are based on a sensitivity matrix that depends critically on which constraints are active. Hence, for searches in either direction, it is important to limit the step size so that the set of active constraints does not grow. Such a limit can be obtained based on linear approximation and suffices to deal with inactive constraints becoming active.

The reverse situation--of active constraints becoming inactive--poses no difficulty. To see this, note that because of our treatment of the active constraints as linear manifolds, a first-order approximation of the distance to a particular active constraint boundary would not change along the optimization direction. Furthermore, along the constraint direction any change in the status of an active constraint will be appropriately treated by minimizing $h_c$ with respect to the step length.

**[p. VIII-19, PDF 134]**

Let $K(\hat{\underline{u}})$ denote the set of active constraint indices at $\hat{\underline{u}}$, and let

```math
r_k = \underline{s}'(\hat{\underline{u}}) \, \underline{\nabla} c_k(\hat{\underline{u}}), \tag{VIII-57}
```

where $\underline{s}(\hat{\underline{u}})$ is the search direction at vector $\hat{\underline{u}}$. Then assign to each $k$ in $K$ the number

```math
\lambda(k) = \begin{cases}
-c_k(\hat{\underline{u}})/r_k & \text{if } r_k < 0 \\
R & \text{if } r_k \ge 0
\end{cases} \tag{VIII-58}
```

where $R$ is a very large real number. Then $\lambda(k)$ is a linear approximation to the distance along the search ray from $\hat{\underline{u}}$ to the boundary, $B_k$, of the $k^{th}$ constraint. Hence a resonable upper bound for the step length is

```math
\lambda = \min_{k \in K} \, [\lambda(k)]. \tag{VIII-59}
```

> **Likely typo:** The set should contain the *inactive* constraints. The limit is there "to deal with inactive constraints becoming active" (p. VIII-18), and $-c_k/r_k$ is only a positive distance if $c_k > 0$, so for a constraint which is not violated.

## One-Dimensional Minimization

Monovariant minimization in PGA is performed exclusively by polynominal interpolation. First the actual function, $f$, to be minimized is fitted with one or more quadratic or cubic polynominals until a sufficiently accurate curve fit, $p$, is obtained; that is,

```math
p(\gamma) = \sum_{i=0}^{n} a_i \gamma^i \approx f(\gamma) \text{ for all } \gamma \text{ of interest.} \tag{VIII-60}
```

Then the independent variable value, $\gamma^m$, that minimizes $f$ is approximated by the value, $\gamma_p^m$, which minimizes $p$. Clearly, $\gamma_p^m$ can be determined analytically if $n \le 3$.

**[p. VIII-20, PDF 135]**

The minimization routine makes ingenious use of all the information it accumulates about $f$ to obtain a good curve fit. First, $f$ is fitted with a quadratic polynominal, $p_1$, based on:

1) $f(0)$
2) $f'(0)$
3) $f\left( \gamma_o^m \right)$, where $\gamma_o^m > 0$ is an initial estimate of the $\gamma$ value that minimizes $f$.

The coefficients of this quadratic polynominal are then calculated from the formulas:

```math
\left.
\begin{aligned}
a_0 &= f(0) \\
a_1 &= f'(0) \\
a_2 &= \left[ f\left( \gamma_o^m \right) - a_0 \right] / {\gamma_o^m}^2 + a_1 / \gamma_o^m.
\end{aligned}
\right\} \tag{VIII-61}
```

> **Typo:** The last sign in $a_2$ must be a minus. This follows from $p_1(\gamma_o^m) = f(\gamma_o^m)$, and was confirmed with a numerical test. Correct is:
>
> $a_2 = \left[ f\left( \gamma_o^m \right) - a_0 \right] / {\gamma_o^m}^2 - a_1 / \gamma_o^m$

The value of the independent variable that minimizes this polynominal is

```math
\gamma_1^m = -a_1 / 2a_2. \tag{VIII-62}
```

If $\gamma_1^m$ and $\gamma_0^m$ do not differ significantly, $\gamma^m$ is taken to be $\gamma_1^m$ and the minimization procedure is considered complete. Similarly, if $p_i\left( \gamma_1^m \right)$ is not significantly different from $f\left( \gamma_1^m \right)$, then $\gamma^m$ is taken to be equal to $\gamma_1^m$ and the process is terminated. Otherwise $f$ is fitted with a cubic polynominal, $p_2$, based on

> **Likely typo:** $p_i$ should be $p_1$.

1) $f(0)$
2) $f'(0)$
3) $f\left( \gamma_0^m \right)$ and $\gamma_0^m > 0$
4) $f\left( \gamma_1^m \right)$.

**[p. VIII-21, PDF 136]**

If $f$ is fitted using $p_2$, then coefficients are calculated from the following formulas:

```math
\left.
\begin{aligned}
a_0 &= f(0) \\
a_1 &= f'(0) \\
\lambda &= \max\left( \gamma_0^m, \gamma_1^m \right) \\
\alpha &= \min\left( \gamma_0^m, \gamma_1^m \right) / \lambda \\
a_2 &= [\lambda a_1 \alpha + a_0(1 + \alpha) + (\alpha^2 f(\lambda) - f(\alpha\lambda))/(1 - \alpha)] / (\lambda^3\alpha^2) \\
a_3 &= [(f(\alpha\lambda) - \alpha^3 f(\lambda))/(1 - \alpha) - \lambda\alpha(1 + \alpha)a_1 - (1 + \alpha = \alpha^2)a_0] / (\lambda^2\alpha^2)
\end{aligned}
\right\} \tag{VIII-63}
```

> **Typo:** Two errors, both confirmed with a numerical test:
> - $a_2$ and $a_3$ are swapped. The formula printed for $a_2$ gives $a_3$, and the other way round.
> - In the second formula, "$1 + \alpha = \alpha^2$" must be $1 + \alpha + \alpha^2$.
>
> Correct is:
>
> $a_2 = [(f(\alpha\lambda) - \alpha^3 f(\lambda))/(1 - \alpha) - \lambda\alpha(1 + \alpha)a_1 - (1 + \alpha + \alpha^2)a_0] / (\lambda^2\alpha^2)$
>
> $a_3 = [\lambda a_1 \alpha + a_0(1 + \alpha) + (\alpha^2 f(\lambda) - f(\alpha\lambda))/(1 - \alpha)] / (\lambda^3\alpha^2)$

The value of the independent variable, $\lambda_2^m$, that minimizes this cubic polynomial is

```math
\gamma_2^m = \left( -a_2 + \sqrt{a_2^2 - 3a_3a_1} \right) / 3a_3. \tag{VIII-64}
```

> **Likely typo:** $\lambda_2^m$ in the text is $\gamma_2^m$ in the equation.

If $\gamma_2^m$ and $\gamma_1^m$ do not differ significantly, $\gamma^m$ is taken to be $\gamma_2^m$ and the minimization is stopped. Similarly, if $p_2\left( \gamma_2^m \right)$ is not significantly different from $f\left( \gamma_2^m \right)$, then $\gamma^m$ is taken to be equal to $\gamma_2^m$ and the procedure is terminated.

If none of these stopping conditions is met, a third quadratic curve-fit is attempted. The accumulated set of sample points on $f$, namely $[0, f(0)]$, $\left[ \gamma_0^m, f\left( \gamma_0^m \right) \right]$, $\left[ \gamma_1^m, f\left( \gamma_1^m \right) \right]$, and $\left[ \gamma_2^m, f\left( \gamma_2^m \right) \right]$, is arranged in the order of their ascending abscissa values. Then the first point whose ordinate value is less than that of the following point is selected.

To simplify the notation in the following pages, relable this point as $[\gamma_2, f(\gamma_2)]$, the preceding point as $[\gamma_1, f(\gamma_1)]$, and the following point as $[\gamma_3, f(\gamma_3)]$.

**[p. VIII-22, PDF 137]**

Another quadratic polynomial, $p_3$, is then fitted to

1) $f(\gamma_1)$
2) $f(\gamma_2)$
3) $f(\gamma_3)$.

The formulas for these quadratic coefficients are as follows:

```math
\left.
\begin{aligned}
b_{ij} &= \gamma_i\gamma_j \\
c_{ij} &= \gamma_i + \gamma_j \\
d_{ij} &= \gamma_i - \gamma_j \\
a_0 &= \frac{b_{23}}{d_{12}d_{13}} f(\gamma_1) + \frac{b_{13}}{d_{21}d_{23}} f(\gamma_2) + \frac{b_{12}}{d_{31}d_{32}} f(\gamma_3) \\
a_1 &= \frac{c_{23}}{d_{12}d_{13}} f(\gamma_1) - \frac{c_{13}}{d_{21}d_{23}} f(\gamma_2) - \frac{c_{12}}{d_{31}d_{32}} f(\gamma_3) \\
a_2 &= \frac{1}{d_{12}d_{13}} f(\gamma_1) + \frac{1}{d_{21}d_{23}} f(\gamma_2) + \frac{1}{d_{31}d_{32}} f(\gamma_3).
\end{aligned}
\right\} \tag{VIII-65}
```

> **Typo:** The minus at the beginning of $a_1$ is missing. All three terms are negative, which was confirmed with a numerical test. Correct is:
>
> $a_1 = -\frac{c_{23}}{d_{12}d_{13}} f(\gamma_1) - \frac{c_{13}}{d_{21}d_{23}} f(\gamma_2) - \frac{c_{12}}{d_{31}d_{32}} f(\gamma_3)$

The value of the independent variable that minimizes this quadratic is

```math
\gamma_3^m = -a_1 / 2a_2. \tag{VIII-66}
```

If $\gamma_3^m$ and $\gamma_2^m$ do not differ significantly, $\gamma_m$ is taken to be $\gamma_3^m$ and the search is discontinued. On the other hand, if $p_3\left( \gamma_3^m \right)$ is not significantly different from $f\left( \gamma_3^m \right)$, then $\gamma^m$ is taken to be $\left( \gamma_3^m \right)$ and the process is terminated.

If neither of these stopping conditions is met, then a cubic polynomial is fitted to

**[p. VIII-23, PDF 138]**

1) $f(\gamma_1), \gamma_1$
2) $f(\gamma_2), \gamma_2$
3) $f(\gamma_3), \gamma_3$
4) $f(\gamma_4), \gamma_4 = \gamma_3^m$.

The formulas for these coefficients are as follows:

```math
\left.
\begin{aligned}
D_1 &= (\gamma_2 - \gamma_1)(\gamma_3 - \gamma_1)(\gamma_4 - \gamma_1) \\
D_2 &= (\gamma_1 - \gamma_2)(\gamma_3 - \gamma_2)(\gamma_4 - \gamma_2) \\
D_3 &= (\gamma_1 - \gamma_3)(\gamma_2 - \gamma_3)(\gamma_4 - \gamma_3) \\
D_4 &= (\gamma_1 - \gamma_4)(\gamma_3 - \gamma_4)(\gamma_3 - \gamma_4) \\
a_0 &= \frac{\gamma_2\gamma_3\gamma_4}{D_1} f(\gamma_1) + \frac{\gamma_1\gamma_3\gamma_4}{D_2} f(\gamma_2) + \frac{\gamma_1\gamma_2\gamma_4}{D_3} f(\gamma_3) + \frac{\gamma_1\gamma_2\gamma_3}{D_4} f(\gamma_4) \\
a_1 &= \frac{\gamma_2\gamma_3 + \gamma_2\gamma_4 + \gamma_3\gamma_4}{D_1} f(\gamma_1) + \frac{(\gamma_1\gamma_3 + \gamma_1\gamma_4 + \gamma_4\gamma_3)}{D_2} f(\gamma_2) \\
&\quad + \frac{(\gamma_1\gamma_2 + \gamma_1\gamma_4 + \gamma_2\gamma_4)}{D_3} f(\gamma_3) + \frac{(\gamma_1\gamma_2 + \gamma_1\gamma_3 + \gamma_2\gamma_3)}{D_4} f(\gamma_4) \\
a_2 &= \frac{(\gamma_2 + \gamma_3 + \gamma_4)}{D_1} f(\gamma_1) + \frac{(\gamma_1 + \gamma_3 + \gamma_4)}{D_2} f(\gamma_2) \\
&\quad + \frac{(\gamma_1 + \gamma_2 + \gamma_4)}{D_3} f(\gamma_3) + \frac{(\gamma_1 + \gamma_2 + \gamma_4)}{D_4} f(\gamma_4) \\
a_3 &= -\frac{1}{D_1} f(\gamma_1) - \frac{1}{D_2} f(\gamma_2) - \frac{1}{D_3} f(\gamma_3) - \frac{1}{D_4} f(\gamma_4).
\end{aligned}
\right\} \tag{VIII-67}
```

> **Typo:** Three errors. With all three corrections, a numerical test gives the right polynomial:
> - $D_4 = (\gamma_1 - \gamma_4)(\gamma_2 - \gamma_4)(\gamma_3 - \gamma_4)$. The original has $\gamma_3$ twice.
> - All four terms of $a_1$ must be negative.
> - The last numerator of $a_2$ must be $(\gamma_1 + \gamma_2 + \gamma_3)$. The original repeats $\gamma_4$.
>
> **Doubtful:** In the second numerator of $a_1$, two characters are damaged in the scan. $\gamma_1\gamma_3 + \gamma_1\gamma_4$ fits the pattern.

The value of the indpendent variable minimizing this fourth cubic polynomial is

```math
\gamma_4^m = \left( -a_2 + \sqrt{a_2^2 - 3a_3a_1} \right) / 3a_3. \tag{VIII-68}
```

**[p. VIII-24, PDF 139]**

If $\gamma_4^m$ and $\gamma_3^m$ do not differ significantly, $\gamma^m$ is taken to be $\gamma_4^m$ and the minimization is stopped. Similarly, if $P_4\left( \gamma_4^m \right)$ is not significantly different from $f\left( \gamma_4^m \right)$, then $\gamma^m$ is taken to be equal to $\gamma_4^m$ and the procedure is terminated.

If none of these stopping conditions is met, the accumulated set of sample points is searched for the point with the minimum ordinate value. The abscissa value of this point is taken to be $\gamma^m$, and the minimization is considered complete.

## Algorithm Macrologic

After being initialized the projected gradient algorithm proceeds as a sequence of iterations, each consisting of an optimization step followed by a constraint-correction step (see fig. VIII-7). The very first step from the user's initial independent-variable estimate is however, one of constraint correction. Furthermore, the optimization step is also omitted on any iteration for which the constraint-violation function, $h_c$, was not reduced by the constraint correction step of the preceding iteration.

The optimization search direction that emanates for $\underline{u}_n$ is based on the sensitivity matrix, $S(\underline{u}_n)$; that is,

```math
\underline{s}_n^o = \underline{s}^o\left( \underline{u}_n \right) = -P\underline{\nabla} F\left( \underline{u}_n \right), \tag{VIII-69}
```

as discussed previously. Hence, $\underline{s}_n^o$ lies in the subspace $Q(\underline{u}_n)$.

The value of the independent-variable vector, $\underline{u}_n^o$, after the optimization is

```math
\underline{u}_n^o = \underline{u}_n + \gamma_o \, \underline{s}_n^o, \tag{VIII-70}
```

where $\gamma_o$ is the optimum step size.

**[p. VIII-25, PDF 140]**

> **Figure VIII-7.- Macrologic of Projected Gradient Algorithm** (flow chart):
>
> 1. Initalize flags and start iteration cycle.
> 2. Integrate nominal trajectory.
> 3. Test for convergence. If converged: return.
> 4. Integrate perturbed trajectories and calculated sensitivities (a) $\underline{\nabla} F$, and (b) $[S]$.
> 5. Determine the direction of seach: a) constraint direction $\underline{s}_n^c$, b) optimization direction $\underline{s}_n^o$.
> 6. Is this an optimization step? If no, go to 9.
> 7. Determine the step size, $\gamma_o^\ast$, that minimizes the estimated net cost function $h_o = h_o\left( \underline{u}_n + \gamma \underline{s}_n^o \right)$.
> 8. $\underline{u}_n = \underline{u}_n + \gamma_o^\ast \underline{s}_n^o$
> 9. Determine the step size, $\gamma_c^\ast$, that minimizes the constraint error function $h_c = \underline{e}'\underline{e}\left( \underline{u}_n + \gamma_c \underline{s}_n^c \right)$.
> 10. Update the independent variables: $\underline{u}_{n+1} = \underline{u}_n + \gamma_c^\ast \underline{s}_n^c$. Go to 2.

**[p. VIII-26, PDF 141]**

The direction of the constraint-correction search emanates from $\underline{u}_n^o$; however, since generating a new sensitivity matrix is such an expensive calculation, the old Jacobian matrix, $J$, of the constraints with respect to the controls evaluated at $\underline{u}_n$ is used in conjunction with the error at $\underline{u}_n^o$. Thus,

```math
\underline{s}_n^c = -S'(SS')^{-1}\left( \underline{u}_n \right) \underline{e}\left( \underline{u}_n^o \right). \tag{VIII-71}
```

It can be shown by direct computation that

```math
\tilde{P}\left( \underline{u}_n \right) \underline{s}_n^c = \underline{s}_n^c, \tag{VIII-72}
```

where $\tilde{P}(\underline{u}_n)$ is based on $S(\underline{u}_n)$. Thus, $\underline{s}_n^c$ lies in the subspace $\tilde{Q}(\underline{u}_n)$ in the independent-variable space.

Since $Q(\underline{u}_n)$ and $\tilde{Q}(\underline{u}_n)$ are orthogonal complements, it follows that the optimization and constraint directions for any iteration are exactly orthogonal; that is,

```math
\left( \underline{s}_n^o \right)' \, \underline{s}_n^c = 0. \tag{VIII-73}
```

The result of the constraint correction step is then the independent-variable vector for the next iteration. Thus

```math
\underline{u}_{n+1} = \underline{u}_n^o + \gamma_c \, \underline{s}_n^c. \tag{VIII-74}
```

Figure VIII-8 geometrically illustrates a complete PGA iteration.

**[p. VIII-27, PDF 142]**

> **Figure VIII-8.- Complete PGA Iteration, Consisting of Optimization Step Followed by Constraint Step for $\hat{n}_a = 1$ and $m = 3$ (Feasible region is the unbounded region below the indicated nonlinear constraint manifold):** A curved surface (the sole active nonlinear constraint, $C_j$) and its tangent plane (the linearization). The steps lie in a plane through the gradient of the cost function, $\underline{\nabla} F(\hat{\underline{u}})$, and the gradient of the constraint, $\nabla c_j(\hat{\underline{u}})$. The projected gradient optimization step, $\gamma_o \underline{s}_n^o$, goes along the tangent plane and leaves the surface. The minimum-norm constraint step, $\gamma_c \underline{s}_n^c$, goes from there back to the surface.

Finally, the algorithm has two stopping conditions. First, the search is stopped if the change in the cost function and the change in the length of the independent-variable vector between two successive iterations fall below their respective input tolerances; that is, if

```math
\left.
\begin{aligned}
\left| F\left( \underline{u}_{n+1} \right) - F\left( \underline{u}_n \right) \right| &< \epsilon_1 \\
\left| \underline{u}_{n+1} - \underline{u}_n \right| &< \epsilon_2.
\end{aligned}
\right\} \tag{VIII-75}
```

Second, the procedure is discontinued if the number of the current iteration equals the maximum permissible number input by the user.
