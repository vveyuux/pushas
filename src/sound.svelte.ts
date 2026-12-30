import { records } from './records'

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
  if (sound.volume) wake()
}

function wake() {
  if (!audio) {
    audio = new AudioContext()
    out = new WaveShaperNode(audio, { curve: soft })
    out.connect(audio.destination)
  }
  if (audio.state === 'suspended') audio.resume()
}

let heard = -1e9 // when the last sound was made
let beside = false

/** Swells and dies away. `after` is in seconds, like every length here. */
function ring(source: AudioScheduledSourceNode, last: AudioNode, after: number, length: number, volume: number, rise: number) {
  heard = performance.now()
  const start = audio!.currentTime + after
  // The music makes room, so a key is as clear as it is without it.
  if (under && !beside) {
    under.gain.cancelScheduledValues(0)
    under.gain.setTargetAtTime(0.4, audio!.currentTime, 0.01)
    under.gain.setTargetAtTime(1, start + rise + Math.min(length, 0.15), 0.18)
  }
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

/** A sound beside the music, which stays as loud as it is. For the knob that sets how loud. */
export function aside(sound: () => void) {
  beside = true
  sound()
  beside = false
}

let rolled = 0

export const play: Kit & { assign: (index: number) => void; success: () => void; fail: () => void; lamp: (on: boolean) => void; file: (into: boolean) => void; stamp: () => void } = {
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
  /** A light switch on the wall. It springs over and hits the other side, lower when it goes off. */
  lamp(on) {
    hit(on ? 2600 : 2100, 1.2, 0.006, on ? 0.3 : 0.26)
    const after = on ? 0.014 : 0.017
    hit(on ? 1700 : 1150, 3.5, on ? 0.022 : 0.026, 0.58, after)
    thud(on ? 430 : 310, on ? 300 : 190, on ? 0.035 : 0.045, 0.22, after)
    hit(on ? 4800 : 3600, 1.5, 0.004, on ? 0.2 : 0.14, after + 0.001)
  },
  /** A sheet slides onto a pile, or off it again. */
  file(into) {
    hit(into ? 1500 : 2300, 0.8, 0.07, 0.11, 0, into ? 2700 : 1200, 0.02)
    thud(into ? 260 : 210, into ? 170 : 150, 0.035, 0.09, 0.075)
  },
  /** A heavy stamp comes down on paper. */
  stamp() {
    hit(700, 0.7, 0.05, 0.06, 0, 420, 0.03)
    thud(150, 52, 0.13, 0.34, 0.07)
    hit(1500, 0.8, 0.022, 0.2, 0.07)
    hit(2600, 1, 0.06, 0.035, 0.15, 1500, 0.02)
  },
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

const kept = localStorage.getItem('record')
const orders = ['on', 'one', 'shuffle'] as const
export const music = $state({
  on: false,
  track: (records.find((r) => r.id === kept) ?? records[0]).id,
  /** From 0 to 10, on its own: the wheel is for the keys. */
  volume: Number(localStorage.getItem('music') ?? 5),
  /** After a song: on to the next record, the same one again, or any of them. */
  order: orders.find((o) => o === localStorage.getItem('order')) ?? 'on',
})

let level: GainNode | undefined // its volume
let under: GainNode | undefined // lower while a key sounds
let ear: AnalyserNode | undefined
let pressed: { track: string; buffer: Promise<AudioBuffer> } | undefined // some 80 MB
let drop: ReturnType<typeof setTimeout>
let record: { source: AudioBufferSourceNode; fade: GainNode; begun: number } | undefined
let at = 0 // where the needle was lifted, in seconds
let asked = 0

const loudness = () => 0.26 * (music.volume / 5) ** 1.5

export function setMusicVolume(volume: number, glide = 0.03) {
  music.volume = volume
  localStorage.setItem('music', String(volume))
  level?.gain.setTargetAtTime(loudness(), audio!.currentTime, glide)
}

const press = async (track: string) => audio!.decodeAudioData(await (await fetch(records.find((r) => r.id === track)!.file)).arrayBuffer())

const lead = 0.1 // the file starts with this much of its own end

/** Where the needle is in the song, in seconds. */
export function place() {
  const from = Math.max(0, at - lead)
  return record ? (from + Math.max(0, audio!.currentTime - record.begun)) % (record.source.loopEnd - lead) : from
}

/** How loud each pitch is right now, low to high. */
export const hear = (into: Uint8Array<ArrayBuffer>) => ear?.getByteFrequencyData(into)

/** How fast a hand on the record turns it. 1 is the speed it plays at. */
export function push(speed: number) {
  if (!record) return
  record.source.loop = true // it does not end under a hand
  record.source.playbackRate.setTargetAtTime(Math.min(3, speed), audio!.currentTime, 0.02)
}

export function seek(seconds: number) {
  at = lead + seconds
  if (!record) return
  const { source, fade } = record
  const now = audio!.currentTime
  fade.gain.setTargetAtTime(0, now, 0.01)
  source.stop(now + 0.08)
  lower(source.buffer!, 0.02)
}

/** The needle comes down on it. */
function lower(buffer: AudioBuffer, wait: number) {
  const { seconds } = records.find((r) => r.id === music.track)!
  const source = new AudioBufferSourceNode(audio!, { buffer, loop: music.order === 'one', loopStart: lead, loopEnd: lead + seconds })
  const fade = new GainNode(audio!)
  source.connect(fade).connect(under!)
  const begun = audio!.currentTime + wait
  source.start(begun, Math.max(at, lead))
  record = { source, fade, begun }
  source.onended = () => {
    if (record?.source === source) skip(1) // the song is over, nobody stopped it
  }
}

export function setOrder(order: typeof music.order) {
  music.order = order
  localStorage.setItem('order', order)
  if (record) record.source.loop = order === 'one'
}

let turns = [music.track] // the records that had a turn, for a shuffle that plays them all

/** Puts on the next record, or the one before. */
export function skip(by: 1 | -1) {
  if (music.order === 'shuffle') {
    if (by < 0 && turns.length > 1) {
      const [before] = turns.splice(-2)
      return spin(before)
    }
    if (turns.length >= records.length) turns = [music.track]
    const rest = records.filter((r) => !turns.includes(r.id))
    if (by > 0) return spin(rest[Math.floor(Math.random() * rest.length)].id)
  }
  const track = records.findIndex((r) => r.id === music.track)
  return spin(records[(track + by + records.length) % records.length].id)
}

/** How long a record takes to stand still. */
export const SLOW = 0.12

/** The record slows down under your hand. */
function lift() {
  if (!record) return
  at = lead + place()
  const { source, fade } = record
  const now = audio!.currentTime
  record = undefined
  source.playbackRate.cancelScheduledValues(now)
  source.playbackRate.setValueAtTime(source.playbackRate.value, now) // under a hand it stands still already
  source.playbackRate.linearRampToValueAtTime(0.05, now + SLOW)
  fade.gain.setValueAtTime(1, now)
  fade.gain.linearRampToValueAtTime(0, now + SLOW)
  source.stop(now + SLOW)
}

/** It stays ready for when you go on soon, and is not in the way when you don't. */
function keep() {
  clearTimeout(drop)
  drop = setTimeout(() => (pressed = undefined), 60_000)
}

/** Reads the record that is on the player, so it sounds as soon as you press play. */
export function prepare() {
  if (music.on) return
  wake()
  if (pressed?.track !== music.track) pressed = { track: music.track, buffer: press(music.track) }
  pressed.buffer.catch(() => (pressed = undefined))
  keep()
}

/** Puts a record on, or stops the one that is playing. That one goes on where it was. */
export async function spin(track = music.track) {
  const mine = ++asked
  const same = track === music.track
  lift()
  clearTimeout(drop)
  if (music.on && same) {
    music.on = false
    hit(1500, 1, 0.02, 0.1)
    keep()
    return
  }
  if (!same) {
    at = 0
    music.track = track
    localStorage.setItem('record', track)
    turns = [...turns.filter((id) => id !== track), track]
  }
  if (!music.on && !music.volume) setMusicVolume(3) // nobody plays a record to hear nothing
  music.on = true
  wake()
  const wait = same ? 0.02 : 0.5 // another record is on its way first
  const down = audio!.currentTime + wait
  thud(120, 60, 0.06, 0.16, Math.max(0, wait - 0.05))
  hit(2600, 0.8, 0.05, 0.05, Math.max(0, wait - 0.05))
  if (pressed?.track !== track) pressed = { track, buffer: press(track) }
  const buffer = await pressed.buffer.catch(() => undefined)
  if (mine !== asked) return
  if (!buffer) {
    pressed = undefined
    music.on = false
    return play.fail()
  }
  if (!level || !under) {
    level = new GainNode(audio!, { gain: loudness() })
    under = new GainNode(audio!)
    ear = new AnalyserNode(audio!, { smoothingTimeConstant: 0.7 })
    under.connect(level).connect(audio!.destination)
    under.connect(ear)
  }
  lower(buffer, Math.max(0.01, down - audio!.currentTime)) // the needle doesn't wait for the song on top of that
}
