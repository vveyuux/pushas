import type { Record } from './records'
/** A bead or a tile with light on it from above. Without a color it is only the light, to lay over any color. */
function paint(round: boolean, color?: string) {
  const size = 64
  const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size })
  const pen = canvas.getContext('2d')!
  const fill = (paint: string | CanvasGradient) => {
    pen.fillStyle = paint
    pen.beginPath()
    pen.roundRect(0, 0, size, size, round ? size / 2 : size * 0.21)
    pen.fill()
  }
  if (color) fill(color)
  const under = pen.createLinearGradient(0, size * 0.42, 0, size)
  under.addColorStop(0, 'rgb(0 0 0 / 0)')
  under.addColorStop(1, 'rgb(0 0 0 / 0.3)')
  fill(under)
  const over = round ? pen.createRadialGradient(size * 0.4, size * 0.24, 0, size * 0.4, size * 0.24, size * 0.44) : pen.createLinearGradient(0, 0, 0, size * 0.55)
  over.addColorStop(0, `rgb(255 255 255 / ${round ? 0.62 : 0.36})`)
  over.addColorStop(1, 'rgb(255 255 255 / 0)')
  fill(over)
  return canvas
}

// Painted once per color: one picture per dot is lighter than a shape with a gradient on it.
const painted = new Map<string, HTMLCanvasElement>()
function kept(round: boolean, color?: string) {
  const key = `${round} ${color}`
  let canvas = painted.get(key)
  if (!canvas) painted.set(key, (canvas = paint(round, color)))
  return canvas
}

export const bead = (color?: string) => kept(true, color)
export const tile = (color?: string) => kept(false, color)

/** Any CSS color as numbers, for what isn't CSS. */
const probe = Object.assign(document.createElement('canvas'), { width: 1, height: 1 }).getContext('2d', { willReadFrequently: true })!
export function rgb(color: string) {
  probe.fillStyle = color
  probe.fillRect(0, 0, 1, 1)
  return [...probe.getImageData(0, 0, 1, 1).data.slice(0, 3)] as [number, number, number]
}

/** A record as two pictures, the one under its label and the label, for where there is no page to draw it like Vinyl. */
export function press({ color, label }: Pick<Record, 'color' | 'label'>): [string, string] {
  const draw = (size: number, paint: (pen: CanvasRenderingContext2D) => void) => {
    const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size })
    const pen = canvas.getContext('2d')!
    paint(pen)
    return canvas.toDataURL().split(',')[1]
  }
  const circle = (pen: CanvasRenderingContext2D, at: number, r: number) => (pen.beginPath(), pen.arc(at, at, r, 0, 7))
  return [
    draw(112, (pen) => {
      pen.fillStyle = '#17171a'
      circle(pen, 56, 55)
      pen.fill()
      pen.strokeStyle = '#2b2b30'
      for (let r = 28; r < 54; r += 4) {
        circle(pen, 56, r)
        pen.stroke()
      }
      const light = pen.createConicGradient((-65 * Math.PI) / 180, 56, 56)
      for (const [at, alpha] of [[0, 0], [0.09, 0.34], [0.2, 0], [0.5, 0], [0.59, 0.27], [0.7, 0]]) light.addColorStop(at, `rgb(255 255 255 / ${alpha})`)
      pen.fillStyle = light
      circle(pen, 56, 55)
      pen.fill()
    }),
    draw(106, (pen) => {
      pen.fillStyle = color
      circle(pen, 53, 52)
      pen.fill()
      pen.scale(106 / 14, 106 / 14)
      pen.fillStyle = '#fff'
      pen.fill(new Path2D(label))
    }),
  ]
}

let ruler: CanvasRenderingContext2D
/** Cut in the middle until it is as wide as the menu of the menu bar has room for: names that look alike often differ at the end. */
export function fit(text: string, size = 13) {
  ruler ??= document.createElement('canvas').getContext('2d')!
  ruler.font = `${size}px -apple-system`
  const wide = (s: string) => ruler.measureText(s).width
  const signs = [...text]
  let keep = signs.length
  let short = text
  while (wide(short) > 164 && keep > 2) short = `${signs.slice(0, Math.ceil(--keep / 2)).join('')}…${signs.slice(-Math.floor(keep / 2)).join('')}`
  return short
}
