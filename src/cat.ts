import { bead } from './gloss'
import { spell } from './glyphs'
import { clamp } from './fireworks'

// A black cat in beads, in parts, so every part can take its own steps on the grid.
const head = [
  '..o.......o..',
  '.ooo.....ooo.',
  '.opoo...oopo.',
  '.ooooooooooo.',
  'ooooooooooooo',
  'ooykyoooykyoo',
  'ooykyoooykyoo',
  'ooooownwooooo',
  '.ooowwwwwooo.',
  '..ooooooooo..',
]
const body = ['.ooooooo.', '.ooooooo.', '.oowwwoo.', '.oowwwoo.', '..ooooo..']

/** Its fur and the softer fur on its chest, mouth and paws, the eyes and what is black in them, ears, nose, collar and bell. In the dark it is a little lighter, or nobody would see it. */
export const skin = (dark: boolean): Record<string, string> => ({ o: dark ? '#33333c' : '#232329', w: dark ? '#5d5d6b' : '#484852', y: '#ffcf33', k: '#0b0b0d', l: '#fffbe6', p: '#a4566a', n: '#ff8fa3', r: '#e5313d', g: '#ffc42e' })

type Step = { head: [number, number]; body: [number, number]; left: 'up' | 'side' | 'down'; right: 'up' | 'side' | 'down'; kick: -1 | 0 | 1; tail: 0 | 1 | 2; happy: boolean; air: number }

const arms = {
  up: [[-1, 1], [-2, 1], [-3, 0], [-4, -1], [-5, -2]],
  side: [[-1, 1], [-2, 1], [-3, 1], [-4, 1], [-5, 0]],
  down: [[-1, 1], [-1, 2], [-2, 2], [-2, 3], [-2, 4]],
}
const tails = [
  [[9, 4], [10, 4], [11, 3], [11, 2], [11, 1]],
  [[9, 4], [10, 3], [10, 2], [11, 1], [12, 1]],
  [[9, 4], [10, 4], [11, 4], [12, 3], [12, 2]],
]

/** Every bead of the cat for one step, always in the same order. The feet stand on row 0. */
export function pose(step: Step, dark: boolean) {
  const colors = skin(dark)
  const dots: { x: number; y: number; color: string; size: number }[] = []
  const add = (x: number, y: number, key: string, size = 1) => dots.push({ x, y, color: colors[key], size })
  const [bx, by] = step.body
  const at = -7 + by - step.air
  tails[step.tail].forEach(([x, y]) => add(x - 4 + bx, y + at, 'o'))
  body.forEach((row, y) => [...row].forEach((key, x) => key !== '.' && add(x - 4 + bx, y + at, key)))
  for (const side of [-1, 1]) {
    const kick = step.kick === side
    for (const [x, y, key] of [[2, 0, 'o'], [3, 0, 'o'], [2, 1, 'w'], [3, 1, 'w']] as const) {
      add(side * (x + (kick ? 1 : 0)), y - 2 - step.air - (kick ? 1 : 0), key)
    }
  }
  const [hx, hy] = step.head
  head.forEach((row, y) =>
    [...row].forEach((key, x) => {
      if (key === '.') return
      // Arches when it smiles.
      const eye = (y === 5 || y === 6) && (x < 5 || x > 7)
      const smile = (y === 5 ? '...y.....y...' : '..y.y...y.y..')[x] === 'y'
      add(x - 6 + hx, y + at - 9 + hy, !eye ? key : step.happy ? (smile ? 'y' : 'o') : key)
    }),
  )
  for (const x of [2, 8]) add(x - 6.2 + hx, at - 4.2 + hy, 'l', step.happy ? 0 : 0.45) // a light in each eye
  for (const side of [-1, 1]) {
    const arm = arms[side < 0 ? step.left : step.right]
    arm.forEach(([x, y], i) => add(side * (3 - x) + bx, y + at, i === 4 ? 'w' : 'o'))
  }
  // The collar goes with the head. The bell hangs on it, so it stays behind a little and swings.
  for (let x = -3; x <= 3; x++) add(x + hx, at + hy + 1, 'r')
  const swing = hx - (hx - bx) * 0.6 - (step.tail - 1) * 0.35
  add(swing, at + hy + 2.1, 'g', 1.75)
  add(swing, at + hy + 2.55, 'k', 0.4)
  return dots
}

const S = (head: [number, number], body: [number, number], left: Step['left'], right: Step['right'], kick: Step['kick'], tail: Step['tail'], happy = false, air = 0): Step => ({ head, body, left, right, kick, tail, happy, air })

// Two steps to a beat, four bars.
export const dance: Step[] = [
  S([-1, 1], [0, 0], 'up', 'down', 0, 0), S([0, 0], [0, 0], 'side', 'side', 0, 1), S([1, 1], [0, 0], 'down', 'up', 0, 2), S([0, 0], [0, 0], 'side', 'side', 0, 1),
  S([-1, 1], [0, 0], 'up', 'down', 0, 0), S([0, 0], [0, 0], 'side', 'side', 0, 1), S([1, 1], [0, 0], 'down', 'up', 0, 2), S([0, 0], [0, 0], 'side', 'side', 0, 1),
  S([-1, 0], [-1, 0], 'side', 'up', -1, 0), S([0, 1], [0, 0], 'down', 'down', 0, 1), S([1, 0], [1, 0], 'up', 'side', 1, 2), S([0, 1], [0, 0], 'down', 'down', 0, 1),
  S([-1, 0], [-1, 0], 'side', 'up', -1, 0), S([0, 1], [0, 0], 'down', 'down', 0, 1), S([1, 0], [1, 0], 'up', 'side', 1, 2), S([0, 1], [0, 0], 'down', 'down', 0, 1),
  S([0, 1], [0, 0], 'up', 'up', 0, 0, true), S([0, 0], [0, 0], 'side', 'side', 0, 1, true), S([0, 1], [0, 0], 'up', 'up', 0, 2, true), S([0, 0], [0, 0], 'side', 'side', 0, 1, true),
  S([0, 1], [0, 0], 'up', 'up', 0, 0, true), S([0, 0], [0, 0], 'side', 'side', 0, 1, true), S([0, 1], [0, 0], 'up', 'up', 0, 2, true), S([0, 0], [0, 0], 'side', 'side', 0, 1, true),
  S([0, 1], [0, 0], 'down', 'down', 0, 1), S([0, 1], [0, 0], 'down', 'down', 0, 1), S([0, 0], [0, 0], 'up', 'up', 0, 0, true, 3), S([0, 0], [0, 0], 'up', 'up', 0, 2, true, 3),
  S([0, 1], [0, 0], 'side', 'side', 0, 1, true), S([0, 0], [0, 0], 'side', 'side', 0, 1), S([-1, 0], [0, 0], 'up', 'down', 0, 0), S([1, 0], [0, 0], 'down', 'up', 0, 2),
]
export const rest = S([0, 0], [0, 0], 'up', 'up', 0, 1, true)

type Goal = { x: number; y: number; r: number; color: string }
type Start = { x: number; y: number; vx?: number; vy?: number; r?: number }
type Dot = Goal & { vx: number; vy: number; tx: number; ty: number; goal: number; pull: number }

/** Beads on springs, each on its way to a place. */
export class Beads {
  dots: Dot[] = []

  aim(goals: Goal[], pull = 420, from?: (i: number) => Start) {
    goals.forEach((goal, i) => {
      this.dots[i] ??= { vx: 0, vy: 0, r: 0, ...(from?.(i) ?? { x: goal.x, y: goal.y }), tx: 0, ty: 0, goal: 0, color: goal.color, pull }
      Object.assign(this.dots[i], { tx: goal.x, ty: goal.y, goal: goal.r, color: goal.color, pull })
    })
  }

  fall() {
    for (const dot of this.dots) Object.assign(dot, { vx: (Math.random() - 0.5) * 260, vy: -Math.random() * 320, pull: 0 })
  }

  still() {
    for (const dot of this.dots) Object.assign(dot, { x: dot.tx, y: dot.ty, r: dot.goal, vx: 0, vy: 0 })
  }

  draw(pen: CanvasRenderingContext2D, dt: number) {
    for (const dot of this.dots) {
      if (dot.pull) {
        const drag = 2 * Math.sqrt(dot.pull) * 0.62
        dot.vx += ((dot.tx - dot.x) * dot.pull - dot.vx * drag) * dt
        dot.vy += ((dot.ty - dot.y) * dot.pull - dot.vy * drag) * dt
      } else dot.vy += 2600 * dt
      dot.x += dot.vx * dt
      dot.y += dot.vy * dt
      dot.r += (dot.goal - dot.r) * clamp(dt / 0.09)
      if (dot.r > 0.2) pen.drawImage(bead(dot.color), dot.x - dot.r, dot.y - dot.r, dot.r * 2, dot.r * 2)
    }
  }
}

/** A word in `count` beads. Sorted by column, like the opening screen, so one word turns into the next without its beads crossing. */
export function word(text: string, count: number, middle: number, top: number, step: number, color: (column: number) => string, size = 0.42): Goal[] {
  const { dots, width } = spell(text)
  const left = middle - (width * step) / 2
  dots.sort((a, b) => a.column - b.column || a.row - b.row)
  return Array.from({ length: count }, (_, i) => {
    const { column, row } = dots[Math.floor((i * dots.length) / count)]
    return { x: left + (column + 0.5) * step, y: top + (row + 0.5) * step, r: step * size, color: color(column) }
  })
}
