# prime-tempo -- Math Reference

Musical time for one tempo. All functions are pure: a position in, a position out. No mutation, no state.

A beat is what the tempo counts. Positions count from 0 and can be negative. Nothing is rounded unless stated.

---

## Seconds

$$\text{seconds} = \text{beats} \cdot \frac{60}{\text{bpm}} \qquad \text{beats} = \text{seconds} \cdot \frac{\text{bpm}}{60}$$

## Samples

$$\text{samples\_per\_beat} = \frac{60 \cdot \text{sample\_rate}}{\text{bpm}}$$

$$\text{samples} = \text{beats} \cdot \text{samples\_per\_beat} \qquad \text{beats} = \frac{\text{samples} \cdot \text{bpm}}{60 \cdot \text{sample\_rate}}$$

A beat is rarely a whole number of samples. Rounding it once per beat adds up: at 174 BPM and 44.1 kHz an hour ends
about 24 ms late. So round a position, never a length that is added up.

### A tempo that changes

Add up the beats of each block at the tempo of that block:

$$\text{beats} = \sum_i \frac{n_i \cdot \text{bpm}_i}{60 \cdot \text{sample\_rate}}$$

## Ticks

$$\text{ticks} = \text{beats} \cdot \text{ticks\_per\_beat}$$

The first tick at or after a moment is $\lceil \text{ticks} \rceil$. The ticks inside a block from $a$ to $b$ are
$\lceil a \rceil, \dots, \lceil b \rceil - 1$: neighbouring blocks share no tick and skip none.

The nearest tick is $\lfloor \text{ticks} + \tfrac12 \rfloor$: halfway goes to the later tick on both sides of 0.

### The tempo of ticks that arrive

Ticks $0 \dots n-1$ came at the times $t_i$, each a little early or late. The straight line that fits them best has the
slope

$$\text{seconds per tick} = \frac{\sum w_i t_i}{\sum w_i^2} \qquad w_i = i - \frac{n-1}{2} \qquad
\text{bpm} = \frac{60}{\text{ticks\_per\_beat} \cdot \text{seconds per tick}}$$

The slope is also an average of the steps $t_{i+1} - t_i$ in which each counts for more than nothing, so it is never outside
them. When every tick is at most $\varepsilon$ off, the seconds per tick are at most
$\varepsilon \sum |w_i| / \sum w_i^2$ off, about $3\varepsilon / n$. The last 49 ticks of a MIDI clock, two beats, at 120 BPM with
$\varepsilon = 2$ ms: at most 0.71 BPM.

## Bars

$$\text{bar} = \left\lfloor \frac{\text{beats}}{\text{beats\_per\_bar}} \right\rfloor \qquad
\text{beat} = \text{beats} - \text{bar} \cdot \text{beats\_per\_bar}$$

Rounding down, not towards 0, keeps $0 \le \text{beat} < \text{beats\_per\_bar}$ before the start too: beat $-1$ in
4/4 is the last beat of bar $-1$.

## Hits spread evenly over steps

With $k$ hits in a loop of $n$ steps that starts $r$ steps later, step $i$ has a hit when

$$\big(((i - r) \bmod n) \cdot k\big) \bmod n < k$$

$\text{mod}$ rounds down, so it is never negative. The product passes a multiple of $n$ exactly $k$ times in a loop, and a
hit is the first step at or after each: before the rotation, hit $j$ is on step $\lceil j \cdot n / k \rceil$. From one hit to the
$m$-th after it are $\lfloor m n / k \rfloor$ or $\lceil m n / k \rceil$ steps. Up to rotation there is only one such pattern
(Demaine et al.), and it is the Euclidean rhythm $E(k, n)$.

Bjorklund's algorithm builds the same pattern by dividing the empty steps over the hits, then what is left over those
groups, as Euclid's algorithm does with numbers. It may start at another hit:

| | Published | Here, $r = 0$ |
|---|---|---|
| $E(3, 8)$ | x..x..x. | x..x..x. |
| $E(5, 8)$ | x.xx.xx. | x.x.xx.x, the same with $r = -2$ |

- E. Bjorklund, "The Theory of Rep-Rate Pattern Generation in the SNS Timing System", SNS-NOTE-CNTRL-99, 2003
- G. Toussaint, "The Euclidean Algorithm Generates Traditional Musical Rhythms", BRIDGES, 2005
- E. Demaine et al., "The Distance Geometry of Music", Computational Geometry 42, 2009

## Repeats inside a step

A position $p$ in steps, with every step cut into $m$ equal repeats:

$$\text{repeat} = \big\lfloor (p - \lfloor p \rfloor) \cdot m \big\rfloor \qquad
\text{place} = (p - \lfloor p \rfloor) \cdot m - \text{repeat} \qquad
p = \lfloor p \rfloor + \frac{\text{repeat} + \text{place}}{m}$$

$1/49 \cdot 49$ is less than 1 in floating point. So the repeat is compared with its own rounded start, and a start
always belongs to the repeat it starts.

## Swing

Steps go in pairs of length 2. The first of a pair takes the share $s$ of it, $0 < s < 1$. With
$b = 2 \lfloor p / 2 \rfloor$ and $x = p - b$:

$$\text{swing}(p) = b + \begin{cases} 2 s x & x < 1 \\ 2 s + 2 (1 - s)(x - 1) & x \ge 1 \end{cases} \qquad
\text{unswing}(p) = b + \begin{cases} \dfrac{x}{2 s} & x < 2 s \\ 1 + \dfrac{x - 2 s}{2 (1 - s)} & x \ge 2 s \end{cases}$$

$s = \tfrac12$ is straight, and $s = \tfrac23$ makes the first step twice as long as the second. Both functions rise and are
continuous, so the order stays. Even steps stay in place, and an odd step moves by $2s - 1$.

## Loops

$$\text{place} = \text{start} + (p - \text{start}) \bmod \text{length}$$
