# prime-dynamics

Dynamical systems — ODE solvers (RK4, Euler), chaotic attractors (Lorenz, Rössler, Duffing), population models, L-systems, and numerical differentiation.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

**ODE solvers:** `rk4_step` / `rk4_step3` / `euler_step`

**Chaotic systems:** `lorenz_step` / `rossler_step` / `duffing_step`

**Population models:** `lotka_volterra_step` / `sir_step` (predator-prey, epidemic)

**Reaction-diffusion:** `gray_scott_step`

**L-systems:** `lsystem_step` / `lsystem_generate` with `LRule`

**Numerical math:** `derivative` / `derivative2` / `gradient_2d`

**Logistic map:** `logistic`

## Usage

```rust
use prime_dynamics::{LRule, lorenz_step, lsystem_generate, rk4_step};

// One step of dy/dt = -y using RK4, starting at 1. The function takes the time first.
let (t, dt) = (0.0, 0.1);
let y = rk4_step(1.0, t, dt, |_t, y| -y);
assert!((y - (-0.1_f32).exp()).abs() < 1e-5);

// Lorenz attractor — returns the next (x, y, z)
let (sigma, rho, beta) = (10.0, 28.0, 8.0 / 3.0);
let (x, y, z) = lorenz_step((1.0, 1.0, 1.0), sigma, rho, beta, 0.01);
assert!(y > 1.2);

// L-system plant growth
let rules = [LRule { symbol: 'F', replacement: "F[+F]F" }];
assert_eq!(lsystem_generate("F", &rules, 1), "F[+F]F");
```

## License

MIT
