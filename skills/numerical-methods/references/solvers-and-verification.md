# Solvers and verification

Procedures for the main algorithm families and for proving that numerical code converges at the expected rate.

Freshness: verify SciPy function signatures and defaults against current SciPy documentation; last reviewed 2026-12.

## 1. Root finding

### Algorithms

| Method | Iteration | Convergence | Fails when |
|---|---|---|---|
| Bisection | halve bracket [a, b] keeping a sign change | linear; error after k steps at most (b - a) / 2^k | no sign change; even-multiplicity roots; discontinuities masquerading as roots |
| Newton | x_{k+1} = x_k - f(x_k) / f'(x_k) | quadratic near a simple root; linear at multiple roots | f' near 0, poor start, cycles, divergence to infinity |
| Secant | Newton with f' replaced by a finite difference of the last two iterates | order about 1.618 | same as Newton; division by f(x_k) - f(x_{k-1}) near 0 |
| Brent | combines bisection, secant and inverse quadratic interpolation | superlinear with guaranteed bracket | requires a valid bracket |

### Procedure
1. Plot or sample f to understand roots, singularities and multiplicity.
2. Find a bracket with a sign change; if none, reconsider the problem (no root, even multiplicity, or a minimisation problem in disguise).
3. Use Brent's method in 1-D; Newton-type with line search or trust region for systems.
4. Stop on |x_{k+1} - x_k| <= xtol + rtol |x_k| and |f(x)| below a residual tolerance; cap iterations; raise on failure.
5. Verify by evaluating f at the root and by perturbing the starting point.

```python
from scipy.optimize import brentq, root_scalar, root
r = brentq(f, a, b, xtol=1e-12, rtol=4 * np.finfo(float).eps)
sol = root_scalar(f, bracket=[a, b], method="brentq")
sys_sol = root(F, x0, jac=J, method="hybr")
if not sys_sol.success:
    raise RuntimeError(sys_sol.message)
```

## 2. Linear algebra

### Condition number and accuracy
- kappa(A) = ||A|| ||A^-1||; computed by `np.linalg.cond(A)` (2-norm by default, via SVD).
- With a backward-stable solver, relative forward error is roughly kappa times unit roundoff. For kappa near 1e12 in float64, only about 4 digits are reliable.
- Large kappa signals near-singularity: check model formulation (collinear features, redundant constraints, badly scaled units).

### Factorisation choice and cost (dense n by n)

| Factorisation | Requirement | Approximate flops | Stability |
|---|---|---|---|
| LU with partial pivoting | square, non-singular | (2/3) n^3 | backward stable in practice |
| Cholesky | symmetric positive definite | (1/3) n^3 | backward stable; no pivoting needed |
| QR (Householder) | any shape | about (4/3) n^3 for square | backward stable |
| SVD | any | several times QR | most robust; reveals rank |

Factorise once and reuse for many right-hand sides. Never compute `inv(A) @ b`.

### Iterative solvers
- Conjugate gradient for symmetric positive definite sparse systems; GMRES or BiCGSTAB for general sparse.
- Convergence depends on the spectrum; preconditioners (Jacobi, incomplete factorisations, multigrid) are usually essential.
- Monitor the relative residual ||b - Ax|| / ||b|| and set the tolerance from the accuracy needed, accounting for conditioning.

### Least squares
- Minimise ||Ax - b||_2. QR-based solvers have error governed by kappa(A); the normal equations A^T A x = A^T b have error governed by kappa(A)^2.
- For rank-deficient problems, use SVD with an explicit singular-value cutoff or ridge regularisation and report the effective rank.
- Inspect residuals for structure; structured residuals indicate model misspecification, not numerical error.

## 3. Interpolation and approximation

| Need | Method | Notes |
|---|---|---|
| Smooth curve through moderate number of points | Cubic spline (`scipy.interpolate.CubicSpline`) | Choose boundary conditions deliberately |
| Shape preservation (monotone data, no overshoot) | PCHIP (`PchipInterpolator`) | Avoids spurious oscillation |
| High-accuracy approximation of a smooth function you can sample | Chebyshev interpolation at Chebyshev points | Avoids Runge phenomenon of equispaced high-degree polynomials |
| Noisy data | Smoothing spline or regression, not interpolation | Interpolating noise amplifies it |
| Scattered multidimensional data | Radial basis functions or triangulation-based linear interpolation | Check behaviour outside the convex hull |

Never extrapolate an interpolant far outside the data range without a model-based justification.

## 4. Numerical differentiation

- Forward difference (f(x + h) - f(x)) / h: truncation O(h); with rounding, total error minimised near h = sqrt(eps) |x| (use a typical scale when x is near 0).
- Central difference (f(x + h) - f(x - h)) / (2h): truncation O(h^2); optimal h near eps^(1/3) |x|.
- Complex-step derivative Im(f(x + i h)) / h for real-analytic f implemented with complex-safe operations: no subtraction, so h can be tiny (for example 1e-20) and accuracy reaches machine precision.
- Automatic differentiation gives derivatives exact up to rounding; prefer it for optimisation and sensitivity analysis.
- Differentiating noisy data amplifies noise; smooth or fit first.

## 5. Numerical integration (quadrature)

| Situation | Method | Error order |
|---|---|---|
| Smooth integrand, function callable | Adaptive Gauss-Kronrod (`scipy.integrate.quad`) | Adaptive; returns error estimate |
| Sampled data on a grid | Trapezoid (`scipy.integrate.trapezoid`) | O(h^2) |
| Sampled smooth data, uniform grid | Simpson (`scipy.integrate.simpson`) | O(h^4) |
| Polynomial-like integrand, fixed cost | Gauss-Legendre with n points | exact for polynomials up to degree 2n - 1 |
| Periodic smooth integrand over a full period | Trapezoid | converges very fast (spectrally) |
| Singularities or infinite ranges | Variable transformation or `quad` with `points`/infinite limits | check returned error estimate |
| Dimension above a handful | Monte Carlo or quasi-Monte Carlo | MC error proportional to N^-1/2 |

```python
from scipy.integrate import quad
value, abserr = quad(f, 0.0, 1.0, epsabs=1e-12, epsrel=1e-10, limit=200)
```
Always inspect the returned error estimate and any integration warnings.

## 6. ODE solvers

### Stability essentials
- For the test equation y' = lambda y, explicit Euler is stable only if |1 + h lambda| <= 1; with lambda strongly negative this forces tiny h even when the solution is smooth. That is stiffness.
- Implicit methods (backward Euler, BDF, Radau) have much larger stability regions and are suitable for stiff problems; each step solves a (non)linear system, so a good Jacobian matters.
- Adaptive solvers control local error per step to rtol |y| + atol; global error can still accumulate over long integrations.

### Procedure
1. Nondimensionalise; set per-component atol based on component scales.
2. Start with an explicit adaptive method; if steps become tiny or many are rejected while the solution is smooth, switch to an implicit method.
3. Provide an analytic Jacobian (or sparsity pattern) for implicit methods on large systems.
4. Handle discontinuities with events and restarts.
5. Check `success`, number of function evaluations and step-size history.
6. Tighten tolerances by a factor of 10 or 100 and confirm results change by less than the accuracy target.
7. Check invariants (energy, mass, positivity) over time.

```python
from scipy.integrate import solve_ivp
sol = solve_ivp(rhs, (t0, t1), y0, method="Radau", rtol=1e-8, atol=atol_vec,
                jac=jac, dense_output=True, events=event_fn)
assert sol.success, sol.message
```

## 7. Optimisation

- Check gradients with a finite-difference comparison before running a gradient-based optimiser.
- Scale variables so a unit change in each has comparable effect; poor scaling slows quasi-Newton methods and breaks stopping criteria.
- Gradient descent converges linearly at a rate governed by the Hessian's condition number; Newton converges quadratically near a minimum with a positive definite Hessian; quasi-Newton (BFGS) is superlinear without second derivatives.
- Use line search or trust regions for global convergence safeguards.
- For non-convex problems, run multiple starting points and report the spread of optima found.
- Verify optimality: gradient norm near zero, Hessian (or its approximation) positive definite at a minimum, constraints satisfied, and the objective insensitive to small perturbations of the solution.

## 8. Random numbers and Monte Carlo

- Use a modern generator (`np.random.default_rng(seed)`), pass it explicitly through code, and spawn independent child streams for parallel workers rather than seeding workers with consecutive integers by hand.
- Monte Carlo standard error = sample standard deviation / sqrt(N). Report it with every estimate.
- Variance reduction: antithetic variates, control variates, stratification, importance sampling, quasi-Monte Carlo (low-discrepancy sequences such as Sobol via `scipy.stats.qmc`).
- Rare-event probabilities need importance sampling or specialised methods; naive sampling requires N far larger than 1/p.

## 9. Verification by convergence studies

### Observed order of accuracy
Given errors e(h) on successive refinements with ratio r (for example h, h/2, h/4):

p_observed = log(e(h) / e(h/r)) / log(r)

When the exact solution is unknown, use three grids with constant ratio r and solution functionals f1 (finest), f2, f3 (coarsest):

p_observed = log((f3 - f2) / (f2 - f1)) / log(r)

Richardson extrapolation estimates the exact value as f1 + (f1 - f2) / (r^p - 1), which also yields an error estimate for the fine-grid result.

### Method of manufactured solutions
1. Choose a smooth analytic function u_m that exercises all terms of the equations (non-trivial derivatives, boundary interaction).
2. Substitute u_m into the governing operator to derive the source term (symbolic algebra helps) and the matching boundary and initial conditions.
3. Run the code with that source and those conditions on successively refined discretisations.
4. Compute error norms against u_m and the observed order; it must approach the theoretical order.

Worked example for -u'' = f on [0, 1] with u(0) = u(1) = 0, manufactured u = sin(pi x), so f = pi^2 sin(pi x):
```python
import numpy as np
from scipy.sparse import diags
from scipy.sparse.linalg import spsolve

def max_error(n):
    h = 1.0 / n
    xi = np.linspace(0.0, 1.0, n + 1)[1:-1]
    A = diags([-1.0, 2.0, -1.0], [-1, 0, 1], shape=(n - 1, n - 1), format="csc") / h**2
    u = spsolve(A, np.pi**2 * np.sin(np.pi * xi))
    return np.max(np.abs(u - np.sin(np.pi * xi)))

errs = [max_error(n) for n in (16, 32, 64, 128)]
orders = [np.log2(errs[i] / errs[i + 1]) for i in range(len(errs) - 1)]
# Second-order central differences: orders approach 2.0
```

### Interpreting results
- Order matches theory: implementation consistent with the discretisation (necessary, not sufficient, for correctness).
- Order lower than theory: bug (often at boundaries), insufficient smoothness, a lower-order component, or not yet in the asymptotic range; refine further.
- Error plateaus at small h: rounding error or solver tolerance dominating; tighten solver tolerances or stop refining.
- Order higher than expected: superconvergence or a symmetric test case hiding errors; choose a less symmetric manufactured solution.

### Code verification checklist
- [ ] Analytical or manufactured solutions for each equation term and boundary condition type.
- [ ] Observed order table with at least three refinement levels.
- [ ] Solver tolerances tighter than discretisation error at the finest level.
- [ ] Conservation and symmetry tests.
- [ ] Regression tests storing verified results with tolerances.

## Appendix A. Factorisation-based solves
```python
import numpy as np
from scipy import linalg
x = linalg.solve(A, b)                         # not linalg.inv(A) @ b
lu, piv = linalg.lu_factor(A); x = linalg.lu_solve((lu, piv), b)
c, low = linalg.cho_factor(S); x = linalg.cho_solve((c, low), b)
kappa = np.linalg.cond(A)                      # expect to lose up to log10(kappa) digits
x_ls, res, rank, sv = np.linalg.lstsq(A, b, rcond=None)
```

## Appendix B. Gradient check before optimising
```python
from scipy.optimize import check_grad, minimize
err = check_grad(fun, grad, x0)                # should be small relative to |grad(x0)|
res = minimize(fun, x0, jac=grad, method="BFGS")
assert res.success, res.message
```

## Appendix C. Optimisation method selection

| Problem | Method |
|---|---|
| Smooth, unconstrained, gradient available | Quasi-Newton (BFGS, L-BFGS-B for large or bound-constrained) |
| Smooth, Hessian available, small to medium | Newton with trust region |
| Nonlinear least squares | Levenberg-Marquardt or trust-region reflective (`scipy.optimize.least_squares`) |
| Noisy or non-differentiable, low dimension | Nelder-Mead or other derivative-free methods; expect slow convergence |
| Very large, stochastic gradients (ML) | First-order stochastic methods with tuned learning rate schedules |
| Convex | Any local minimum is global; exploit specialised convex solvers |
| Non-convex | Multiple starts; report that global optimality is not guaranteed |

## Appendix D. Numerical differentiation and integration rules
- Prefer analytic or automatic differentiation over finite differences.
- Forward difference error O(h), optimal h roughly sqrt(eps) times the scale of x; central difference error O(h^2), optimal h roughly eps^(1/3) times the scale.
- For smooth 1-D integrals use adaptive quadrature (`scipy.integrate.quad`); for sampled data use trapezoid (O(h^2)) or Simpson (O(h^4)) rules; for high dimensions use Monte Carlo or quasi-Monte Carlo.
