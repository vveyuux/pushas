import { bead } from './gloss'
import { play } from './sound.svelte'

export const blue = 'oklch(0.615 0.19 264)'
export const green = 'oklch(0.63 0.14 160)'
export const violet = 'oklch(0.6 0.19 300)'
export const pink = 'oklch(0.66 0.19 350)'
export const gold = 'oklch(0.82 0.16 92)'
export const ember = '#f0803f'
export const party = [blue, green, violet, pink, gold, ember]

/** Runs until the returned function is called. Time only moves while the page is seen. */
export function loop(draw: (t: number, dt: number) => void) {
  let frame = 0
  let last = performance.now()
  let t = 0
  const step = (now: number) => {
    const dt = Math.min(32, Math.max(0, now - last)) / 1000
    last = now
    t += dt
    draw(t, dt)
    frame = requestAnimationFrame(step)
  }
  frame = requestAnimationFrame(step)
  return () => cancelAnimationFrame(frame)
}

export function sized(canvas: HTMLCanvasElement) {
  const { clientWidth: w, clientHeight: h } = canvas
  const scale = Math.max(1, devicePixelRatio)
  if (canvas.width !== Math.round(w * scale)) canvas.width = Math.round(w * scale)
  if (canvas.height !== Math.round(h * scale)) canvas.height = Math.round(h * scale)
  const pen = canvas.getContext('2d')!
  pen.setTransform(scale, 0, 0, scale, 0, 0)
  pen.clearRect(0, 0, w, h)
  return { pen, w, h }
}

/** Webviews keep every sound back until the first click or key, and then play them all at once. */
export const heard = () => !!navigator.userActivation?.hasBeenActive

export const clamp = (n: number, a = 0, b = 1) => Math.min(b, Math.max(a, n))
const lerp = (a: number, b: number, k: number) => a + (b - a) * k
const smooth = (n: number) => { const k = clamp(n); return k * k * (3 - 2 * k) }

type Shape = 'ring' | 'heart' | 'arrow' | 'star'
const around = (n: number, r: number, turn = 0) => Array.from({ length: n }, (_, i) => { const a = (i / n) * Math.PI * 2 + turn; return [Math.cos(a) * r, Math.sin(a) * r] })
const shapes: { [key in Shape]: () => number[][] } = {
  ring: () => [...around(22, 1, Math.random()), ...around(13, 0.62, Math.random()), ...around(6, 0.28)],
  heart: () => Array.from({ length: 28 }, (_, i) => { const a = (i / 28) * Math.PI * 2; return [Math.sin(a) ** 3, -(13 * Math.cos(a) - 5 * Math.cos(2 * a) - 2 * Math.cos(3 * a) - Math.cos(4 * a)) / 16] }),
  // The arrow of the app's icon.
  arrow: () => [[0, -1], [0, -0.66], [0, -0.33], [0, 0], [0, 0.33], [0, 0.66], [0, 1], [-0.3, -0.7], [0.3, -0.7], [-0.6, -0.4], [0.6, -0.4], [-0.9, -0.1], [0.9, -0.1]],
  star: () => Array.from({ length: 30 }, (_, i) => { const part = (i % 6) / 6; const k = Math.floor(i / 6); const at = (n: number, r: number) => [Math.sin((n * Math.PI) / 5) * r, -Math.cos((n * Math.PI) / 5) * r]; const [a, b] = part < 0.5 ? [at(k * 2, 1), at(k * 2 + 1, 0.42)] : [at(k * 2 + 1, 0.42), at(k * 2 + 2, 1)]; const p = (part % 0.5) * 2; return [lerp(a[0], b[0], p), lerp(a[1], b[1], p)] }),
}

type Shell = { x: number; y: number; from: [number, number]; at: number; shape: Shape; colors: string[]; size: number; gone?: boolean }
type Spark = { x: number; y: number; ox: number; oy: number; r: number; color: string; born: number; life: number }

/** Beads instead of sparks: a shell climbs, opens into a shape, and its beads fall and shrink away. */
export class Fireworks {
  shells: Shell[] = []
  sparks: Spark[] = []
  bursts: { x: number; y: number; at: number }[] = []
  count = 0
  climb = 0.68

  launch(shell: Omit<Shell, 'from'> & { from?: [number, number] }, h: number) {
    this.shells.push({ from: [shell.x + (Math.random() - 0.5) * 120, h + 20], ...shell })
  }

  burst(t: number, { x, y, shape, colors, size }: Pick<Shell, 'x' | 'y' | 'shape' | 'colors' | 'size'>) {
    this.bursts.push({ x, y, at: t })
    const points = shapes[shape]()
    points.forEach(([ox, oy], i) => {
      const inner = shape === 'ring' ? (i < 22 ? 0 : i < 35 ? 1 : 2) : 0
      const loose = shape === 'ring' ? 0.92 + Math.random() * 0.16 : 1
      this.sparks.push({ x, y, ox: ox * size * loose, oy: oy * size * loose, r: (shape === 'ring' ? 5.6 - inner * 0.7 : 6.4) * (size / 120) ** 0.5, color: colors[inner % colors.length], born: t, life: 1.5 + Math.random() * 0.55 })
    })
    if (heard()) play.tick((this.count++ % 7) + 1)
  }

  draw(pen: CanvasRenderingContext2D, t: number) {
    for (const shell of this.shells) {
      const k = (t - shell.at) / this.climb
      if (k < 0 || shell.gone) continue
      if (k >= 1) {
        shell.gone = true
        this.burst(t, shell)
        continue
      }
      for (let i = 0; i < 9; i++) {
        const p = clamp(k - i * 0.035)
        const up = 1 - (1 - p) ** 2.2
        const r = 5 * (1 - i / 9)
        const x = lerp(shell.from[0], shell.x, up)
        const y = lerp(shell.from[1], shell.y, up)
        pen.globalAlpha = 1 - i / 10
        pen.drawImage(bead(shell.colors[0]), x - r, y - r, r * 2, r * 2)
      }
    }
    pen.globalAlpha = 1
    this.shells = this.shells.filter((s) => !s.gone)
    this.sparks = this.sparks.filter((s) => t - s.born < s.life)
    for (const s of this.sparks) {
      const age = t - s.born
      const k = 1 - Math.exp(-4.4 * age)
      const r = s.r * (0.45 + 0.55 * clamp(age * 9)) * (1 - smooth((age / s.life - 0.45) / 0.55))
      const x = s.x + s.ox * k
      const y = s.y + s.oy * k + 44 * age * age
      if (r > 0.2) pen.drawImage(bead(s.color), x - r, y - r, r * 2, r * 2)
    }
  }

  /** The dots of the desk swell where a wave from a burst passes. */
  ripple(pen: CanvasRenderingContext2D, t: number, w: number, h: number, color: string) {
    this.bursts = this.bursts.filter((b) => t - b.at < 1)
    if (!this.bursts.length) return
    pen.fillStyle = color
    for (let x = 11; x < w; x += 22) for (let y = 11; y < h; y += 22) {
      let up = 0
      for (const b of this.bursts) {
        const k = t - b.at
        const far = Math.hypot(x - b.x, y - b.y) - k * 460
        if (Math.abs(far) < 90) up = Math.max(up, Math.exp(-((far / 34) ** 2)) * (1 - k))
      }
      if (up < 0.03) continue
      pen.globalAlpha = up * 0.5
      pen.beginPath()
      pen.arc(x, y, 1.1 + up * 3.2, 0, 7)
      pen.fill()
    }
    pen.globalAlpha = 1
  }
}
