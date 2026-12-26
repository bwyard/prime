//! `prime-dynamics` — Dynamical systems and numerical integration.
//!
//! Pure functions for integrating ODEs and simulating nonlinear dynamical
//! systems. No mutation, no hidden state. Same inputs always produce the same
//! output.
//!
//! # Included
//! - `rk4_step` / `rk4_step3` — generic 4th-order Runge-Kutta integrator
//! - `euler_step` — generic forward Euler integrator
//! - `lorenz_step` — Lorenz attractor via RK4
//! - `rossler_step` — Rössler attractor via RK4
//! - `duffing_step` — Duffing oscillator via RK4

#![forbid(unsafe_code)]

mod calculus;
mod chaos;
mod lsystem;
mod population;
mod root;
mod solve;
#[cfg(test)]
mod test_support;

pub use calculus::{
    derivative, derivative2, gradient_2d, integrate_adaptive, integrate_simpson,
    integrate_trapezoidal,
};
pub use chaos::{
    DuffingParams, LORENZ_BETA, LORENZ_RHO, LORENZ_SIGMA, duffing_step, logistic, lorenz_step,
    rossler_step, van_der_pol_step,
};
pub use lsystem::{LRule, lsystem_generate, lsystem_step};
pub use population::{gray_scott_step, lotka_volterra_step, sir_step};
pub use root::{bisection, newton_raphson};
pub use solve::{euler_step, rk4_step, rk4_step3, rk45_adaptive};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
