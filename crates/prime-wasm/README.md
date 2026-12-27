# prime-wasm

WebAssembly bindings for the prime math ecosystem. Exposes many of the functions of the other crates to JavaScript/TypeScript via wasm-bindgen.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

Flat WASM-friendly API: points and colors go in as separate numbers, and arrays come back as `Float32Array` or `Float64Array`. Among others:

- **Color:** `srgb_to_oklab`, `oklab_to_srgb`, `srgb_to_linear`, `linear_to_srgb`, `hsl_to_srgb`, `srgb_to_hsl`, `srgb_to_hsv`, `hsv_to_srgb`, `oklab_mix`, `luminance`, `contrast_ratio`, `palette_complementary`, `palette_triadic`, `palette_analogous`
- **Sound:** `saw_step`, `pulse_step`, `triangle_step`, `exp_curve`, `glide`, `adsr_step`, `adsr_curve_step`, `svf_step`
- **Musical time:** `beats_to_seconds`, `beats_to_samples`, `beats_to_nearest_tick`, `bar_and_beat`, `euclidean_hit`, `swing` and the other functions of `prime-tempo`, with 64 bits
- **SDF:** `sdf_sphere`, `sdf_box`, `sdf_torus`, `sdf_capsule`
- **Noise:** `value_noise_2d`, `perlin_2d`, `simplex_2d`, `fbm_2d`, `curl_2d` and their 3D versions, `worley_2d`

Functions that take other functions, such as `rk4_step` and `render`, are not wrapped, and neither are some others. `src/lib.rs` lists all that are.

## Usage

Build with `wasm-pack`:

```bash
wasm-pack build --target web
```

Then in JavaScript/TypeScript:

```js
import init, { srgb_to_oklab, sdf_sphere } from './pkg/prime_wasm.js';

await init();

const [l, a, b] = srgb_to_oklab(0.8, 0.2, 0.4);
const dist = sdf_sphere(1, 0, 0,  // point
                        0, 0, 0,  // center
                        0.5);     // radius
```

## License

MIT
