export const sound = $state({
  /** From 0, silent, to 10. Earlier versions only had on and off. */
  volume: Number(localStorage.getItem('volume') ?? (localStorage.getItem('sound') === 'off' ? 0 : 5)),
  /** What the keys sound like they are made of. */
  kit: (localStorage.getItem('kit') ?? 'amp') as keyof typeof kits,
})

let audio: AudioContext | undefined
let out: AudioNode
// Leaves everything alone up to 0.7 and bends what is louder, so sounds on top of each other never crackle.
const soft = Float32Array.from({ length: 2001 }, (_, i) => {
  const x = i / 1000 - 1
  return Math.sign(x) * (Math.abs(x) < 0.7 ? Math.abs(x) : 0.7 + 0.3 * Math.tanh((Math.abs(x) - 0.7) / 0.3))
})

/** Webviews only allow sound after a click or key press, so call this from one. */
export function unlock() {
  if (!sound.volume) return
  if (!audio) {
    audio = new AudioContext()
    out = new WaveShaperNode(audio, { curve: soft })
    out.connect(audio.destination)
  }
  if (audio.state === 'suspended') audio.resume()
}

let heard = -1e9 // when the last sound was made

/** Swells and dies away. `after` is in seconds, like every length here. */
function ring(source: AudioScheduledSourceNode, last: AudioNode, after: number, length: number, volume: number, rise: number) {
  heard = performance.now()
  const start = audio!.currentTime + after
  const gain = new GainNode(audio!, { gain: 0 })
  gain.gain.setValueAtTime(0, start)
  gain.gain.linearRampToValueAtTime(volume * (sound.volume / 5) ** 2, start + rise)
  gain.gain.exponentialRampToValueAtTime(0.0001, start + rise + length)
  last.connect(gain).connect(out)
  source.start(start)
  source.stop(start + rise + length)
}

function note(pitch: number, after: number, length: number, volume: number) {
  if (!sound.volume) return
  unlock()
  const tone = new OscillatorNode(audio!, { type: 'triangle', frequency: pitch })
  ring(tone, tone, after, length, volume, 0.004)
}

/** No two presses of a real thing sound the same. */
const sway = (most: number) => 1 + (Math.random() * 2 - 1) * most

let grit: AudioBuffer | undefined
/** One thing hits or brushes another. A higher `focus` rings more. */
function hit(pitch: number, focus: number, length: number, volume: number, after = 0, to = pitch, rise = 0.001) {
  if (!sound.volume) return
  unlock()
  if (!grit) {
    grit = audio!.createBuffer(1, audio!.sampleRate / 2, audio!.sampleRate)
    grit.getChannelData(0).forEach((_, i, all) => (all[i] = Math.random() * 2 - 1))
  }
  const start = audio!.currentTime + after
  const by = sway(0.04)
  const noise = new AudioBufferSourceNode(audio!, { buffer: grit, loop: true, loopStart: Math.random() * 0.2 })
  const filter = new BiquadFilterNode(audio!, { type: 'bandpass', Q: focus })
  filter.frequency.setValueAtTime(pitch * by, start)
  filter.frequency.exponentialRampToValueAtTime(to * by, start + rise + length)
  ring(noise, noise.connect(filter), after, length, volume, rise)
}

/** The weight behind it: a low tone that falls. */
function thud(pitch: number, to: number, length: number, volume: number, after = 0) {
  if (!sound.volume) return
  unlock()
  const start = audio!.currentTime + after
  const by = sway(0.012)
  const tone = new OscillatorNode(audio!)
  tone.frequency.setValueAtTime(pitch * by, start)
  tone.frequency.exponentialRampToValueAtTime(to * by, start + length)
  ring(tone, tone, after, length, volume, 0.0015)
}

// Each account has its own note, so you can hear which one you picked.
const scale = [523, 659, 784, 587, 880, 698]

type Kit = {
  /** A key goes in, and `tap` is it coming back. The quietest of all, as it is heard the most. */
  press: () => void
  tap: () => void
  /** One tooth of a wheel. Short, so a flick stays a row of clicks. */
  tick: (step: number) => void
  /** A heading goes by while you scroll. About half as loud as `press`. */
  roll: () => void
  flip: (on: boolean) => void
  /** Slides along and falls into place. */
  slide: () => void
  /** Paper out of a folder, or back in and the folder shut. */
  folder: (open: boolean) => void
}

/** The soft, heavy keys of an amplifier. */
const amp: Kit = {
  press() {
    thud(175, 85, 0.07, 0.105)
    hit(1100, 0.7, 0.02, 0.075)
  },
  tap() {
    thud(250, 190, 0.03, 0.055)
    hit(2100, 1, 0.013, 0.08)
  },
  tick(step: number) {
    hit(2000 + step * 80, 6, 0.013, 0.72)
    hit(4400, 1.5, 0.005, 0.22)
  },
  roll: () => hit(1700, 1.5, 0.012, 0.09),
  flip(on: boolean) {
    if (on) {
      thud(190, 95, 0.06, 0.17)
      hit(1300, 0.8, 0.018, 0.15)
      thud(330, 250, 0.045, 0.12, 0.055)
      hit(2500, 1.4, 0.016, 0.15, 0.055)
    } else {
      thud(300, 220, 0.035, 0.09)
      hit(2300, 1.4, 0.014, 0.12)
      thud(150, 75, 0.08, 0.2, 0.055)
      hit(900, 0.8, 0.02, 0.14, 0.055)
    }
  },
  slide() {
    hit(900, 0.7, 0.11, 0.05, 0, 1500, 0.05)
    thud(205, 115, 0.05, 0.16, 0.12)
    hit(1700, 1, 0.014, 0.12, 0.12)
  },
  folder(open: boolean) {
    if (open) {
      hit(700, 0.8, 0.2, 0.15, 0, 2100, 0.07)
      thud(210, 150, 0.05, 0.1, 0.16)
    } else {
      hit(1900, 0.8, 0.14, 0.12, 0, 600, 0.03)
      thud(165, 80, 0.075, 0.18, 0.11)
    }
  },
}

/** A good keyboard. */
const click: Kit = {
  press() {
    hit(3900, 1.2, 0.009, 0.26)
    hit(1750, 5, 0.028, 0.39)
    thud(430, 300, 0.024, 0.09)
  },
  tap() {
    hit(4700, 1.6, 0.008, 0.21)
    hit(2600, 6, 0.018, 0.25)
  },
  tick(step) {
    hit(2400 + step * 100, 7, 0.013, 0.9)
    hit(5200, 1.5, 0.005, 0.3)
  },
  roll: () => hit(2200, 4, 0.014, 0.22),
  flip(on) {
    const [first, second] = on ? [1500, 2700] : [2500, 1250]
    hit(first * 2, 2, 0.01, 0.4)
    hit(first, 5, 0.024, 0.46)
    hit(second * 2, 2, 0.009, 0.38, 0.042)
    hit(second, 6, 0.028, 0.54, 0.042)
  },
  slide() {
    hit(4200, 1.4, 0.007, 0.22)
    hit(3700, 1.2, 0.009, 0.34, 0.12)
    hit(1900, 5, 0.026, 0.48, 0.12)
  },
  folder(open) {
    const edges = open ? [0, 0.035, 0.066, 0.093] : [0, 0.03]
    edges.forEach((after, i) => hit(open ? 2300 + i * 500 : 3300, 3, 0.013, 0.28, after))
    if (open) return hit(2600, 0.9, 0.12, 0.12, 0, 4600, 0.05)
    hit(1500, 5, 0.03, 0.56, 0.085)
    hit(3900, 1.2, 0.008, 0.3, 0.085)
  },
}

/** A wooden toy, a little tune in every key. */
const wood: Kit = {
  press: () => block(523, 0.06),
  tap: () => block(784, 0.035),
  tick: (step) => block(392 * 2 ** ([0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26][step] / 12), 0.1),
  roll: () => block(659, 0.026),
  flip(on) {
    block(on ? 523 : 784, 0.1)
    block(on ? 784 : 523, 0.12, 0.075)
  },
  slide() {
    hit(1300, 0.8, 0.1, 0.03, 0, 1900, 0.04)
    block(659, 0.11, 0.115)
  },
  folder(open) {
    hit(open ? 1200 : 2400, 0.8, 0.12, 0.045, 0, open ? 2600 : 900, 0.04)
    if (open) [523, 659, 784].forEach((pitch, i) => block(pitch, 0.08, 0.01 + i * 0.05))
    else [784, 523].forEach((pitch, i) => block(pitch, 0.09, 0.01 + i * 0.065))
  },
}

function block(pitch: number, volume: number, after = 0) {
  thud(pitch, pitch * 0.94, 0.085, volume, after)
  thud(pitch * 2.76, pitch * 2.7, 0.03, volume * 0.32, after)
  hit(pitch * 3, 1, 0.006, volume * 0.5, after)
}

export const kits = { amp, click, wood }

let rolled = 0

export const play: Kit & { assign: (index: number) => void; success: () => void; fail: () => void } = {
  press: () => kits[sound.kit].press(),
  tap: () => kits[sound.kit].tap(),
  tick: (step) => kits[sound.kit].tick(step),
  /** Not on top of another sound, so a jump by key or search only makes its own. */
  roll() {
    const now = performance.now()
    if (now - heard < (heard === rolled ? 90 : 600)) return
    kits[sound.kit].roll()
    rolled = heard
  },
  flip: (on) => kits[sound.kit].flip(on),
  slide: () => kits[sound.kit].slide(),
  folder: (open) => kits[sound.kit].folder(open),
  assign(index: number) {
    if (index < 0) return note(294, 0, 0.12, 0.06)
    const pitch = scale[index % scale.length]
    note(pitch, 0, 0.2, 0.07)
    note(pitch * 2, 0.05, 0.22, 0.03)
  },
  success: () => [659, 784, 1047].forEach((pitch, i) => note(pitch, i * 0.07, 0.24, 0.06)),
  fail: () => [220, 175].forEach((pitch, i) => note(pitch, i * 0.09, 0.18, 0.07)),
}

export function setVolume(volume: number) {
  sound.volume = volume
  localStorage.setItem('volume', String(volume))
}

export function setKit(kit: keyof typeof kits) {
  sound.kit = kit
  localStorage.setItem('kit', kit)
}
