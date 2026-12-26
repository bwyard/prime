//! What differs between projects made from the template: which crates get mutation and semver checks,
//! and which ignored integration tests need real hardware.

pub const MUTATION_PACKAGES: &[&str] = &[
    "prime-color",
    "prime-diffusion",
    "prime-dynamics",
    "prime-interp",
    "prime-noise",
    "prime-osc",
    "prime-random",
    "prime-render",
    "prime-sdf",
    "prime-signal",
    "prime-spatial",
    "prime-splines",
    "prime-tempo",
    "prime-voronoi",
];

pub const SEMVER_PACKAGES: &[&str] = &[
    "prime-color",
    "prime-diffusion",
    "prime-dynamics",
    "prime-interp",
    "prime-noise",
    "prime-osc",
    "prime-random",
    "prime-render",
    "prime-sdf",
    "prime-signal",
    "prime-spatial",
    "prime-splines",
    "prime-tempo",
    "prime-voronoi",
    "prime-wasm",
];

/// `(package, integration test)` pairs whose `#[ignore]` tests need real hardware; run by `cargo xtask hw-test`.
pub const HARDWARE_TESTS: &[(&str, &str)] = &[];
