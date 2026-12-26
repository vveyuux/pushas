import { glyphs, lit } from './glyphs'

const arrow = [4, 14, 21, 4, 4]

/** `off` is the light on the lower edge of a small dot, which is a hole in the plate. */
export type Icon = { name: string; face: [string, string]; glow?: string; dot: string; tip: string; off: string; letter?: boolean }

const paper = { face: ['#fdfdfe', '#e2e2e6'], glow: 'rgb(240 150 110 / 0.42)', dot: '#1c1c1e', tip: '#e8743b', off: 'rgb(255 255 255 / 0.8)' } as const
const night = { face: ['#2c2c31', '#121214'], glow: 'rgb(232 116 59 / 0.34)', dot: '#f4f4f6', tip: '#f0834c', off: 'rgb(255 255 255 / 0.2)' } as const

export const icons: Icon[] = [
  { name: 'Paper', ...paper, face: [...paper.face] },
  { name: 'Night', ...night, face: [...night.face] },
  { name: 'Ember', face: ['#ff9a5c', '#d9501c'], dot: '#ffffff', tip: '#2a1006', off: 'rgb(255 255 255 / 0.4)' },
  { name: 'Ocean', face: ['#5b9bff', '#2348c9'], dot: '#ffffff', tip: '#ffd75e', off: 'rgb(255 255 255 / 0.38)' },
  { name: 'Mint', face: ['#6fe0b8', '#13896c'], dot: '#ffffff', tip: '#0b3a2f', off: 'rgb(255 255 255 / 0.42)' },
  { name: 'Grape', face: ['#b58cff', '#5a2bd0'], dot: '#ffffff', tip: '#ffc2e6', off: 'rgb(255 255 255 / 0.36)' },
  { name: 'Rose', face: ['#ff9cc6', '#d92c78'], dot: '#ffffff', tip: '#5c0b34', off: 'rgb(255 255 255 / 0.4)' },
  { name: 'Letter', ...paper, face: [...paper.face], letter: true },
  { name: 'Letter night', ...night, face: [...night.face], letter: true },
]

const parse = (color: string) =>
  color[0] === '#' ? [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16)).concat(1) : color.match(/[\d.]+/g)!.map(Number)

/** Always 35 dots, so any icon can turn into any other. The arrow has two rows fewer and hides its spare ones. */
export function iconDots(icon: Icon) {
  const rows = icon.letter ? glyphs.P : arrow
  const step = icon.letter ? 98 : 132
  return Array.from({ length: 35 }, (_, i) => {
    const column = i % 5
    const line = Math.floor(i / 5) - (icon.letter ? 0 : 1)
    const row = Math.min(rows.length - 1, Math.max(0, line))
    const on = lit(rows, row, column)
    const tip = icon.letter ? row === 6 && column === 0 : row === 0
    return {
      x: 512 + (column - 2) * step,
      y: 512 + (row - (rows.length - 1) / 2) * step,
      r: row === line ? step * (on ? 0.4 : 0.1) : 0,
      color: parse(on ? (tip ? icon.tip : icon.dot) : icon.off),
    }
  })
}

type Stop = [at: number, color: string]
function blend(gradient: CanvasGradient, stops: Stop[]) {
  for (const [at, color] of stops) gradient.addColorStop(at, color)
  return gradient
}

/** The plate behind the dots, on a 1024 grid, with the light from above on its edge. */
export function drawFace(pen: CanvasRenderingContext2D, icon: Icon) {
  const down = (...stops: Stop[]) => blend(pen.createLinearGradient(0, 100, 0, 924), stops)
  pen.beginPath()
  pen.roundRect(100, 100, 824, 824, 190)
  pen.fillStyle = down([0, icon.face[0]], [1, icon.face[1]])
  pen.fill()
  pen.save()
  pen.shadowColor = 'transparent' // the plate throws one, the light on it doesn't
  if (icon.glow) {
    pen.fillStyle = blend(pen.createRadialGradient(743, 760, 0, 743, 760, 577), [[0, icon.glow], [1, icon.glow.replace(/[\d.]+\)$/, '0)')]])
    pen.fill()
  }
  pen.fillStyle = down([0, 'rgb(255 255 255 / 0.28)'], [0.42, 'rgb(255 255 255 / 0)'], [0.7, 'rgb(0 0 0 / 0)'], [1, 'rgb(0 0 0 / 0.1)'])
  pen.fill()
  pen.beginPath()
  pen.roundRect(106, 106, 812, 812, 184)
  pen.lineWidth = 12
  pen.strokeStyle = down([0, 'rgb(255 255 255 / 0.85)'], [0.25, 'rgb(255 255 255 / 0.2)'], [0.6, 'rgb(0 0 0 / 0.04)'], [1, 'rgb(0 0 0 / 0.24)'])
  pen.stroke()
  pen.restore()
}

/** A small dot is a hole, a big one a bead. Between the two, one fades into the other. */
export function drawDot(pen: CanvasRenderingContext2D, dot: { x: number; y: number; r: number; color: number[] }) {
  const { x, y } = dot
  const r = Math.max(0, dot.r)
  const [red, green, blue, alpha] = dot.color
  const color = `rgb(${red} ${green} ${blue} / ${alpha})`
  const shown = pen.globalAlpha
  const up = Math.min(1, Math.max(0, (r - 16) / 16))
  const disc = (y: number, r: number, fill: string | CanvasGradient) => {
    pen.beginPath()
    pen.arc(x, y, r, 0, 7)
    pen.fillStyle = fill
    pen.fill()
  }
  if (up < 1) {
    pen.globalAlpha = shown * (1 - up)
    disc(y + r * 0.35, r * 1.15, color)
    disc(y, r * 1.15, 'rgb(0 0 0 / 0.42)')
  }
  if (up) {
    pen.globalAlpha = shown * up
    disc(y + r * 0.24, r * 1.32, blend(pen.createRadialGradient(x, y + r * 0.24, 0, x, y + r * 0.24, r * 1.32), [[0.6, 'rgb(0 0 0 / 0.4)'], [1, 'rgb(0 0 0 / 0)']]))
    disc(y, r, color)
    disc(y, r, blend(pen.createLinearGradient(0, y - r, 0, y + r), [[0.35, 'rgb(0 0 0 / 0)'], [1, 'rgb(0 0 0 / 0.3)']]))
    disc(y, r, blend(pen.createRadialGradient(x - r * 0.22, y - r * 0.5, 0, x - r * 0.22, y - r * 0.5, r * 0.9), [[0, 'rgb(255 255 255 / 0.62)'], [1, 'rgb(255 255 255 / 0)']]))
  }
  pen.globalAlpha = shown
}

/** Same shape as icon.svg, which is the Paper one. */
export function drawIcon(canvas: HTMLCanvasElement, icon: Icon, size: number) {
  canvas.width = canvas.height = size
  const pen = canvas.getContext('2d')!
  pen.scale(size / 1024, size / 1024)
  drawFace(pen, icon)
  for (const dot of iconDots(icon)) drawDot(pen, dot)
}
