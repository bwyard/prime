//! What `prime-dynamics` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Lorenz step. Returns `[x, y, z]`.
#[wasm_bindgen]
#[must_use]
pub fn lorenz_step(x: f32, y: f32, z: f32, sigma: f32, rho: f32, beta: f32, dt: f32) -> Box<[f32]> {
    let (x1, y1, z1) = prime_dynamics::lorenz_step((x, y, z), sigma, rho, beta, dt);
    vec![x1, y1, z1].into_boxed_slice()
}

/// Rössler step. Returns `[x, y, z]`.
#[wasm_bindgen]
#[must_use]
pub fn rossler_step(x: f32, y: f32, z: f32, a: f32, b: f32, c: f32, dt: f32) -> Box<[f32]> {
    let (x1, y1, z1) = prime_dynamics::rossler_step((x, y, z), a, b, c, dt);
    vec![x1, y1, z1].into_boxed_slice()
}

/// Duffing step. Returns `[x, v]`.
#[wasm_bindgen]
#[must_use]
pub fn duffing_step(
    x: f32,
    v: f32,
    t: f32,
    delta: f32,
    alpha: f32,
    beta: f32,
    gamma: f32,
    omega: f32,
    dt: f32,
) -> Box<[f32]> {
    let (x1, v1) = prime_dynamics::duffing_step(
        (x, v),
        t,
        prime_dynamics::DuffingParams {
            delta,
            alpha,
            beta,
            gamma,
            omega,
        },
        dt,
    );
    vec![x1, v1].into_boxed_slice()
}

/// Euler step for a linear ODE `dy/dt = k*y`. Returns new scalar state.
#[wasm_bindgen]
#[must_use]
pub fn euler_step_linear(state: f32, t: f32, dt: f32, k: f32) -> f32 {
    prime_dynamics::euler_step(state, t, dt, |_t, s| k * s)
}

/// Logistic map: `x_next = r * x * (1 - x)`.
#[wasm_bindgen]
#[must_use]
pub fn logistic(x: f32, r: f32) -> f32 {
    prime_dynamics::logistic(x, r)
}

/// Lotka-Volterra predator-prey step. Returns `[x, y]`.
#[wasm_bindgen]
#[must_use]
pub fn lotka_volterra_step(
    x: f32,
    y: f32,
    alpha: f32,
    beta: f32,
    delta: f32,
    gamma: f32,
    dt: f32,
) -> Box<[f32]> {
    let (x1, y1) = prime_dynamics::lotka_volterra_step(x, y, alpha, beta, delta, gamma, dt);
    vec![x1, y1].into_boxed_slice()
}

/// SIR epidemic model step. Returns `[s, i, r]`.
#[wasm_bindgen]
#[must_use]
pub fn sir_step(s: f32, i: f32, r: f32, beta: f32, gamma: f32, dt: f32) -> Box<[f32]> {
    let (s1, i1, r1) = prime_dynamics::sir_step(s, i, r, beta, gamma, dt);
    vec![s1, i1, r1].into_boxed_slice()
}

/// Gray-Scott reaction-diffusion step. Returns `[u, v]`.
#[wasm_bindgen]
#[must_use]
pub fn gray_scott_step(
    u: f32,
    v: f32,
    laplacian_u: f32,
    laplacian_v: f32,
    f: f32,
    k: f32,
    dt: f32,
) -> Box<[f32]> {
    let (u1, v1) = prime_dynamics::gray_scott_step(u, v, laplacian_u, laplacian_v, f, k, dt);
    vec![u1, v1].into_boxed_slice()
}
