import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as dynamics from '../index'

const wave = (x: number): number => Math.sin(1.3 * x) + 0.4 * x
const pull = (t: number, y: number): number => Math.cos(1.3 * t) - 0.7 * y
const swirl = (t: number, [x, y, z]: [number, number, number]): [number, number, number] => [y - t, z - 0.5 * x, x * t - y]
const DUFFING = { delta: 0.3, alpha: -1.1, beta: 0.9, gamma: 0.5, omega: 1.2 }

const FUNCTIONS: Functions = {
  'lorenz_step, 10, 28, 2.5, 0.02': (x, y, z) => dynamics.lorenzStep([x, y, z], 10, 28, 2.5, 0.02),
  'rossler_step, 0.2, 0.3, 5.7, 0.1': (x, y, z) => dynamics.rosslerStep([x, y, z], 0.2, 0.3, 5.7, 0.1),
  'duffing_step, 0.3, -1.1, 0.9, 0.5, 1.2, 0.3': (x, v, t) => dynamics.duffingStep([x, v], t, DUFFING, 0.3),
  'van_der_pol_step, 1.4, 0.3': (x, v) => dynamics.vanDerPolStep(x, v, 1.4, 0.3),
  logistic: dynamics.logistic,
  'lotka_volterra_step, 1.1, 0.4, 0.3, 0.6, 0.1': (x, y) => dynamics.lotkaVolterraStep(x, y, 1.1, 0.4, 0.3, 0.6, 0.1),
  'sir_step, 0.7, 0.3, 0.2': (s, i, r) => dynamics.sirStep(s, i, r, 0.7, 0.3, 0.2),
  'gray_scott_step, 0.04, 0.06, 0.5': (u, v, a, b) => dynamics.grayScottStep(u, v, a, b, 0.04, 0.06, 0.5),
  rk4_step: (y, t, dt) => dynamics.rk4Step(y, t, dt, pull),
  'rk4_step3, 0.4': (x, y, z, t) => dynamics.rk4Step3([x, y, z], t, 0.4, swirl),
  euler_step: (y, t, dt) => dynamics.eulerStep(y, t, dt, pull),
  'derivative, 0.1': (x) => dynamics.derivative(wave, x, 0.1),
  'derivative2, 0.1': (x) => dynamics.derivative2(wave, x, 0.1),
  'gradient_2d, 0.1': (x, y) => dynamics.gradient2d((x, y) => wave(x) * y + y * y, x, y, 0.1),
  'integrate_trapezoidal, 7': (a, b) => dynamics.integrateTrapezoidal(wave, a, b, 7),
  'integrate_simpson, 6': (a, b) => dynamics.integrateSimpson(wave, a, b, 6),
  'integrate_simpson, 7': (a, b) => dynamics.integrateSimpson(wave, a, b, 7),
  'integrate_adaptive, 0.001, 1': (a, b) => dynamics.integrateAdaptive(wave, a, b, 0.001, 1),
  'rk45_adaptive, 0, 3, 1.5, 0.001': (y) => dynamics.rk45Adaptive(y, 0, 3, 1.5, 0.001, pull),
  'newton_raphson, 0.0001, 20': (x) => dynamics.newtonRaphson((x) => x ** 3 + 2 * x - 1, x, 0.0001, 20)[0],
  'bisection, 2, 0.01, 20': (a) => dynamics.bisection((x) => x ** 3 + 2 * x - 9, a, 2, 0.01, 20),
}

const values = stored('prime-dynamics')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
