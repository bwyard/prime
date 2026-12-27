//! Every public function of the Rust crates also exists in TypeScript and in the browser package, or is listed: here with
//! the reason why not, or in `tests/values/rust-only.txt` when it came while those two are on hold. The crates that make
//! sound are free to have functions in Rust only.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Names by the reason they are listed for.
type Exceptions = [(&'static str, &'static [&'static str])];

/// Crates whose new functions can stay in Rust, because the programs that play sound are written in it.
const SOUND: &[&str] = &["prime-osc", "prime-signal", "prime-render"];

/// New functions that are only in Rust, one on each line. The TypeScript tests read it too.
const RUST_ONLY: &str = "tests/values/rust-only.txt";

/// Functions with another name in TypeScript than their Rust name in camel case.
const RENAMED: &[(&str, &str)] = &[
    ("prime-random::prng_range_f32", "prngRange"),
    ("prime-random::prng_range_f64", "prngRange64"),
    ("prime-random::prng_range_usize", "prngRangeInt"),
    ("prime-sdf::repeat", "repeat2d"),
    ("prime-sdf::scale", "scale2d"),
];

const NOT_IN_TYPESCRIPT: &Exceptions = &[
    (
        "the state is a field of `Samples` there",
        &["prime-render::into_state"],
    ),
    (
        "missing since before 1.2.0",
        &["prime-random::monte_carlo_1d_stratified"],
    ),
];

const NOT_IN_WASM: &Exceptions = &[
    (
        "takes or returns a function, or belongs to one that does",
        &[
            "prime-dynamics::bisection",
            "prime-dynamics::derivative",
            "prime-dynamics::derivative2",
            "prime-dynamics::gradient_2d",
            "prime-dynamics::integrate_adaptive",
            "prime-dynamics::integrate_simpson",
            "prime-dynamics::integrate_trapezoidal",
            "prime-dynamics::newton_raphson",
            "prime-dynamics::rk4_step",
            "prime-dynamics::rk4_step3",
            "prime-dynamics::rk45_adaptive",
            "prime-osc::osc_step",
            "prime-random::memoize_1d",
            "prime-random::monte_carlo_1d",
            "prime-random::monte_carlo_1d_stratified",
            "prime-random::monte_carlo_1d_with_variance",
            "prime-random::monte_carlo_2d",
            "prime-render::into_state",
            "prime-render::render",
            "prime-render::render_fold",
            "prime-render::render_stereo",
            "prime-render::samples",
        ],
    ),
    (
        "takes values of any type, and a binding needs one type",
        &["prime-random::prng_choose", "prime-random::prng_shuffled"],
    ),
    (
        "missing since before 1.2.0",
        &[
            "prime-diffusion::gbm_step_seeded",
            "prime-diffusion::ou_step_seeded",
            "prime-dynamics::lsystem_generate",
            "prime-dynamics::lsystem_step",
            "prime-dynamics::van_der_pol_step",
            "prime-random::prng_gaussian_64",
            "prime-random::prng_gaussian_causal",
            "prime-random::prng_next_64",
            "prime-random::prng_next_causal",
            "prime-random::prng_range_f64",
            "prime-random::weighted_choice",
            "prime-sdf::box_2d",
            "prime-sdf::capsule_2d",
            "prime-sdf::circle",
            "prime-sdf::cylinder",
            "prime-sdf::elongate",
            "prime-sdf::line_segment",
            "prime-sdf::mirror_x",
            "prime-sdf::mirror_y",
            "prime-sdf::repeat",
            "prime-sdf::ring",
            "prime-sdf::rotate_2d",
            "prime-sdf::rounded_box",
            "prime-sdf::scale",
            "prime-sdf::translate",
            "prime-sdf::triangle",
            "prime-sdf::xor",
            "prime-signal::high_pass",
            "prime-spatial::aabb_closest_point",
            "prime-spatial::aabb_contains",
            "prime-spatial::aabb_overlaps",
            "prime-spatial::aabb_union",
            "prime-spatial::frustum_cull_sphere",
            "prime-spatial::ray_aabb",
            "prime-spatial::ray_plane",
            "prime-spatial::ray_sphere",
            "prime-splines::b_spline_cubic_3d",
            "prime-splines::bezier_cubic_3d",
            "prime-splines::bezier_cubic_arc_length_3d",
            "prime-splines::bezier_cubic_t_at_length",
            "prime-splines::bezier_cubic_t_at_length_3d",
            "prime-splines::bezier_quadratic_3d",
            "prime-splines::catmull_rom_3d",
            "prime-splines::hermite_3d",
            "prime-voronoi::delaunay_2d",
        ],
    ),
];

/// Without comments and without the tests at the end of a file.
fn code(source: &str) -> String {
    source
        .lines()
        .take_while(|line| *line != "mod tests {")
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect()
}

fn first_word(text: &str) -> String {
    text.chars()
        .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
        .collect()
}

/// The names behind `pub fn` in Rust code, methods too.
fn public_functions(code: &str) -> Vec<String> {
    code.lines()
        .filter_map(|line| line.trim_start().strip_prefix("pub ")?.split_once("fn "))
        .filter(|(before, _)| {
            before
                .split_whitespace()
                .all(|word| ["const", "async", "unsafe"].contains(&word))
        })
        .map(|(_, after)| first_word(after))
        .collect()
}

/// The names behind `export` in a TypeScript file.
fn exported(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| {
            ["export const ", "export function "]
                .iter()
                .find_map(|start| line.strip_prefix(start))
        })
        .map(first_word)
        .collect()
}

/// Whether a function that JavaScript can call uses this one.
fn is_wrapped(bindings: &str, crate_name: &str, function: &str) -> bool {
    let call = format!("{}::{function}(", crate_name.replace('-', "_"));
    bindings
        .split("#[wasm_bindgen")
        .skip(1)
        .filter_map(|rest| rest.split("\n}\n").next())
        .any(|body| body.contains(&call))
}

/// `voronoi_f1_f2_2d` and `voronoiF1F2_2d` are the same name.
fn same_name(rust: &str, typescript: &str) -> bool {
    let plain = |name: &str| name.replace('_', "").to_lowercase();
    plain(rust) == plain(typescript)
}

fn is_in_typescript(exports: &BTreeSet<String>, crate_name: &str, function: &str) -> bool {
    let full = format!("{crate_name}::{function}");
    RENAMED.iter().find(|(rust, _)| *rust == full).map_or_else(
        || exports.iter().any(|export| same_name(function, export)),
        |(_, export)| exports.contains(*export),
    )
}

/// Functions that are missing without a reason, and reasons for functions that are not missing.
fn complaints(
    place: &str,
    all: &BTreeSet<String>,
    missing: &BTreeSet<String>,
    exceptions: &Exceptions,
) -> Vec<String> {
    let excused = exceptions
        .iter()
        .flat_map(|(_, names)| names.iter().map(|&name| name.to_owned()))
        .collect::<BTreeSet<_>>();
    let is_sound = |name: &str| {
        name.split_once("::")
            .is_some_and(|(crate_name, _)| SOUND.contains(&crate_name))
    };
    let needed = |name: &&String| !is_sound(name);
    let forgotten = missing.difference(&excused).filter(needed).map(|name| {
        format!("{name} is missing in {place}: list it in tests/values/rust-only.txt, or add it")
    });
    let outdated = excused.difference(missing).map(|name| {
        let what = if all.contains(name) {
            "is there"
        } else {
            "no longer exists in Rust"
        };
        format!("{name} {what}: take it off the {place} list in xtask/src/parity.rs")
    });
    forgotten.chain(outdated).collect()
}

fn rust_code(folder: &Path) -> String {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            if path.is_dir() {
                rust_code(&path)
            } else {
                code(&fs::read_to_string(&path).unwrap())
            }
        })
        .collect()
}

struct Crate {
    name: String,
    functions: Vec<String>,
    exports: BTreeSet<String>,
}

fn crates(root: &Path) -> Vec<Crate> {
    fs::read_dir(root.join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "prime-wasm")
        .map(|name| Crate {
            functions: public_functions(&rust_code(&root.join("crates").join(&name).join("src"))),
            // Without a package every function of the crate is missing.
            exports: exported(
                &fs::read_to_string(root.join("packages").join(&name).join("src/index.ts"))
                    .unwrap_or_default(),
            ),
            name,
        })
        .collect()
}

fn functions_where(crates: &[Crate], wanted: impl Fn(&Crate, &str) -> bool) -> BTreeSet<String> {
    crates
        .iter()
        .flat_map(|one| one.functions.iter().map(move |function| (one, function)))
        .filter(|(one, function)| wanted(one, function))
        .map(|(one, function)| format!("{}::{function}", one.name))
        .collect()
}

#[test]
fn given_the_public_functions_when_compared_then_typescript_and_the_browser_package_have_them_all()
{
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let bindings = rust_code(&root.join("crates/prime-wasm/src"));
    let crates = crates(root);
    let all = functions_where(&crates, |_, _| true);
    let not_in_typescript = functions_where(&crates, |one, function| {
        !is_in_typescript(&one.exports, &one.name, function)
    });
    let not_in_wasm = functions_where(&crates, |one, function| {
        !is_wrapped(&bindings, &one.name, function)
    });
    let rust_only = fs::read_to_string(root.join(RUST_ONLY))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    let without = |missing: &BTreeSet<String>| missing.difference(&rust_only).cloned().collect();
    let complaints = [
        complaints(
            "TypeScript",
            &all,
            &without(&not_in_typescript),
            NOT_IN_TYPESCRIPT,
        ),
        complaints("prime-wasm", &all, &without(&not_in_wasm), NOT_IN_WASM),
        rust_only
            .iter()
            .filter(|name| !not_in_typescript.contains(*name) || !not_in_wasm.contains(*name))
            .map(|name| format!("{name} is not only in Rust: take it off {RUST_ONLY}"))
            .collect(),
        RENAMED
            .iter()
            .filter(|(rust, _)| !all.contains(*rust))
            .map(|(rust, _)| format!("{rust} no longer exists in Rust: take it off RENAMED"))
            .collect(),
    ]
    .concat();
    assert!(!all.is_empty());
    assert!(complaints.is_empty(), "\n{}", complaints.join("\n"));
}

#[test]
fn given_rust_code_when_read_then_only_public_functions_are_found() {
    let source = "\
pub fn plain(x: f32) {}
pub const fn fixed() {}
    pub fn method<S>(self) {}
fn private() {}
pub(crate) fn inside() {}
// pub fn quoted() {}
pub type Shape = fn (f32);
#[cfg(test)]
mod tests {
pub fn helper() {}
}
";
    assert_eq!(
        public_functions(&code(source)),
        ["plain", "fixed", "method"]
    );
}

#[test]
fn given_a_wrapper_when_javascript_cannot_call_it_then_it_does_not_count() {
    let bindings = "\
#[wasm_bindgen]
pub fn a() {
    prime_osc::glide(1.0)
}

fn b() {
    prime_osc::saw_step(1.0)
}
";
    assert!(is_wrapped(bindings, "prime-osc", "glide"));
    assert!(!is_wrapped(bindings, "prime-osc", "saw_step"));
    assert!(!is_wrapped(bindings, "prime-signal", "glide"));
}

#[test]
fn given_typescript_names_when_compared_then_only_an_export_of_the_same_function_counts() {
    let exports = exported(
        "export const voronoiF1F2_2d = 1\nconst glide = 2\nexport const scale = 3\nexport function lerp() {}\n",
    );
    let found = [
        ("prime-voronoi", "voronoi_f1_f2_2d"),
        ("prime-osc", "glide"),
        ("prime-sdf", "scale"),
        ("prime-interp", "lerp"),
    ]
    .map(|(crate_name, function)| is_in_typescript(&exports, crate_name, function));
    assert_eq!(found, [true, false, false, true]);
}

#[test]
fn given_exceptions_when_checked_then_only_what_is_missing_may_be_listed() {
    let names = |names: &[&str]| {
        names
            .iter()
            .map(|&name| name.to_owned())
            .collect::<BTreeSet<_>>()
    };
    let all = names(&["here", "gone"]);
    let found = |missing: &[&str], listed: &'static [&'static str]| {
        complaints("TypeScript", &all, &names(missing), &[("a reason", listed)]).len()
    };
    assert_eq!(found(&["gone"], &["gone"]), 0);
    assert_eq!(found(&["gone"], &[]), 1);
    assert_eq!(found(&[], &["here"]), 1);
    assert_eq!(found(&[], &["renamed"]), 1);
}

#[test]
fn given_a_function_that_makes_sound_when_it_is_only_in_rust_then_that_is_fine() {
    let found = |function: &str| {
        let names = BTreeSet::from([function.to_owned()]);
        complaints("TypeScript", &names, &names, &[]).len()
    };
    assert_eq!(found("prime-osc::new_wave"), 0);
    assert_eq!(found("prime-signal::new_filter"), 0);
    assert_eq!(found("prime-tempo::new_count"), 1);
    assert_eq!(found("prime-random::prime-osc"), 1);
}
