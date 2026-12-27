//! Patterns of steps in a loop, and the moments inside a step.

/// The length of a pair of steps.
const PAIR: f64 = 2.0;

/// The largest number below 1.
const JUST_BELOW_ONE: f64 = 1.0 - f64::EPSILON / 2.0;

/// Rounded down to a whole number of 1 or more. `NaN` when there is none.
fn count(number: f64) -> f64 {
    let whole = number.floor();
    if whole >= 1.0 && whole.is_finite() {
        whole
    } else {
        f64::NAN
    }
}

// ── Steps ─────────────────────────────────────────────────────────────────

/// Whether a step has a hit, when a number of hits is spread over a loop of steps as evenly as whole steps allow.
///
/// This is the Euclidean rhythm E(hits, steps). The gaps between hits differ by at most one step, and before the
/// rotation the first hit is on step 0.
///
/// # Math
///   place = (⌊step⌋ − ⌊rotation⌋) mod steps, hit ⇔ (place × hits) mod steps < hits
///
/// So hit number `n` is on step ⌈n × steps / hits⌉. Sources: E. Bjorklund, "The Theory of Rep-Rate Pattern Generation
/// in the SNS Timing System" (2003), and G. Toussaint, "The Euclidean Algorithm Generates Traditional Musical Rhythms"
/// (2005). Their algorithm gives the same loop, and may start it at another hit: E(5, 8) is `x.xx.xx.` there, and
/// `x.x.xx.x` here, which is `x.xx.xx.` with a rotation of −2.
///
/// # Arguments
/// * `step` - Step since the start, also below 0. The loop goes on in both directions
/// * `hits` - Hits in one loop
/// * `steps` - Steps in one loop
/// * `rotation` - How many steps later the loop starts, also below 0 or more than the loop has
///
/// # Edge cases
/// - A part behind the point is rounded down, so a position between two steps belongs to the first of them.
/// - As many hits as steps, or more: every step has one. No hits, or fewer: no step has one.
/// - Less than 1 step, or anything that is not a number: `false`. The same for a step, rotation or number of steps
///   without end.
/// - Exact while `hits × steps` is at most 2⁵³.
///
/// # Example
/// ```rust
/// use prime_tempo::euclidean_hit;
/// let pattern = |hits: f64, rotation: f64| {
///     (0..8_i32)
///         .map(|step| if euclidean_hit(step.into(), hits, 8.0, rotation) { 'x' } else { '.' })
///         .collect::<String>()
/// };
/// assert_eq!(pattern(3.0, 0.0), "x..x..x.");
/// assert_eq!(pattern(3.0, 1.0), ".x..x..x");
/// assert_eq!(pattern(5.0, -2.0), "x.xx.xx.");
/// ```
#[must_use]
pub fn euclidean_hit(step: f64, hits: f64, steps: f64, rotation: f64) -> bool {
    let place = rotate_step(step, steps, rotation);
    let (hits, steps) = (hits.floor(), count(steps));
    // Apart, because a huge number of hits times the place has no end.
    let is_full = hits >= steps && !place.is_nan();
    is_full || (place * hits).rem_euclid(steps) < hits
}

/// The step of a pattern that is played at a step, when the pattern goes round and starts later.
///
/// Works for any pattern: look up the result in it.
///
/// # Math
///   place = (⌊step⌋ − ⌊rotation⌋) mod steps
///
/// # Arguments
/// * `step` - Step since the start, also below 0
/// * `steps` - Steps in the pattern
/// * `rotation` - How many steps later the pattern starts, also below 0 or more than the pattern has
///
/// # Returns
/// A whole number, `0 ≤ place < steps`
///
/// # Edge cases
/// - A part behind the point is rounded down.
/// - Less than 1 step, or anything that is not a number or has no end: `NaN`.
/// - Exact while `steps` is at most 2⁵³, for every step and rotation.
///
/// # Example
/// ```rust
/// use prime_tempo::rotate_step;
/// // One step later: the last step of the pattern comes first.
/// assert_eq!([0.0, 1.0, 2.0, 3.0].map(|step| rotate_step(step, 4.0, 1.0)), [3.0, 0.0, 1.0, 2.0]);
/// assert_eq!(rotate_step(-1.0, 4.0, 0.0), 3.0);
/// assert!(rotate_step(1.0, 0.0, 0.0).is_nan());
/// ```
#[must_use]
pub fn rotate_step(step: f64, steps: f64, rotation: f64) -> f64 {
    let steps = count(steps);
    // Each on its own first: the difference of two huge numbers is rounded.
    let place = step.floor().rem_euclid(steps) - rotation.floor().rem_euclid(steps);
    let place = place.rem_euclid(steps);
    // With more than 2⁵³ steps a step before the end can be rounded onto it. Adding 0 turns −0 into 0.
    if place >= steps { 0.0 } else { place + 0.0 }
}

// ── Inside a step ─────────────────────────────────────────────────────────

/// The repeat a position falls in, when every step is cut into equal repeats, and the place inside that repeat.
///
/// # Math
///   repeat = ⌊(position − ⌊position⌋) × repeats⌋, place = (position − ⌊position⌋) × repeats − repeat
///
/// # Arguments
/// * `position` - Position in steps, also below 0
/// * `repeats` - Repeats in one step. 1 leaves the step whole
///
/// # Returns
/// `(repeat, place)`, where `repeat` is a whole number from 0 up to `repeats`, without `repeats` itself, and
/// `0 ≤ place < 1`
///
/// # Edge cases
/// - The start of a repeat, from [`ratchet_position`], is in that repeat at place 0, however it was rounded. That holds
///   as long as positions that far from 0 can tell two repeats apart.
/// - A part behind the point of `repeats` is rounded down.
/// - Less than 1 repeat, or anything that is not a number or has no end: `NaN` for both.
///
/// # Example
/// ```rust
/// use prime_tempo::ratchet;
/// assert_eq!(ratchet(2.625, 4.0), (2.0, 0.5));
/// assert_eq!(ratchet(-0.25, 2.0), (1.0, 0.5));
/// ```
#[must_use]
pub fn ratchet(position: f64, repeats: f64) -> (f64, f64) {
    let repeats = count(repeats);
    let step = position.floor();
    let start = |repeat: f64| ratchet_position(step, repeat, repeats);
    // A tiny step before the next step is rounded onto it.
    let inside = (position - step).clamp(0.0, JUST_BELOW_ONE);
    // Rounding can put a position next to a line on the wrong side of it.
    let near = (inside * repeats).floor();
    let repeat = if near + 1.0 < repeats && start(near + 1.0) <= position {
        near + 1.0
    } else if start(near) > position {
        near - 1.0
    } else {
        near
    };
    let place = (position - start(repeat)) * repeats;
    // Adding 0 turns −0 into 0.
    (repeat, place.clamp(0.0, JUST_BELOW_ONE) + 0.0)
}

/// Where a repeat inside a step starts: the way back from [`ratchet`].
///
/// # Math
///   position = step + repeat / repeats
///
/// # Arguments
/// * `step` - The step, also below 0
/// * `repeat` - Which repeat, counted from 0
/// * `repeats` - Repeats in one step
///
/// # Edge cases
/// - A repeat outside the step goes on in the steps next to it.
/// - A part behind the point of `repeats` is rounded down. With less than 1 repeat the result is `NaN`.
///
/// # Example
/// ```rust
/// use prime_tempo::ratchet_position;
/// assert_eq!([0.0, 1.0, 2.0, 3.0].map(|repeat| ratchet_position(5.0, repeat, 4.0)), [5.0, 5.25, 5.5, 5.75]);
/// ```
#[must_use]
pub fn ratchet_position(step: f64, repeat: f64, repeats: f64) -> f64 {
    step + repeat / count(repeats)
}

// ── Swing ─────────────────────────────────────────────────────────────────

/// How long the first step of a pair lasts, in steps. `NaN` when one of the two would have no length.
fn first_length(share: f64) -> f64 {
    if share > 0.0 && share < 1.0 {
        share * PAIR
    } else {
        f64::NAN
    }
}

fn pair_start(position: f64) -> f64 {
    (position / PAIR).floor() * PAIR
}

#[expect(
    clippy::float_cmp,
    reason = "a share next to a half does move the steps"
)]
fn is_straight(share: f64) -> bool {
    share == 0.5
}

/// When a position is played with swing: steps go in pairs, and the first of a pair takes a share of the pair.
///
/// Steps 0 and 1 are a pair, 2 and 3 the next one. Every pair starts where it did, so even steps stay in place and odd
/// steps move. Positions between them move along evenly, and the order never changes.
///
/// # Math
///   pair = 2 × ⌊position / 2⌋, place = position − pair
///
///   place < 1: pair + place × 2 × share
///
///   place ≥ 1: pair + 2 × share + (place − 1) × 2 × (1 − share)
///
/// # Arguments
/// * `position` - Position in steps, also below 0
/// * `share` - The part of a pair that its first step takes, above 0 and below 1. 0.5 is straight, above it the odd
///   steps are late, and 2/3 makes the first step twice as long as the second
///
/// # Returns
/// Position in steps
///
/// # Edge cases
/// - A share of 0.5 returns the position itself, to the last bit.
/// - A share of 0 or less, of 1 or more, or `NaN`: `NaN`.
/// - A position that is not a number, or has no end, gives a moment that is not a number or has no end.
///
/// # Example
/// ```rust
/// use prime_tempo::swing;
/// assert_eq!([0.0, 1.0, 2.0, 3.0].map(|step| swing(step, 0.75)), [0.0, 1.5, 2.0, 3.5]);
/// assert_eq!(swing(-1.0, 0.75), -0.5);
/// assert_eq!(swing(1.0, 0.5), 1.0);
/// ```
#[must_use]
pub fn swing(position: f64, share: f64) -> f64 {
    let first = first_length(share);
    let pair = pair_start(position);
    let place = position - pair;
    if is_straight(share) {
        position
    } else if place < 1.0 {
        pair + place * first
    } else {
        // Added up from the start of the pair, so that rounding cannot change the order.
        pair + (first + (place - 1.0) * (PAIR - first))
    }
}

/// The position that [`swing`] plays at a moment: its way back.
///
/// Look up what to play at the result of this, and the pattern itself needs no swing.
///
/// # Math
///   pair = 2 × ⌊position / 2⌋, place = position − pair
///
///   place < 2 × share: pair + place / (2 × share)
///
///   place ≥ 2 × share: pair + 1 + (place − 2 × share) / (2 × (1 − share))
///
/// # Arguments
/// * `position` - Position in steps, with swing, also below 0
/// * `share` - The part of a pair that its first step takes, above 0 and below 1
///
/// # Returns
/// Position in steps, without swing
///
/// # Edge cases
/// - The moment [`swing`] gives for a whole step leads back to exactly that step, as long as positions that far from 0
///   can tell the steps apart.
/// - The others are those of [`swing`].
///
/// # Example
/// ```rust
/// use prime_tempo::unswing;
/// assert_eq!([0.0, 0.75, 1.5, 1.75].map(|moment| unswing(moment, 0.75)), [0.0, 0.5, 1.0, 1.5]);
/// ```
///
/// With a share of 2/3, a third of all whole ticks come from exactly halfway between two. Which one `round` gives is then
/// up to the last bit, so choose a side. Here it is the earlier one, with 12 ticks in a step:
/// ```rust
/// use prime_tempo::unswing;
/// let straight = |tick: f64| (unswing(tick / 12.0, 2.0 / 3.0) * 12.0 - 1e-6).round();
/// assert_eq!([16.0, 17.0, 18.0, 19.0].map(straight), [12.0, 13.0, 15.0, 16.0]);
/// ```
#[must_use]
pub fn unswing(position: f64, share: f64) -> f64 {
    let first = first_length(share);
    let pair = pair_start(position);
    // The moment that `swing` gives for the odd step, rounded like there.
    let odd = pair + first;
    if is_straight(share) {
        position
    } else if position < odd {
        pair + (position - pair) / first
    } else {
        pair + (1.0 + (position - odd) / (PAIR - first))
    }
}

// ── Loops ─────────────────────────────────────────────────────────────────

/// The position inside a loop, when time goes on and the loop repeats, before its start too.
///
/// For the number of the round, use [`bar_and_beat`](crate::bar_and_beat) with `position - start` and the length.
///
/// # Math
///   start + (position − start) mod length
///
/// # Arguments
/// * `position` - Position since the start of time, in any unit, also below 0
/// * `start` - Where the loop starts, in the same unit
/// * `length` - Length of the loop in the same unit, above 0. It does not have to be whole
///
/// # Returns
/// `start ≤ place < start + length`
///
/// # Edge cases
/// - A position inside the loop stays the same, to the last bit.
/// - A tiny step before the end that is rounded onto it belongs to the next round, and gives the start.
/// - A length of 0 or less, or anything that is not a number or has no end: `NaN`.
///
/// # Example
/// ```rust
/// use prime_tempo::loop_position;
/// assert_eq!([4.0, 11.5, 12.0, 21.0].map(|beat| loop_position(beat, 4.0, 8.0)), [4.0, 11.5, 4.0, 5.0]);
/// assert_eq!(loop_position(-1.0, 0.0, 8.0), 7.0);
/// ```
#[must_use]
pub fn loop_position(position: f64, start: f64, length: f64) -> f64 {
    let length = if length > 0.0 && length.is_finite() {
        length
    } else {
        f64::NAN
    };
    let end = start + length;
    if start <= position && position < end {
        // Adding 0 turns −0 into 0.
        return position + 0.0;
    }
    // Each on its own first: the difference of two huge numbers is rounded.
    let place = position.rem_euclid(length) - start.rem_euclid(length);
    let looped = start + place.rem_euclid(length);
    if looped >= end { start } else { looped }
}
