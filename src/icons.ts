import { glyphs, lit } from './glyphs'

const arrow = [4, 14, 21, 4, 4]

export type Icon = { name: string; face: [string, string]; glow?: string; dot: string; tip: string; off: string; letter?: boolean }

const paper = { face: ['#fdfdfe', '#e2e2e6'], glow: 'rgb(240 150 110 / 0.42)', dot: '#1c1c1e', tip: '#e8743b', off: '#b9b9c0' } as const
const night = { face: ['#2c2c31', '#121214'], glow: 'rgb(232 116 59 / 0.34)', dot: '#f4f4f6', tip: '#f0834c', off: '#55555d' } as const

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

/** The rounded square behind the dots, on a 1024 grid. */
export function drawFace(pen: CanvasRenderingContext2D, icon: Icon) {
  const shine = pen.createLinearGradient(0, 100, 0, 924)
  shine.addColorStop(0, icon.face[0])
  shine.addColorStop(1, icon.face[1])
  pen.beginPath()
  pen.roundRect(100, 100, 824, 824, 190)
  pen.fillStyle = shine
  pen.fill()
  if (!icon.glow) return
  const glow = pen.createRadialGradient(743, 760, 0, 743, 760, 577)
  glow.addColorStop(0, icon.glow)
  glow.addColorStop(1, icon.glow.replace(/[\d.]+\)$/, '0)'))
  pen.fillStyle = glow
  pen.fill()
}

export function drawDot(pen: CanvasRenderingContext2D, dot: { x: number; y: number; r: number; color: number[] }) {
  const [r, g, b, a] = dot.color
  pen.beginPath()
  pen.arc(dot.x, dot.y, Math.max(0, dot.r), 0, 7)
  pen.fillStyle = `rgb(${r} ${g} ${b} / ${a})`
  pen.fill()
}

/** Same shape as icon.svg, which is the Paper one. */
export function drawIcon(canvas: HTMLCanvasElement, icon: Icon, size: number) {
  canvas.width = canvas.height = size
  const pen = canvas.getContext('2d')!
  pen.scale(size / 1024, size / 1024)
  drawFace(pen, icon)
  for (const dot of iconDots(icon)) drawDot(pen, dot)
}
