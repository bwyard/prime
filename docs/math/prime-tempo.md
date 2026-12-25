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

## Bars

$$\text{bar} = \left\lfloor \frac{\text{beats}}{\text{beats\_per\_bar}} \right\rfloor \qquad
\text{beat} = \text{beats} - \text{bar} \cdot \text{beats\_per\_bar}$$

Rounding down, not towards 0, keeps $0 \le \text{beat} < \text{beats\_per\_bar}$ before the start too: beat $-1$ in
4/4 is the last beat of bar $-1$.
