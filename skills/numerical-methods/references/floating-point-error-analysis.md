# Floating point and error analysis

Detailed reference for reasoning about rounding error, precision loss and accurate implementations.

Freshness: verify framework precision settings against the current documentation of the libraries in use; last reviewed 2026-12.

## 1. IEEE 754 binary formats

| Format | Significand bits (incl. implicit) | Approx. decimal digits | Machine epsilon | Largest finite | Smallest normal |
|---|---|---|---|---|---|
| float16 (half) | 11 | 3 to 4 | 9.77e-4 | 65504 | 6.10e-5 |
| bfloat16 | 8 | 2 to 3 | 7.81e-3 | about 3.4e38 | about 1.18e-38 |
| float32 (single) | 24 | 7 | 1.19e-7 | about 3.4e38 | about 1.18e-38 |
| float64 (double) | 53 | 15 to 16 | 2.22e-16 | about 1.8e308 | about 2.2e-308 |

Points to remember:
- bfloat16 keeps float32's exponent range but very little precision; float16 has more precision but overflows above 65504.
- Integers are exact in float64 only up to 2^53; beyond that, consecutive integers are not all representable. IDs and counters above this must not round-trip through float64 (a frequent JSON pitfall).
- Decimal fractions such as 0.1 are not exactly representable in binary; `0.1 + 0.2 == 0.3` is false.
- Default rounding is round-to-nearest, ties-to-even.
- Subnormals extend the range below the smallest normal with reduced precision; some hardware processes them slowly.
- NaN compares unequal to everything; use `isnan`. Sorting and `max` behave unexpectedly with NaN present; NumPy provides `nanmax`, `nansum` and similar.

Inspect formats at runtime:
```python
import numpy as np
for t in (np.float16, np.float32, np.float64):
    fi = np.finfo(t)
    print(t.__name__, fi.eps, fi.max, fi.tiny)
```

## 2. Error model and propagation

Standard model: fl(a op b) = (a op b)(1 + delta), with |delta| <= u (unit roundoff, eps/2 under round-to-nearest).

Consequences:
- Multiplication and division keep relative error small: relative errors add.
- Addition of same-sign numbers is benign.
- Subtraction of nearly equal numbers is the danger: if a and b each carry relative error u, then a - b carries relative error about u (|a| + |b|) / |a - b|, which is huge when a is close to b.
- Summing n terms naively has worst-case error growing proportionally to n u times the sum of absolute values; pairwise summation reduces the growth to proportional to log2(n); compensated (Kahan) summation makes it essentially independent of n.

Condition numbers of simple functions (relative): for f(x), kappa = |x f'(x) / f(x)|.
- f(x) = x - 1 near x = 1: kappa = |x / (x - 1)|, unbounded; the problem itself is ill-conditioned near 1.
- f(x) = log(x) near x = 1: kappa = 1 / |log x|, large; but log1p(y) for small y = x - 1 given directly is well-conditioned, which is why the input representation matters.
- f(x) = sqrt(x): kappa = 1/2, always well-conditioned.

## 3. Stable rewrites catalogue

| Unstable form | Problem | Stable form |
|---|---|---|
| log(1 + x), small x | 1 + x rounds | `log1p(x)` |
| exp(x) - 1, small x | cancellation | `expm1(x)` |
| sqrt(x^2 + y^2) | overflow/underflow | `hypot(x, y)` |
| log(sum(exp(v))) | overflow | `logsumexp(v)` (subtract the max first) |
| softmax(v) | overflow | exp(v - max(v)) / sum(exp(v - max(v))) |
| sqrt(x + 1) - sqrt(x), large x | cancellation | 1 / (sqrt(x + 1) + sqrt(x)) |
| 1 - cos(x), small x | cancellation | 2 sin^2(x / 2) |
| quadratic formula with b^2 much larger than 4ac | cancellation in one root | q = -(b + sign(b) sqrt(b^2 - 4ac)) / 2; roots q/a and c/q |
| variance = mean(x^2) - mean(x)^2 | cancellation, negative variance | two-pass (subtract mean first) or Welford |
| log(sigmoid(x)) | underflow for large negative x | -softplus(-x) = -log1p(exp(-x)) evaluated stably (`np.logaddexp(0, -x)` negated) |
| product of many probabilities | underflow | sum of log-probabilities |

Welford's online mean and variance:
```python
def welford(stream):
    n, mean, m2 = 0, 0.0, 0.0
    for x in stream:
        n += 1
        d = x - mean
        mean += d / n
        m2 += d * (x - mean)
    return mean, (m2 / (n - 1) if n > 1 else float("nan"))
```

## 4. Summation strategies

| Method | Error growth | Cost | Use |
|---|---|---|---|
| Naive loop | proportional to n | 1 add per term | Only short sums or exact-integer data |
| Pairwise (NumPy `sum` on contiguous data) | proportional to log n | about the same | Default for arrays |
| Kahan compensated | essentially constant | about 4 flops per term | Long running totals, streaming accumulators |
| Neumaier variant | constant, also handles terms larger than the running sum | slightly more | Mixed-magnitude data |
| `math.fsum` | correctly rounded | slower | Reference values, tests |
| Higher-precision accumulator | depends | memory or speed | float16/bfloat16 inputs accumulate in float32 |

Fast-math compiler options allow reassociation and can delete Kahan compensation; verify with a test that compares against `math.fsum`.

## 5. Comparing floating-point results

Strategy by context:
- **Unit tests of numerical code**: compare against a reference with a tolerance justified by the algorithm (for example a few hundred ulps for a short sequence of operations, or the solver's tolerance for iterative methods).
- **Values near zero**: relative tolerance is meaningless; include an absolute tolerance scaled to the problem's magnitude.
- **Arrays**: `np.testing.assert_allclose(actual, desired, rtol=..., atol=...)` reports the worst element; note `np.isclose` is asymmetric (tolerance is relative to the second argument).
- **ULP distance**: for low-level library testing, compare units in the last place; `np.spacing(x)` gives the gap at x.
- **Cross-device comparisons**: CPU and GPU, different BLAS libraries, or batched versus per-item calls produce different last bits; compare with tolerances.

Choose tolerances from requirements, not from what makes a flaky test pass. Record why each tolerance was chosen.

## 6. Mixed and reduced precision

- Reduced-precision matrix multiplication modes on accelerators (such as TF32 tensor-core math, or reduced-precision reductions inside half-precision GEMMs) trade accuracy for speed; frameworks expose switches for them and defaults differ by operation and release. Check the current settings explicitly when accuracy matters.
- Accumulate in at least float32 when inputs are float16 or bfloat16.
- Loss scaling is used in half-precision training to avoid gradient underflow; bfloat16 typically does not need it because of its wider exponent range.
- Validate reduced-precision paths by running the same inputs in float64 and comparing the outputs that matter downstream, not only intermediate tensors.
- Extremal inputs can overflow intermediates even when the final result is representable (for example a vector norm of large float32 values); rescale or compute in float64.
- Linear algebra backends give no guarantees for non-finite inputs; check with `isfinite` before calling.

## 7. Diagnosing precision problems

1. Reproduce with a minimal input.
2. Recompute in higher precision (float64, or `mpmath`/`decimal` for small reference cases) and compare.
3. Bisect the computation, comparing intermediate values between precisions to find where the error enters.
4. Check for cancellation (subtractions of close values), overflow and underflow, and division by tiny numbers.
5. Estimate the condition number; if the problem is ill-conditioned, more precision or reformulation (regularisation, better parameterisation) is required, not a different algorithm alone.
6. Fix with a stable rewrite or algorithm; add a regression test at the problematic input.

## 8. Decimal and money

Binary floating point cannot represent most decimal fractions exactly. For currency and accounting, use integer minor units or decimal arithmetic with explicit rounding rules (for example Python `decimal.Decimal` with a defined context, or database NUMERIC types). Never accumulate currency in floats.

## Appendix A. Cancellation-avoiding rewrites
```python
import math
import numpy as np
np.log1p(x)                 # log(1 + x) accurate for small x
np.expm1(x)                 # exp(x) - 1 accurate for small x
np.hypot(x, y)              # sqrt(x^2 + y^2) without overflow
from scipy.special import logsumexp
logsumexp(log_weights)      # log(sum(exp(w))) without overflow

# (1 - cos x) / x**2 for small x -> use the identity 1 - cos x = 2 sin^2(x/2)
f = 2.0 * np.sin(x / 2.0) ** 2 / x**2

# Stable quadratic roots of a x^2 + b x + c (real roots, a != 0)
q = -0.5 * (b + math.copysign(math.sqrt(b * b - 4 * a * c), b))
x1, x2 = q / a, c / q
```

## Appendix B. Comparison, summation and Monte Carlo snippets
Comparing floats:
```python
import math, numpy as np
math.isclose(a, b, rel_tol=1e-9, abs_tol=1e-12)   # symmetric; set abs_tol for values near zero
np.isclose(x, y, rtol=1e-7, atol=1e-10)            # asymmetric: |x - y| <= atol + rtol * |y|
np.finfo(np.float64).eps                            # 2.220446049250313e-16
```

Compensated summation:
```python
import math
import numpy as np
def kahan_sum(values):
    total, comp = 0.0, 0.0
    for v in values:
        y = v - comp
        t = total + y
        comp = (t - total) - y
        total = t
    return total

math.fsum(values)        # exactly rounded sum of floats
np.sum(arr)              # partial pairwise summation (always when no axis is given); not compensated
```

Root finding and stiff ODEs with explicit tolerances (SciPy `solve_ivp` defaults are rtol 1e-3 and atol 1e-6):
```python
from scipy.optimize import brentq
root = brentq(f, a, b, xtol=1e-12)             # requires f(a), f(b) of opposite sign

from scipy.integrate import solve_ivp
sol = solve_ivp(rhs, (0.0, 10.0), y0, method="BDF", rtol=1e-8, atol=1e-10, jac=jac)
if not sol.success:
    raise RuntimeError(sol.message)
```

Independent Monte Carlo streams (`Generator.spawn` needs NumPy 1.25 or later; `SeedSequence.spawn` works on older versions):
```python
rng = np.random.default_rng(20270102)
worker_rngs = rng.spawn(8)   # one independent child generator per worker
```
Consider variance reduction (antithetic or control variates, importance sampling, quasi-Monte Carlo) before buying precision with sample count.

## Appendix C. Troubleshooting quick reference
- NaN appears: bisect the computation with isfinite checks; common sources are 0/0, inf - inf, sqrt or log of negative values from rounding, and overflow in exp.
- Results change with thread count or hardware: reduction order differs; use deterministic reductions or tolerances; check fast-math flags.
- Iterative solver stalls: check scaling, conditioning and preconditioner; inspect residual history.
- Convergence order lower than theory: errors not in asymptotic range, a bug in boundary treatment, a non-smooth solution, or a lower-order component dominating.
