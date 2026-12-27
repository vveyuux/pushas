import { changes } from './changes'
import { bead, tile } from './gloss'
import { spell } from './glyphs'
import { commitCount, t } from './i18n.svelte'
import { records } from './records'

/** Made up. Your own accounts would be in every screenshot and shared screen of How it works. */
export const cast = {
  first: { label: 'Work', color: '#3d6df2', email: 'you@work.example', user: 'you-at-work', host: 'github.com', key: 'id_work' },
  second: { label: 'Personal', color: '#1fa37a', email: 'you@home.example', user: 'you', host: 'github.com', key: 'id_personal' },
  repos: ['shop', 'recipes', 'icons'],
}
const { first, second, repos } = cast
type Pen = CanvasRenderingContext2D
/** `lasts` seconds until nothing moves. Drawn from the time alone, so any moment can be drawn on its own. */
type Scene = { lasts: number; draw: (pen: Pen, time: number, w: number, h: number) => void }

const [INK, QUIET, OFF, ORANGE, NONE, PANEL] = ['#f1f1f3', '#a5a5ad', 'rgb(255 255 255 / 0.16)', '#f0834c', '#74747e', 'rgb(255 255 255 / 0.06)']
const WHOLE = Math.PI * 2

const part = (time: number, at: number, lasts: number) => Math.min(1, Math.max(0, (time - at) / lasts))
const out = (time: number, at: number, lasts = 0.4) => 1 - (1 - part(time, at, lasts)) ** 4
const glide = (time: number, at: number, lasts: number) => {
  const p = part(time, at, lasts)
  return p < 0.5 ? 4 * p ** 3 : 1 - (2 - 2 * p) ** 3 / 2
}

/** How far above its place something is that falls, with the small bounce of the chart. */
function fall(time: number, at: number, from: number) {
  const down = part(time, at, 0.36)
  if (down < 1) return from * (1 - down ** 2)
  const up = part(time, at + 0.36, 0.2)
  return from * 0.3 * up * (1 - up)
}

/** Turning over to another color, as in the chart. */
function flip(time: number, at: number, from: string, to: string) {
  const over = part(time, at, 0.46) * 2 - 1
  const size = over <= -1 || over >= 1 ? 1 : over < 0 ? 1 - (1 + over) ** 2 : 1 + 2.2 * (over - 1) ** 3 + 1.2 * (over - 1) ** 2
  return { color: over < 0 ? from : to, size: Math.max(0, size), hop: Math.cos((over * Math.PI) / 2) }
}

function dot(pen: Pen, x: number, y: number, r: number, color: string, alpha = 1) {
  pen.globalAlpha = alpha
  pen.drawImage(bead(color), x - r, y - r, r * 2, r * 2)
  pen.globalAlpha = 1
}

function unlit(pen: Pen, x: number, y: number) {
  pen.fillStyle = OFF
  pen.beginPath()
  pen.arc(x, y, 1.3, 0, WHOLE)
  pen.fill()
}

/** Too long is cut off with dots. */
function write(pen: Pen, text: string, x: number, y: number, { color = INK, size = 14, weight = 600, align = 'left', alpha = 1, max = 200, mono = false } = {}) {
  if (!alpha) return
  pen.font = `${weight} ${size}px ${mono ? "ui-monospace, 'Cascadia Code', Menlo, monospace" : 'Anuphan, system-ui, sans-serif'}`
  pen.textBaseline = 'middle'
  pen.fillStyle = color
  pen.globalAlpha = alpha
  let short = text
  while (pen.measureText(short).width > max && short.length > 1) short = `${short.slice(0, short.endsWith('…') ? -2 : -1)}…`
  pen.fillText(short, align === 'center' ? x - pen.measureText(short).width / 2 : x, y) // WebKit puts Thai off center by itself
  pen.globalAlpha = 1
}

function box(pen: Pen, x: number, y: number, w: number, h: number, r: number, fill: string) {
  pen.fillStyle = fill
  pen.beginPath()
  pen.roundRect(x, y, w, h, r)
  pen.fill()
}

/** The account of a repo, orange until you choose one. */
function tag(pen: Pen, who: typeof first, x: number, y: number, time: number, at: number, max: number, alpha = 1) {
  const spot = flip(time, at, ORANGE, who.color)
  const chosen = out(time, at + 0.2, 0.3)
  dot(pen, x + 6, y - spot.hop * 3, 5.5 * spot.size, spot.color, alpha)
  write(pen, t('Choose account'), x + 19, y - chosen * 5, { size: 13, weight: 500, color: QUIET, alpha: alpha * (1 - chosen), max: max - 19 })
  write(pen, who.label, x + 19, y + 5 - chosen * 5, { size: 13, weight: 500, color: QUIET, alpha: alpha * chosen, max: max - 19 })
}

/** A key goes down, and then says what it did. */
function key(pen: Pen, text: string, done: string, x: number, y: number, time: number, at: number) {
  const press = part(time, at, 0.12) - part(time, at + 0.2, 0.2)
  const gone = out(time, at + 0.5, 0.25)
  pen.font = '600 13px Anuphan, system-ui, sans-serif'
  const wide = pen.measureText(text).width + 28
  pen.save()
  pen.translate(x, y)
  pen.scale(1 - press * 0.06, 1 - press * 0.06)
  pen.globalAlpha = 1 - gone
  box(pen, -wide / 2, -14, wide, 28, 14, press > 0.5 ? '#cfcfd4' : INK)
  write(pen, text, 0, 1, { size: 13, color: '#1c1c1e', align: 'center', alpha: 1 - gone, max: 240 })
  pen.restore()
  const said = out(time, at + 1.1)
  write(pen, done, x, y + 5 - 5 * said, { size: 13, align: 'center', alpha: said, max: 240 })
}

/** What the colors mean, in the middle. Each comes in at its own time. */
function legend(pen: Pen, names: [string, string, number][], w: number, y: number, time: number) {
  pen.font = '500 13px Anuphan, system-ui, sans-serif'
  const widths = names.map(([name]) => Math.min(130, pen.measureText(name).width) + 32)
  let from = (w - widths.reduce((a, b) => a + b, 0) + 16) / 2
  for (const [i, [name, color, at]] of names.entries()) {
    const alpha = out(time, at)
    dot(pen, from + 5, y, 4.5, color, alpha)
    write(pen, name, from + 16, y, { size: 13, weight: 500, alpha, max: 130 })
    from += widths[i]
  }
}

/** You choose an account, and the commits that follow have its color. */
const start: Scene = {
  lasts: 4.4,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 40, 470)
    const left = (w - wide) / 2
    const names = Math.min(180, wide * 0.44)
    const columns = Math.floor((wide - names) / 19)
    for (const [row, who] of [first, second].entries()) {
      const y = h / 2 + (row ? 40 : -40)
      const at = 0.7 + row * 0.9
      write(pen, repos[row], left, y - 12, { max: names - 16 })
      tag(pen, who, left, y + 12, time, at, names - 13)
      for (let column = 0; column < columns; column++) {
        const x = left + wide - (columns - column - 0.5) * 19
        for (let up = 0; up < 2; up++) {
          const falls = at + 0.6 + column * 0.13 + up * 0.09
          const place = y + 10 - up * 19
          unlit(pen, x, place)
          if ((up && (column * 7 + row * 3) % 5 > 1) || time < falls) continue
          dot(pen, x, place - fall(time, falls, 34), 7, who.color, part(time, falls, 0.12))
        }
      }
    }
  },
}

/** The back of a folder with its tab. */
function back(pen: Pen, x: number, y: number, w: number, h: number, color: string) {
  pen.save()
  pen.translate(x, y - 11)
  pen.globalAlpha *= 0.3
  pen.fillStyle = color
  pen.fill(new Path2D(`M0 13Q0 0 13 0H50C60 0 62 11 72 11H${w - 13}Q${w} 11 ${w} 24V${h - 2}Q${w} ${h + 11} ${w - 13} ${h + 11}H13Q0 ${h + 11} 0 ${h - 2}Z`))
  pen.restore()
}

/** A new repo falls in a folder and takes its color. */
const auto: Scene = {
  lasts: 4.4,
  draw(pen, time, w, h) {
    const wide = Math.min(210, (w - 48) / 2)
    const tall = 116
    const top = (h - tall) / 2 + 8
    const slots = Math.min(6, Math.floor((wide - 22) / 26))
    for (const [n, who] of [first, second].entries()) {
      const x = w / 2 + (n ? 9 : -9 - wide)
      back(pen, x, top, wide, tall, who.color)
      for (let slot = 0; slot < slots; slot++) {
        const [mx, my] = [x + 24 + slot * 26, top + 32]
        unlit(pen, mx, my)
        const at = 0.5 + n * 0.75 + (slot - 2) * 1.3
        if (slot > 3 || (slot > 1 && time < at)) continue
        const turn = slot < 2 ? flip(1, 0, who.color, who.color) : flip(time, at + 0.6, NONE, who.color)
        const r = 10 * turn.size
        pen.globalAlpha = slot < 2 ? 1 : part(time, at, 0.12)
        pen.drawImage(tile(turn.color), mx - r, my - (slot < 2 ? 0 : fall(time, at, 96)) - turn.hop * (slot < 2 ? 0 : 5) - r, r * 2, r * 2)
        pen.globalAlpha = 1
      }
      pen.globalAlpha = 0.42
      box(pen, x, top + 56, wide, tall - 56, 13, who.color)
      pen.globalAlpha = 1
      write(pen, n ? '~/personal' : '~/work', x + 14, top + 77, { max: wide - 28 })
      write(pen, who.label, x + 14, top + 97, { size: 13, weight: 500, color: INK, alpha: 0.72, max: wide - 28 })
    }
  },
}

/** Days fill up with commits, and one of them is orange. */
const orange: Scene = {
  lasts: 4.6,
  draw(pen, time, w, h) {
    const pitch = 22
    const columns = Math.min(17, Math.floor((w - 32) / pitch))
    const left = (w - columns * pitch) / 2
    const base = h - 48
    const odd = Math.floor(columns * 0.66)
    const spot = (column: number, row: number) => [left + (column + 0.5) * pitch, base - (row + 0.5) * pitch] as const
    const tall = (column: number) => (column === odd ? 2 : [2, 1, 3, 0, 2, 4, 1, 0, 3, 2, 1, 4, 2, 0, 3, 1, 2][column])
    const last = 0.7 + columns * 0.13
    for (let column = 0; column < columns; column++) {
      for (let row = 0; row < 6; row++) {
        const [x, y] = spot(column, row)
        unlit(pen, x, y)
        const at = 0.3 + column * 0.13 + row * 0.08
        if (row < tall(column) && time > at) dot(pen, x, y - fall(time, at, y + 12), 7.6, row && (column + row) % 3 === 0 ? second.color : row > 2 ? second.color : first.color)
      }
    }
    const [x, y] = spot(odd, 2)
    if (time > last) dot(pen, x, y - fall(time, last, y + 12), 7.6, ORANGE)
    for (const wave of [0, 0.5]) {
      const p = part(time, last + 0.36 + wave, 1)
      if (!p || p === 1) continue
      pen.strokeStyle = ORANGE
      pen.lineWidth = 2
      pen.globalAlpha = (1 - p) ** 2
      pen.beginPath()
      pen.arc(x, y, 8 + 18 * out(p, 0, 1), 0, WHOLE)
      pen.stroke()
      pen.globalAlpha = 1
    }
    legend(pen, [[first.label, first.color, 0.3], [second.label, second.color, 0.7], [t('Wrong account'), ORANGE, last + 0.36]], w, h - 24, time)
  },
}

/** The ones you haven't pushed turn over. The one you pushed stays orange. */
const fix: Scene = {
  lasts: 3.4,
  draw(pen, time, w, h) {
    const pitch = Math.min(60, (w - 24) / 7)
    const [left, y] = [w / 2 - pitch * 3, h / 2 + 2]
    pen.strokeStyle = OFF
    pen.lineWidth = 3
    pen.beginPath()
    pen.moveTo(left, y)
    pen.lineTo(left + pitch * 6, y)
    pen.stroke()
    const edge = left + pitch * 2.5
    for (let dy = -34; dy <= 58; dy += 9) unlit(pen, edge, y + dy)
    for (let n = 0; n < 7; n++) {
      const wrong = n === 1 || n === 4 || n === 6
      const turn = flip(time, wrong && n > 2 ? 1.45 + (n - 3) * 0.12 : 99, ORANGE, first.color)
      dot(pen, left + n * pitch, y - turn.hop * 9, 12 * turn.size, wrong ? turn.color : first.color)
    }
    write(pen, t('Already pushed'), left + pitch, y + 44, { size: 13, weight: 500, color: QUIET, align: 'center', max: pitch * 3 - 14 })
    write(pen, t('Not pushed yet'), left + pitch * 4.5, y + 44, { size: 13, weight: 500, color: QUIET, align: 'center', max: pitch * 4 - 14 })
    key(pen, t('Fix {commits}', { commits: commitCount(2) }), t('Fixed {commits}', { commits: commitCount(2) }), left + pitch * 4.5, y - 52, time, 1)
  },
}

/** A branch leaves, and comes back together. */
const graph: Scene = {
  lasts: 4,
  draw(pen, time, w, h) {
    const pitch = Math.min(64, (w - 56) / 7)
    const [left, low, high] = [w / 2 - pitch * 3.5, h / 2 + 24, h / 2 - 30]
    const head = left + 7 * pitch * part(time, 0.3, 3)
    const at = (column: number) => 0.3 + (column / 7) * 3
    const x = (column: number) => left + column * pitch
    pen.save()
    pen.beginPath()
    pen.rect(0, 0, head, h)
    pen.clip()
    pen.lineWidth = 3
    pen.strokeStyle = second.color
    pen.beginPath()
    pen.moveTo(x(1), low)
    pen.bezierCurveTo(x(1.55), low, x(1.45), high, x(2), high)
    pen.lineTo(x(5), high)
    pen.bezierCurveTo(x(5.55), high, x(5.45), low, x(6), low)
    pen.stroke()
    pen.strokeStyle = first.color
    pen.beginPath()
    pen.moveTo(x(0), low)
    pen.lineTo(x(7), low)
    pen.stroke()
    pen.restore()
    const pop = (column: number) => (time < at(column) ? 0 : 0.6 + 0.4 * out(time, at(column), 0.3) + 0.25 * Math.sin(part(time, at(column), 0.3) * Math.PI))
    for (const column of [0, 1, 4, 7]) dot(pen, x(column), low, 9 * pop(column), first.color)
    for (const column of [2, 3.5, 5]) dot(pen, x(column), high, 9 * pop(column), second.color)
    dot(pen, x(6), low, 5 * pop(6), first.color)
    // A teammate's is a ring.
    pen.fillStyle = '#17171a'
    pen.strokeStyle = first.color
    pen.lineWidth = 3
    pen.beginPath()
    pen.arc(x(2.5), low, 6.5 * pop(2.5), 0, WHOLE)
    if (pop(2.5)) (pen.fill(), pen.stroke())
    const note = (text: string, column: number, y: number, max: number) =>
      write(pen, text, x(column), y, { size: 13, weight: 500, color: QUIET, align: 'center', alpha: out(time, at(column) + 0.1), max })
    note('main', 0, low + 27, 60)
    note('feature', 3.5, high - 25, 100)
    note(t("A teammate's commit"), 2.5, low + 27, pitch * 3.6)
  },
}

/** The email goes on the commit, the key opens the way. */
const email: Scene = {
  lasts: 4,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 32, 480)
    const card = wide * 0.38
    const [left, y, gate] = [(w - wide) / 2, h / 2 - 14, w / 2]
    const open = out(time, 2.05, 0.35)
    const over = glide(time, 2.35, 0.8)
    // Where it goes.
    box(pen, left + wide - card, y - 34, card, 68, 13, 'rgb(255 255 255 / 0.05)')
    write(pen, first.host, left + wide - card / 2, y - 50, { size: 13, weight: 500, color: QUIET, align: 'center', max: card })
    // The gate goes up when the key turns.
    for (let i = -2; i <= 2; i++) {
      const side = i < 0 ? -1 : 1
      const dy = i * 15 + side * open * (i ? 22 : 0)
      dot(pen, gate, y + dy, 4.5, open > 0.5 ? first.color : NONE, i * i === 1 ? 1 : 1 - open)
    }
    const x = left + (wide - card) * over
    box(pen, x, y - 34, card, 68, 13, '#3a3a40')
    write(pen, t('Your commit'), x + 14, y - 12, { size: 13, weight: 500, color: QUIET, max: card - 28 })
    const on = out(time, 0.6, 0.5)
    box(pen, x + 14, y + 5, card - 28, 14, 7, `rgb(255 255 255 / ${0.1 * (1 - on)})`)
    write(pen, first.email, x + 14, y + 12 + (1 - on) * 46, { alpha: on, size: 13, max: card - 28 })
    // The key comes up, turns and stays lit.
    const come = out(time, 1.35, 0.5)
    pen.save()
    pen.translate(gate, y + 62 + (1 - come) * 44)
    pen.rotate((-Math.PI / 2) * (1 - open))
    pen.globalAlpha = come
    pen.strokeStyle = pen.fillStyle = first.color
    pen.lineWidth = 3.4
    pen.lineCap = 'round'
    pen.beginPath()
    pen.arc(-8, 0, 5.5, 0, WHOLE)
    pen.moveTo(-2, 0)
    pen.lineTo(14, 0)
    pen.lineTo(14, 5)
    pen.moveTo(8, 0)
    pen.lineTo(8, 4)
    pen.stroke()
    pen.restore()
    write(pen, `${t('Who pushes')}: ${first.user}`, gate, y + 90, { size: 13, weight: 500, align: 'center', alpha: open, max: wide })
  },
}

/** Terminal, editor and agent all commit in one repo, and it gives them its color. */
const agents: Scene = {
  lasts: 3.8,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 32, 480)
    const [left, card, pill] = [(w - wide) / 2, wide * 0.42, wide * 0.34]
    const x = left + wide - card
    box(pen, x, h / 2 - 70, card, 140, 13, PANEL)
    write(pen, repos[0], x + 16, h / 2 - 46, { max: card - 32 })
    tag(pen, first, x + 16, h / 2 - 23, 9, 0, card - 32)
    const names = [t('Terminal'), t('Editor'), t('AI agent')]
    const row = (n: number) => h / 2 + (n - 1) * 48
    const slot = (n: number) => [x + 28 + (n % 3) * 30, h / 2 + 12 + Math.floor(n / 3) * 30] as const
    for (let n = 0; n < 6; n++) unlit(pen, ...slot(n))
    for (let n = 0; n < 6; n++) {
      const at = 0.4 + n * 0.4
      if (time < at) continue
      const [toX, toY] = slot(n)
      const over = glide(time, at, 0.75)
      const turn = flip(time, at + 0.62, NONE, first.color)
      const from = left + pill - 14
      dot(pen, from + (toX - from) * over, row(n % 3) + (toY - row(n % 3)) * over, 9 * turn.size, turn.color)
    }
    // Over the commits, so they come out from under the names.
    for (const [n, name] of names.entries()) {
      box(pen, left, row(n) - 17, pill, 34, 17, '#38383d')
      write(pen, name, left + pill / 2, row(n) + 1, { size: 13, align: 'center', max: pill - 24 })
    }
  },
}

/** A repo in a repo, each with its own account. */
const submodules: Scene = {
  lasts: 3.8,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 32, 440)
    const [left, top, half] = [(w - wide) / 2, h / 2 - 72, wide / 2]
    for (const [n, who] of [first, second].entries()) {
      const at = 0.6 + n * 0.8
      const x = left + n * half
      const room = n ? half - 12 : wide
      const place = [x, top + n * 12, room, 144 - n * 24, 13] as const
      box(pen, ...place, PANEL)
      pen.globalAlpha = 0.3 * out(time, at + 0.2, 0.5)
      box(pen, ...place, who.color)
      pen.globalAlpha = 1
      write(pen, n ? t('Submodule') : t('Main repo'), x + 16, top + 34, { max: half - 40 })
      tag(pen, who, x + 16, top + 59, time, at, half - 40)
      const slots = Math.floor((half - 40) / 24)
      for (let slot = 0; slot < slots; slot++) {
        const [mx, my, falls] = [x + 26 + slot * 24, top + 103, at + 0.6 + slot * 0.14]
        unlit(pen, mx, my)
        if (time > falls) dot(pen, mx, my - fall(time, falls, 34), 8, who.color, part(time, falls, 0.12))
      }
    }
  },
}

/** Git says no, you choose an account, git says yes. */
const trouble: Scene = {
  lasts: 4.4,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 32, 380)
    const [left, top] = [(w - wide) / 2 + 18, h / 2 - 48]
    box(pen, left - 18, h / 2 - 74, wide, 148, 13, PANEL)
    const line = (row: number, text: string, at: number, color = INK) =>
      write(pen, text, left, top + row * 24, { size: 13, weight: 500, color, alpha: part(time, at, 0.15), max: wide - 36, mono: true })
    const type = (row: number, at: number) => line(row, `$ ${'git commit'.slice(0, Math.round(part(time, at, 0.5) * 10))}`, at - 0.3)
    type(0, 0.5)
    line(1, 'empty ident name', 1.15, ORANGE)
    tag(pen, first, left, top + 48, time, 2, wide - 36, out(time, 1.5))
    type(3, 2.9)
    if (time > 3.6) dot(pen, left + 6, top + 96 - fall(time, 3.6, 24), 5.5, first.color, part(time, 3.6, 0.12))
    write(pen, commitCount(1), left + 19, top + 96, { size: 13, weight: 500, alpha: out(time, 3.8), max: wide - 55 })
  },
}

/** In another repo git push has another account, and gh still the same. */
const gh: Scene = {
  lasts: 2.8,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 32, 400)
    const [left, y, tab] = [(w - wide) / 2, h / 2, 104]
    const over = glide(time, 1.3, 0.5)
    box(pen, w / 2 - tab, y - 78, tab * 2, 34, 17, PANEL)
    box(pen, w / 2 - tab + 3 + over * tab, y - 75, tab - 6, 28, 14, '#4a4a51')
    for (const n of [0, 1]) write(pen, repos[n], w / 2 + (n - 0.5) * tab, y - 60, { size: 13, align: 'center', max: tab - 20 })
    const turn = flip(time, 1.6, first.color, second.color)
    const swap = out(time, 1.8, 0.3)
    for (const [n, command] of ['git push', 'gh pr create'].entries()) {
      const row = y - 8 + n * 46
      box(pen, left, row - 19, wide, 38, 11, PANEL)
      write(pen, command, left + 16, row, { size: 13, weight: 500, max: wide * 0.45, mono: true })
      const x = left + wide * 0.58
      dot(pen, x + 6, row - (n ? 0 : turn.hop * 4), 7 * (n ? 1 : turn.size), n ? first.color : turn.color)
      write(pen, first.label, x + 22, row - (n ? 0 : swap * 5), { size: 13, weight: 500, alpha: n ? 1 : 1 - swap, max: wide * 0.36 })
      if (!n) write(pen, second.label, x + 22, row + 5 - swap * 5, { size: 13, weight: 500, alpha: swap, max: wide * 0.36 })
    }
    write(pen, t('Signed in to gh'), left + wide * 0.58 + 22, y + 72, { size: 13, weight: 500, color: QUIET, alpha: out(time, 2.1), max: wide * 0.42 - 22 })
  },
}

/** A record plays, and everything around it takes its color. */
const look: Scene = {
  lasts: 6,
  draw(pen, time, w, h) {
    const [x, y, R, swaps] = [w / 2, h / 2, 62, [1.8, 3.6]]
    const beat = 6 * (1 - (1 - part(time, 0, 6)) ** 2) // slows down until it rests
    for (const [n, { color }] of records.slice(0, 3).entries()) {
      const glow = pen.createRadialGradient(x, y, R * 0.8, x, y, w * 0.5)
      glow.addColorStop(0, color)
      glow.addColorStop(1, 'rgb(0 0 0 / 0)')
      pen.globalAlpha = 0.42 * (n ? glide(time, swaps[n - 1], 0.8) : out(time, 0, 0.8)) * (n < 2 ? 1 - glide(time, swaps[n], 0.8) : 1)
      pen.fillStyle = glow
      pen.fillRect(0, 0, w, h)
    }
    pen.globalAlpha = 1
    // Rings go out from it, and carry the next color along.
    const pitch = 18
    const [columns, rows] = [Math.ceil(w / pitch / 2), Math.ceil(h / pitch / 2)]
    for (let column = -columns; column <= columns; column++) {
      for (let row = -rows; row <= rows; row++) {
        const far = Math.hypot(column, row) * pitch
        if (far < R + 9) continue
        const ring = Math.max(0, Math.sin((far - beat * 60) / 17)) ** 2 * Math.max(0, 1 - (far - R) / (w * 0.42)) * part(time, (far - R) / 300, 0.3)
        const { color } = records[swaps.filter((at) => time > at + 0.23 + (far - R) / 420).length]
        if (ring > 0.05) dot(pen, x + column * pitch, y + row * pitch, 1.5 + ring * 5.5, color, 0.35 + ring * 0.65)
        else unlit(pen, x + column * pitch, y + row * pitch)
      }
    }
    const { color, label } = records[swaps.filter((at) => time > at + 0.23).length]
    const { size } = flip(time, swaps[time > swaps[1] ? 1 : 0], color, color)
    const disc = (r: number, paint: string | CanvasGradient) => {
      pen.fillStyle = paint
      pen.beginPath()
      pen.arc(0, 0, r, 0, WHOLE)
      pen.fill()
    }
    pen.save()
    pen.translate(x, y)
    pen.scale(size, size)
    for (let r = R; r > 26; r -= 6) (disc(r, r === R ? '#101012' : '#2b2b30'), disc(r - 1, '#17171a'))
    const light = pen.createConicGradient((-65 * Math.PI) / 180, 0, 0)
    for (const [at, alpha] of [[0, 0], [0.09, 0.34], [0.2, 0], [0.5, 0], [0.59, 0.27], [0.7, 0]]) light.addColorStop(at, `rgb(255 255 255 / ${alpha})`)
    disc(R, light)
    disc(25, color)
    pen.rotate(beat * 1.9)
    pen.scale(2.3, 2.3)
    pen.translate(-7, -7)
    pen.fillStyle = '#fff'
    pen.fill(new Path2D(label))
    pen.restore()
  },
}

/** What a project is made of comes out of its folder, as on the page itself. */
const storage: Scene = {
  lasts: 2.6,
  draw(pen, time, w, h) {
    const all = [
      { name: repos[0], size: '', color: '#4d8dff', wide: 210, tall: 72 },
      { name: repos[1], size: '3.1 GB', color: '#3fd488', wide: 126, tall: 62 },
      { name: repos[2], size: '240 MB', color: '#ff5fa8', wide: 96, tall: 54 },
    ].slice(0, w > 510 ? 3 : 1)
    const papers = [[t('Dependencies'), 8.1, '#3b74e0'], [t('Git history'), 1.2, '#2f5cb4'], [t('Your files'), 0.4, '#284b8f']] as const
    const [floor, total] = [h / 2 + 76, papers.reduce((sum, [, size], n) => sum + size * out(time, 0.6 + n * 0.45, 0.5), 0)]
    let x = (w - all.reduce((sum, { wide }) => sum + wide + 22, -22)) / 2
    for (const [n, { name, size, color, wide, tall }] of all.entries()) {
      const top = floor - tall
      pen.globalAlpha = out(time, n * 0.12)
      back(pen, x, top - 8, wide, tall + 8, color)
      if (!n) {
        for (const [i, [what, much, paint]] of papers.entries()) {
          const up = out(time, 0.6 + i * 0.45, 0.5)
          const [left, y] = [x + 14 - i * 4, top + 6 - (3 - i) * 25 * up - 6 * up]
          pen.globalAlpha = Math.min(1, up * 3)
          box(pen, left, y, wide - 28 + i * 8, 54, 9, paint)
          write(pen, what, left + 12, y + 13, { size: 13, alpha: up, max: 110 })
          write(pen, `${much} GB`, left + wide - 80 + i * 8, y + 13, { size: 13, alpha: up, max: 60 })
        }
      }
      pen.globalAlpha = out(time, n * 0.12)
      box(pen, x, top, wide, tall, 12, '#1e2026')
      pen.globalAlpha *= 0.4
      box(pen, x, top, wide, tall, 12, color)
      const alpha = out(time, n * 0.12)
      write(pen, name, x + 14, top + tall / 2 - 10, { alpha, max: wide - 28 })
      write(pen, size || `${total.toFixed(1)} GB`, x + 14, top + tall / 2 + 11, { size: 13, weight: 500, alpha: alpha * 0.75, max: wide - 28 })
      x += wide + 22
    }
  },
}

/** Press Update, and the number turns over to the new one. */
const update: Scene = {
  lasts: 3.4,
  draw(pen, time, w, h) {
    const [to, from] = changes.map(({ version }) => spell(version))
    const columns = Math.max(from.width, to.width)
    const pitch = Math.min(15, (w - 40) / columns)
    const [left, top] = [(w - columns * pitch) / 2, (h - 7 * pitch - 50) / 2]
    const has = ({ dots }: typeof to, column: number, row: number) => dots.some((d) => d.column === column && d.row === row)
    for (let column = 0; column < columns; column++) {
      for (let row = 0; row < 7; row++) {
        const [x, y] = [left + (column + 0.5) * pitch, top + (row + 0.5) * pitch]
        const turn = flip(time, 1.3 + column * 0.04 + row * 0.02, has(from, column, row) ? INK : '', has(to, column, row) ? first.color : '')
        if (turn.color) dot(pen, x, y, pitch * 0.43 * turn.size, turn.color)
        else unlit(pen, x, y)
      }
    }
    key(pen, t('Update'), t('You have the latest version'), w / 2, top + 7 * pitch + 34, time, 0.8)
  },
}

/** All of it lands on this computer. Only a question about updates goes out, and comes back. */
const data: Scene = {
  lasts: 4,
  draw(pen, time, w, h) {
    const wide = Math.min(w - 48, 470)
    const [left, top, screen] = [(w - wide) / 2, h / 2 - 72, wide * 0.63]
    pen.strokeStyle = NONE
    pen.lineWidth = 3
    pen.beginPath()
    pen.roundRect(left, top, screen, 126, 12)
    pen.stroke()
    box(pen, left - 12, top + 134, screen + 24, 8, 4, NONE)
    for (const [n, name] of [t('Accounts and list'), t("A repo's account"), t('Keys')].entries()) {
      const [y, at] = [top + 31 + n * 32, 0.4 + n * 0.35]
      if (time > at) dot(pen, left + 20, y - fall(time, at, 26), 7, first.color, part(time, at, 0.12))
      write(pen, name, left + 34, y, { size: 13, weight: 500, alpha: out(time, at + 0.2), max: screen - 40 })
    }
    const [from, to, y] = [left + screen, left + wide - 22, h / 2 - 10]
    const seen = out(time, 1.7)
    for (let x = from + 14; x < to - 14; x += 9) (pen.globalAlpha = seen), unlit(pen, x, y)
    pen.globalAlpha = 1
    dot(pen, to, y, 11, NONE, seen)
    write(pen, 'GitHub', to, y - 28, { size: 13, weight: 500, align: 'center', alpha: seen, max: 80 })
    write(pen, t('Updates'), (from + to) / 2, y + 28, { size: 13, weight: 500, color: QUIET, align: 'center', alpha: seen, max: to - from })
    const there = glide(time, 2.1, 0.8) - glide(time, 3.05, 0.8)
    dot(pen, from + 12 + (to - from - 12) * there, y, 5, INK, part(time, 2, 0.1) * (1 - part(time, 3.8, 0.15)))
  },
}

export const scenes: Record<string, Scene> = { start, auto, agents, submodules, orange, fix, graph, email, trouble, gh, look, storage, update, data }
