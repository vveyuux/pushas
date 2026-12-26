/** From 0, silent, to 10. Earlier versions only had on and off. */
export const sound = $state({ volume: Number(localStorage.getItem('volume') ?? (localStorage.getItem('sound') === 'off' ? 0 : 5)) })

let audio: AudioContext | undefined

/** Webviews only allow sound after a click or key press, so call this from one. */
export function unlock() {
  if (!sound.volume) return
  audio ??= new AudioContext()
  if (audio.state === 'suspended') audio.resume()
}

function note(pitch: number, after: number, length: number, volume: number) {
  if (!sound.volume) return
  unlock()
  const start = audio!.currentTime + after
  const tone = new OscillatorNode(audio!, { type: 'triangle', frequency: pitch })
  const gain = new GainNode(audio!, { gain: 0 })
  gain.gain.setValueAtTime(0, start)
  gain.gain.linearRampToValueAtTime(volume * (sound.volume / 5) ** 2, start + 0.004)
  gain.gain.exponentialRampToValueAtTime(0.0001, start + length)
  tone.connect(gain).connect(audio!.destination)
  tone.start(start)
  tone.stop(start + length)
}

// Each account has its own note, so you can hear which one you picked.
const scale = [523, 659, 784, 587, 880, 698]

export const play = {
  tick: (step: number) => note(620 + step * 90, 0, 0.028, 0.045),
  tap: () => note(1500, 0, 0.03, 0.025),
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
