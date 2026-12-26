import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as color from '../index'

const FUNCTIONS: Functions = {
  srgb_to_linear: color.srgbToLinear,
  linear_to_srgb: color.linearToSrgb,
  'srgb_to_linear, a tenth': (r, g, b) => color.srgbToLinear(r / 10, g / 10, b / 10),
  'linear_to_srgb, a hundredth': (r, g, b) => color.linearToSrgb(r / 100, g / 100, b / 100),
  srgb_to_oklab: color.srgbToOklab,
  'oklab_to_srgb, a and b less a half': (l, a, b) => color.oklabToSrgb(l, a - 0.5, b - 0.5),
  srgb_to_hsl: color.srgbToHsl,
  srgb_to_hsv: color.srgbToHsv,
  'hsl_to_srgb, turns': (h, s, l) => color.hslToSrgb(h * 360, s, l),
  'hsv_to_srgb, turns': (h, s, v) => color.hsvToSrgb(h * 360, s, v),
  'oklab_mix, with 0.2 0.7 0.4': (r, g, b, t) => color.oklabMix(r, g, b, 0.2, 0.7, 0.4, t),
  luminance: color.luminance,
  contrast_ratio: color.contrastRatio,
  palette_complementary: color.paletteComplementary,
  palette_triadic: (r, g, b) => color.paletteTriadic(r, g, b).flat(),
  palette_analogous: (r, g, b) => color.paletteAnalogous(r, g, b).flat(),
}

const values = stored('prime-color')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
