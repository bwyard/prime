import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as tempo from '../index'

const FUNCTIONS: Functions = {
  beats_to_seconds: tempo.beatsToSeconds,
  seconds_to_beats: tempo.secondsToBeats,
  samples_per_beat: tempo.samplesPerBeat,
  beats_to_samples: tempo.beatsToSamples,
  samples_to_beats: tempo.samplesToBeats,
  beats_to_ticks: tempo.beatsToTicks,
  beats_to_nearest_tick: tempo.beatsToNearestTick,
  ticks_to_beats: tempo.ticksToBeats,
  bar_and_beat: tempo.barAndBeat,
  'bar_and_beat, before the start': (beats, perBar) => tempo.barAndBeat(-20 * beats, perBar),
  beats_at: tempo.beatsAt,
  euclidean_hit: (step, hits, steps, rotation) => Number(tempo.euclideanHit(step, hits, steps, rotation)),
  rotate_step: tempo.rotateStep,
  ratchet: tempo.ratchet,
  'ratchet, at the start of a repeat': (step, repeat, repeats) =>
    tempo.ratchet(tempo.ratchetPosition(Math.floor(step), Math.floor(repeat), repeats), repeats),
  ratchet_position: tempo.ratchetPosition,
  swing: tempo.swing,
  unswing: tempo.unswing,
  'unswing, of a swung step': (thousandth, share) => {
    const moment = tempo.swing(Math.floor(thousandth * 1_000), share)
    return [moment, tempo.unswing(moment, share)]
  },
  loop_position: tempo.loopPosition,
  'loop_position, far before the start': (position, start, length) => tempo.loopPosition(-1_000 * position, start, length),
}

// Both count with 64 bits, so every digit is the same, and the sign of a zero too.
const values = stored('prime-tempo', Object.is)

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
