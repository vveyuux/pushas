// Account colors are a hue and a tone from 1 (light) to 11 (deep). OKLCH keeps every hue equally bright.

/** Accounts have no orange: beside them it means "look at this". */
export const hues = [264, 160, 350, 300, 215, 92, 125]
export const tagHues = hues.toSpliced(5, 0, 52)
export const TONES = 11

// Yellow and orange turn brown at the brightness that suits the others.
const lightest = (hue: number) => (hue === 92 ? 0.95 : hue === 52 ? 0.93 : 0.84)

/** How far a knob is turned at this tone, in degrees from the top. */
export const turned = (tone: number) => (tone - (TONES + 1) / 2) * 22.5

export const paint = (hue: number, tone: number) =>
  `oklch(${(lightest(hue) - (tone - 1) * 0.045).toFixed(3)} ${(0.19 - Math.abs(tone - 6) * 0.012).toFixed(3)} ${hue})`

const near = (a: number, b: number) => Math.abs(((a - b + 540) % 360) - 180) < 12

/** Also reads the hex colors that earlier versions saved. */
export function read(color: string) {
  const saved = color.match(/^oklch\(([\d.]+) [\d.]+ ([\d.]+)\)$/)
  let [light, hue] = saved ? [+saved[1], +saved[2]] : fromHex(color)
  hue = tagHues.find((h) => near(h, hue)) ?? Math.round(hue)
  return { hue, tone: Math.min(TONES, Math.max(1, Math.round((lightest(hue) - light) / 0.045) + 1)) }
}

function fromHex(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
  })
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  const x = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s
  const y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360]
}

/** For the next tag: a color none of the others has, or the one that the fewest have. */
export function fresh(colors: string[]) {
  const used = colors.map((color) => read(color).hue)
  const times = (hue: number) => used.filter((it) => it === hue).length
  return paint([...tagHues].sort((a, b) => times(a) - times(b))[0], 6)
}
