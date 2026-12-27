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
