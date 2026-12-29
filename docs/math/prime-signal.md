# prime-signal -- Math Reference

Signal processing for game feel and real-time systems. All functions are pure:
state in, new state out. No mutation.

---

## smoothdamp -- Critically damped spring

Smoothly approaches a target with no overshoot and zero arrival velocity.
The standard "camera follow" function.

### Derivation

A critically damped spring obeys the 2nd-order ODE:

$$\ddot{x} + 2\omega\dot{x} + \omega^2 x = 0$$

where $\omega = \frac{2}{\tau}$ and $\tau$ is the smooth time (approximate time to reach target).
The exact solution is $x(t) = (A + Bt)e^{-\omega t}$, but evaluating the exponential
per frame is expensive. Instead we use a polynomial approximation of the decay factor.

### Implementation

The denominator $k$ approximates $e^{\omega \cdot dt}$ as a 3rd-order polynomial:

$$k = 1 + x + 0.48x^2 + 0.235x^3 \quad \text{where } x = \omega \cdot dt$$

This matches $e^x$ to within 0.1% for typical $dt < 0.1$s.

Update equations:

$$\omega = \frac{2}{\tau}$$

$$k = 1 + \omega\,dt + 0.48\,(\omega\,dt)^2 + 0.235\,(\omega\,dt)^3$$

$$\Delta = x_{\text{current}} - x_{\text{target}}$$

$$\text{temp} = (v + \omega \cdot \Delta) \cdot dt$$

$$v' = \frac{v - \omega \cdot \text{temp}}{k}$$

$$x' = x_{\text{target}} + \frac{\Delta + \text{temp}}{k}$$

Returns $(x', v')$. Both values thread forward to the next frame.

### Edge cases

- $\tau \leq 0$ clamped to $10^{-4}$ to avoid division by zero
- $dt = 0$ returns $(x_{\text{current}}, v)$ unchanged

### Vec2 / Vec3 variants

`smoothdamp_vec2` and `smoothdamp_vec3` apply the scalar smoothdamp independently
to each component.

---

## spring -- Hooke's law with damping

Damped harmonic oscillator. Unlike smoothdamp, this **allows overshoot** --
use for bouncy, physical-feeling motion.

### Math

The equation of motion for a damped spring (mass = 1):

$$\ddot{x} = -k_s(x - x_t) - c\,\dot{x}$$

where $k_s$ is stiffness and $c$ is the damping coefficient.

Integrated via symplectic Euler (preserves energy better than explicit Euler):

$$F = -k_s \cdot (x - x_{\text{target}}) - c \cdot v$$

$$v' = v + F \cdot dt$$

$$x' = x + v' \cdot dt$$

Note: velocity is updated **first**, then position uses the **new** velocity.
This is the symplectic Euler property that prevents energy drift.

### Damping regimes

For unit mass, the critical damping coefficient is:

$$c_{\text{crit}} = 2\sqrt{k_s}$$

| Regime | Condition | Behavior |
|--------|-----------|----------|
| Underdamped | $c < 2\sqrt{k_s}$ | Oscillates around target, decaying |
| Critically damped | $c = 2\sqrt{k_s}$ | Fastest non-oscillating convergence |
| Overdamped | $c > 2\sqrt{k_s}$ | Slow exponential approach, no oscillation |

Typical values: $k_s \in [50, 500]$, $c = 2\sqrt{k_s}$ for critical damping.

### Vec2 / Vec3 variants

`spring_vec2` and `spring_vec3` apply the scalar spring independently
to each component.

---

## low_pass -- Exponential moving average

One-pole IIR low-pass filter. Smooths noisy or rapidly changing input.

### Math

$$\alpha = 1 - e^{-dt / \tau_c}$$

$$y = y_{\text{prev}} + \alpha \cdot (x - y_{\text{prev}})$$

This is equivalent to $\text{lerp}(y_{\text{prev}}, x, \alpha)$.

### Time constant $\tau_c$

$\tau_c$ is the RC time constant: time for the output to reach $\approx 63.2\%$ ($1 - 1/e$)
of a step input.

| $\alpha$ | Behavior |
|----------|----------|
| $\to 0$ | Heavy smoothing, slow response |
| $\to 1$ | No smoothing, instant response |

The exponential form $1 - e^{-dt/\tau_c}$ makes the filter frame-rate independent:
doubling $dt$ produces the same result as two half-steps.

### Edge cases

- $\tau_c \leq 0$ clamped to $10^{-6}$
- $dt = 0$ returns $y_{\text{prev}}$ unchanged

---

## low_pass_delay

How many samples later a steady tone comes out of the low-pass. A string or pipe with that filter in its loop needs a delay
line that is shorter by as much. With $a = 1 - \alpha$, the filter $y_n = a\,y_{n-1} + \alpha\,x_n$ is

$$H(z) = \frac{\alpha}{1 - a z^{-1}}$$

A tone of frequency $f$ turns by $\omega = 2\pi f / f_s$ in each sample. At $z = e^{i\omega}$ the denominator is
$1 - a\cos\omega + i\,a\sin\omega$. Its angle is how far the tone falls behind, and divided by $\omega$ that is a number of
samples:

$$d = \frac{1}{\omega}\,\text{atan2}(a\sin\omega,\; 1 - a\cos\omega)$$

For low tones and a small $\alpha$, $1 - a\cos\omega$ is a small difference of two numbers close to 1, which an `f32` has few
digits for. The same without that difference is $\alpha + 2a\sin^2(\omega/2)$.

### Limits

| Where | $d$ |
|-------|-----|
| $\omega \to 0$ | $a / \alpha$ |
| $\alpha \to 0$ | $\frac{\pi}{2\omega} - \frac12$, a quarter of a turn less half a sample |
| $\alpha = 1$ or $\omega = \pi$ | $0$ |

### Edge cases

- $\alpha$ clamped to $[10^{-9}, 1]$, so with $f = 0$ the result is at most $10^9$
- $f \leq 0$ gives the limit for low tones, and $f$ is at most $f_s / 2$
- $f_s < 1$ treated as $1$

---

## high_pass -- Complement of low_pass

Isolates fast changes and removes slow drift (DC offset).

### Math

$$y_{\text{lp}} = \text{low\_pass}(y_{\text{prev\_lp}}, x, \tau_c, dt)$$

$$y_{\text{hp}} = x - y_{\text{lp}}$$

Returns $(y_{\text{hp}}, y_{\text{lp}})$ -- thread $y_{\text{lp}}$ forward as state.

A constant (DC) input produces $y_{\text{hp}} \to 0$ as $y_{\text{lp}}$ converges to the input.
A sudden step produces a spike that decays with time constant $\tau_c$.

Use cases: detecting sudden inputs, removing gravity from accelerometer data,
isolating transients.

---

## deadzone -- Input remapping with response curve

Applies a deadzone threshold and power-curve shaping to a raw axis value (e.g. gamepad stick).

### Math

Given raw value $r \in [-1, 1]$:

$$\text{deadzone}(r, d, \gamma) = \begin{cases} 0 & |r| < d \\ \text{sign}(r) \cdot t^\gamma & |r| \geq d \end{cases}$$

where:

$$t = \frac{|r| - d}{1 - d}$$

The remap $t$ maps the live zone $[d, 1]$ to $[0, 1]$, so there is no discontinuous
jump at the deadzone boundary. The power curve $\gamma$ shapes the response:

| $\gamma$ | Response |
|-----------|----------|
| $1.0$ | Linear after deadzone |
| $2.0$ | Quadratic -- slow near deadzone, fast at max deflection |
| $0.5$ | Square root -- fast near deadzone, leveling off at max |

### Edge cases

- $|r| > 1$ clamped to $[-1, 1]$
- $d \geq 1$ always returns $0$
- $\gamma \leq 0$ clamped to $0.01$

## svf_step

Resonant state-variable filter, solved with the trapezoidal rule (Simper, 2013). The state is the
charge of two integrators, $s_b$ and $s_l$. With $g = \tan(\pi f_c / f_s)$ and $k = 1/Q$:

$$b = \frac{s_b + g\,(x - s_l)}{1 + g\,(g + k)} \qquad l = s_l + g\,b \qquad h = x - k\,b - l$$

$$s_b' = 2b - s_b \qquad s_l' = 2l - s_l$$

The gain at $f_c$ is $Q$ for the low-pass and high-pass outputs. Stability does not depend on the cutoff
staying still, so it can move every sample.

---

## diode_ladder_step

Four capacitors in a row with diodes between them, as in the bass synthesizer of acid house. For quiet sounds a diode is a
resistor, so each stage is pulled by both of its neighbours. The first capacitor is half as big, so it moves twice as fast:

$$\begin{aligned}
y_1' &= 2\,(u - y_1 + y_2) \\
y_2' &= y_1 - 2 y_2 + y_3 \\
y_3' &= y_2 - 2 y_3 + y_4 \\
y_4' &= y_3 - 2 y_4
\end{aligned} \qquad u = \tanh(x - k\,y_4)$$

Without the tanh, $y_3 = (s+2)\,y_4$ and so on up to $u$, which gives

$$\frac{y_4}{x} = \frac{1}{\tfrac12 s^4 + 4 s^3 + 10 s^2 + 8 s + 1 + k}$$

It sings where $4 s^3 + 8 s = 0$, so at $s = i\sqrt2$, and there $\tfrac12 \cdot 4 - 10 \cdot 2 + 1 + k = 0$ gives
$k = 17$. So $k = 17 \cdot \text{resonance}$, and a stage has the pace $g / \sqrt2$ with $g = \tan(\pi f_c / f_s)$.

[Tim Stinchcombe](https://www.timstinchcombe.co.uk/index.php?pge=diode) worked the same out from the circuit: with $s$ counted
in another unit it is $s^4 + 6.727 s^3 + 14.142 s^2 + 9.514 s + 1$.

---

## transistor_ladder_step

Four stages in a row, each a pair of transistors with a capacitor between them. The current through a pair is the tanh of the
voltage across it. So a stage gains the tanh of the one before and loses its own:

$$y_n' = \omega\,(\tanh y_{n-1} - \tanh y_n) \qquad y_0 = x - k\,y_4 \qquad k = 4 \cdot \text{resonance}$$

For quiet sounds $\tanh y = y$, which leaves the four one-pole low-passes of `ladder_step`, and it sings from $k = 4$ at $\omega$.

### In samples

With $g = \tan(\pi f_c / f_s)$ and the charge $s_n$, the trapezoidal rule is

$$y_n = s_n + g\,(\tanh y_{n-1} - \tanh y_n) \qquad s_n' = 2 y_n - s_n$$

There is exactly one solution: from any $y_0$ the stages follow one by one, each rises with the one before, so
$y_0 + k\,y_4 - x$ only rises with $y_0$ and is 0 once. There is no formula for it. Write each bend as a gain,
$\tanh y = b(y)\,y$ with $0 < b \leq 1$, and divide by $1 + g$, with $h = g / (1 + g)$:

$$y_n = \frac{(1-h)\,s_n + h\,b_{n-1}\,y_{n-1}}{1 - h + h\,b_n}$$

If the gains are known, each $y_n$ is a rest plus a share of $y_0$, say $y_4 = r + t\,y_0$, and the loop closes with

$$y_0 = \frac{x - k\,r}{1 + k\,t}$$

The gains come from the charges $s_n$ first, which are half a sample old, and then once more from the $y_n$ which that gives.

Why gains and not Newton's method, which comes nearer in as many steps: a tanh is flat where it is loud, and Newton's
method takes that slope for the whole way. With a cutoff near half the sample rate it jumps far past the solution. The gains
are never below 0, so $1 + k\,t \geq 1$ and each denominator is at least $1 - h$, whatever the guess.

### How flat it sings

A sine that goes through a tanh comes out weaker, so a stage with a loud sound on it is slower, as if $\omega$ were lower. The
sine grows until the loop gives back just as much as is lost. More resonance makes it louder, and with that flatter.

---

## db_to_gain

$$g = 10^{\,\text{dB} / 20}$$

For the height of a wave. Its power goes with the square of that, hence 20 and not 10. Decibels add up, so gains multiply.

---

## fade_factor

What is left after $dt$ seconds of a sound that takes $L$ seconds to fall by 60 dB, which is to a thousandth:

$$y = 10^{-3\,dt / L} = e^{-6.908\,dt / L}$$

---

## ring_step

A point that turns around 0 and comes nearer to it. Its height is a sine that dies away. With
$\theta = 2\pi f / f_s$ and $r = 10^{-3 / (L f_s)}$, one sample is

$$s' = r\,(s \cos\theta + c \sin\theta) \qquad c' = r\,(c \cos\theta - s \sin\theta)$$

and after a hit of 1, which goes into $c$,

$$y(t) = \sin(2\pi f t) \cdot 10^{-3t / L}$$

For a long low tone $r \cos\theta$ is so close to 1 that rounding would change its length. So the step takes away what
is lost instead, which is a small number and keeps its digits:

$$1 - r\cos\theta = (1 - r) + 2r \sin^2\frac{\theta}{2}$$

A turn with $r \le 1$ makes no point go further out, so pitch and length can change at every sample.
