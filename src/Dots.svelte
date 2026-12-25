<script lang="ts">
  import { onMount } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import type { Activity } from './activity'
  import type { Account } from './api'
  import { glyphs, lit, spell } from './glyphs'
  import { language, t } from './i18n.svelte'
  import { isDark } from './theme.svelte'

  let {
    activity,
    accounts,
    done,
    total,
    busy,
  }: { activity: Activity; accounts: Account[]; done: number; total: number; busy: boolean } = $props()

  const DAYS = 30

  type Dot = {
    x: number
    y: number // where it rests
    r: number
    color: string
    key: string // account id, 'wrong', 'none', or '' for letters and numbers
    day: number
    delay: number
    falls: boolean
    on: boolean
    at: number // where it is now
    speed: number
    shown: number
    born: number
    was: string // its color before it flipped
    flip: number // when it starts to flip to another account
  }

  const FLIP = 460

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)
  let hovered = $state(-1)
  let focus = $state('') // the account pointed at in the legend

  const roomy = $derived(width >= 720)
  const pitch = $derived(Math.min(27, (roomy ? width * 0.6 : width) / DAYS))
  const base = $derived(height - pitch * 2) // two rows below it are the reflection
  const rows = $derived(Math.floor(base / pitch))
  const columns = $derived(total ? DAYS : Math.floor(width / pitch))
  const tones = $derived(
    isDark()
      ? { none: '#6b6b74', wrong: '#f0834c', ink: '#f1f1f3', off: '#36363c', word: '#5f5f68' }
      : { none: '#b4b4bc', wrong: '#e8743b', ink: '#1c1c1e', off: '#c6c6cc', word: '#b4b4bc' },
  )

  const groups = $derived([
    ...accounts.map((a) => ({ key: a.id, label: a.label, color: a.color })),
    { key: 'none', label: t('No account'), color: tones.none },
    { key: 'wrong', label: t('Wrong account'), color: tones.wrong },
  ])

  const days = $derived(
    Array.from({ length: DAYS }, (_, i) => {
      const date = new Date()
      date.setHours(12)
      date.setDate(date.getDate() - (DAYS - 1 - i))
      const counts = activity[date.toLocaleDateString('sv')] ?? {} // sv formats as 2026-12-25
      const parts = groups.map((g) => ({ ...g, count: counts[g.key] ?? 0 })).filter((g) => g.count)
      return {
        parts,
        sum: parts.reduce((n, g) => n + g.count, 0),
        name: date.toLocaleDateString(language.now, { weekday: 'short', day: 'numeric', month: 'short' }),
      }
    }),
  )
  const tip = $derived(days[Math.max(0, hovered)])
  const sum = $derived(days.reduce((n, d) => n + d.sum, 0))
  const legend = $derived(
    groups
      .map((g) => ({ ...g, count: days.reduce((n, d) => n + (d.parts.find((p) => p.key === g.key)?.count ?? 0), 0) }))
      .filter((g) => g.count),
  )
  // One dot is one commit until the busiest day no longer fits.
  const perDot = $derived(Math.max(1, Math.ceil(Math.max(...days.map((d) => d.sum)) / Math.max(1, rows))))

  const counted = new Tween(0, { duration: 900, easing: cubicOut })
  $effect(() => {
    counted.set(done, prefersReducedMotion.current ? { duration: 0 } : undefined)
  })
  const number = $derived(`${Math.round(counted.current)}/${total}`)

  const dots = new Map<string, Dot>()
  const swell: number[] = [] // how far each day is raised under the pointer
  let frame = 0
  let last = 0
  let sweep = -1e9 // when the last wave of light started

  function put(id: string, dot: Pick<Dot, 'x' | 'y' | 'r' | 'color' | 'key' | 'day' | 'delay' | 'falls'>) {
    const old = dots.get(id)
    if (old) {
      const resting = old.at === old.y
      // Another account: the dots turn over one after the other, from left to right.
      if (old.on || old.shown) {
        const now = performance.now()
        if (old.key !== dot.key && !prefersReducedMotion.current) {
          if (now >= old.flip + FLIP / 2) old.was = old.color
          if (now >= old.flip + FLIP || now < old.flip) old.flip = now + dot.delay * 0.8
        }
      }
      Object.assign(old, dot, { on: true, delay: old.delay })
      if (resting) old.at = old.y
    } else {
      const at = dot.falls && !prefersReducedMotion.current ? -20 : dot.y
      dots.set(id, { ...dot, on: true, at, speed: 0, shown: 0, born: performance.now(), was: dot.color, flip: -1e9 })
    }
  }

  function layout() {
    for (const dot of dots.values()) dot.on = false
    if (!total) return name()
    days.forEach((d, day) => {
      const order = d.parts.flatMap((g) => Array<(typeof d.parts)[0]>(g.count).fill(g))
      const tall = Math.ceil(d.sum / perDot)
      for (let row = 0; row < tall; row++) {
        // The top dot is always the last group, so one wrong commit is never rounded away.
        const g = row === tall - 1 ? order.at(-1)! : order[Math.floor((row + 0.5) * perDot)]
        put(`day ${day} ${row}`, {
          x: (day + 0.5) * pitch,
          y: base - (row + 0.5) * pitch,
          r: pitch * 0.34,
          color: g.color,
          key: g.key,
          day,
          delay: day * 16 + row * 45,
          falls: true,
        })
      }
    })
    if (!roomy) return
    const step = Math.min(pitch * 0.55, (width - DAYS * pitch - 40) / (number.length * 6))
    const start = width - (number.length * 6 - 1) * step
    ;[...number].forEach((char, n) => {
      for (let i = 0; i < 35; i++) {
        const column = i % 5
        const row = Math.floor(i / 5)
        if (!lit(glyphs[char], row, column)) continue
        put(`number ${number.length - n} ${i}`, {
          x: start + (n * 6 + column + 0.5) * step,
          y: base - pitch / 2 - (6 - row) * step,
          r: step * 0.4,
          color: tones.ink,
          key: '',
          day: -1,
          delay: 0,
          falls: false,
        })
      }
    })
  }

  /** With no repos there is nothing to count, so the grid spells the name instead. */
  function name() {
    const word = ['PUSH AS', 'PUSH', 'GIT'].map(spell).find((w) => w.width <= columns)
    if (!word) return
    const left = Math.floor((columns - word.width) / 2)
    const top = Math.max(0, Math.floor((rows - 7) / 2))
    for (const { column, row } of word.dots) {
      put(`word ${column} ${row}`, {
        x: (left + column + 0.5) * pitch,
        y: base - (rows - top - row - 0.5) * pitch,
        r: pitch * 0.34,
        color: tones.word,
        key: '',
        day: -1,
        delay: column * 14 + (6 - row) * 45,
        falls: true,
      })
    }
  }

  function draw(time: number) {
    const still = prefersReducedMotion.current
    const dt = Math.min(time - last, 40) / 1000
    const ease = still ? 1 : 1 - Math.exp(-dt / 0.06)
    last = time
    let moving = false

    const scale = window.devicePixelRatio
    const pen = canvas.getContext('2d')!
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)
    const circle = (x: number, y: number, r: number) => {
      pen.beginPath()
      pen.arc(x, y, r, 0, 7)
      pen.fill()
    }

    if (busy && time - sweep > 1300) sweep = time
    const crest = ((time - sweep) / 1300) * (columns + 14) - 5
    const waving = !still && time - sweep < 1300
    if (waving) moving = true
    const wave = (column: number, row: number) => (waving ? Math.exp(-(((column - crest + row * 0.5) / 2) ** 2)) : 0)

    // The unlit grid. Commits land on its dots.
    pen.fillStyle = tones.off
    for (let i = 0; i < columns * rows; i++) {
      const column = i % columns
      const row = Math.floor(i / columns)
      const up = wave(column, row)
      pen.globalAlpha = 0.7 + up * 0.3
      circle((column + 0.5) * pitch, base - (row + 0.5) * pitch, pitch * (0.07 + up * 0.13))
    }

    for (let day = 0; day < DAYS; day++) {
      const goal = hovered < 0 ? 0 : Math.exp(-(((day - hovered) / 1.2) ** 2))
      const now = swell[day] ?? 0
      swell[day] = Math.abs(goal - now) < 0.005 ? goal : now + (goal - now) * ease
      if (swell[day] !== goal) moving = true
    }

    for (const [id, dot] of dots) {
      if (dot.on && time - dot.born < dot.delay && !still) {
        moving = true
        continue
      }
      const goal = dot.on ? 1 : 0
      dot.shown += (goal - dot.shown) * ease
      if (Math.abs(goal - dot.shown) < 0.01) dot.shown = goal
      else moving = true
      if (!dot.shown && !dot.on) {
        dots.delete(id)
        continue
      }
      if (dot.at !== dot.y) {
        moving = true
        dot.speed += 2400 * dt
        dot.at += dot.speed * dt
        if (dot.at >= dot.y) {
          // A small bounce, then rest.
          dot.at = dot.y
          dot.speed = dot.speed > 160 ? -dot.speed * 0.26 : 0
          if (dot.speed) dot.at = dot.y - 0.01
        }
      }
      const row = Math.round((base - dot.y) / pitch - 0.5)
      const up = dot.day < 0 ? 0 : (swell[dot.day] ?? 0)
      const glow = dot.falls ? wave(dot.x / pitch, row) : 0
      const quiet = (focus && dot.key !== focus) || (hovered >= 0 && dot.day >= 0 && up < 0.05)
      const alpha = dot.shown * (quiet ? 0.3 : 1)
      const turn = still ? 1 : Math.min(1, (time - dot.flip) / FLIP)
      if (turn < 1) moving = true
      const over = Math.max(0, turn) * 2 - 1 // -1 to 0 shrinks in the old color, 0 to 1 grows in the new one
      const size = turn >= 1 || turn <= 0 ? 1 : over < 0 ? 1 - (1 + over) ** 2 : 1 + 2.2 * (over - 1) ** 3 + 1.2 * (over - 1) ** 2
      const hop = turn > 0 && turn < 1 ? Math.sin(turn * Math.PI) * pitch * 0.3 : 0
      const r = dot.r * (0.6 + 0.4 * dot.shown) * (1 + up * 0.3 + glow * 0.25) * Math.max(0, size)
      const y = dot.at - up * row * 1.6 - hop
      pen.fillStyle = over < 0 ? dot.was : dot.color
      pen.globalAlpha = alpha
      circle(dot.x, y, r)
      if (dot.falls && total && row < 2) {
        pen.globalAlpha = alpha * (row ? 0.07 : 0.2) * Math.max(0, 1 - (dot.y - dot.at) / 40)
        circle(dot.x, base + (row + 0.5) * pitch, r)
      }
    }
    frame = moving ? requestAnimationFrame(draw) : 0
  }

  function redraw() {
    if (frame) return
    last = performance.now()
    frame = requestAnimationFrame(draw)
  }

  $effect(() => {
    if (!width || !height) return
    canvas.width = width * window.devicePixelRatio
    canvas.height = height * window.devicePixelRatio
    layout()
    redraw()
  })

  $effect(() => {
    void [hovered, busy, focus]
    redraw()
  })

  onMount(() => {
    // A wave of light now and then, only while someone could see it.
    const timer = setInterval(() => {
      if (document.hidden || !document.hasFocus() || prefersReducedMotion.current) return
      sweep = performance.now()
      redraw()
    }, 9000)
    return () => {
      clearInterval(timer)
      cancelAnimationFrame(frame)
    }
  })

  function hover(event: PointerEvent) {
    const day = Math.floor(event.offsetX / pitch)
    hovered = total && day >= 0 && day < DAYS ? day : -1
  }
</script>

<figure>
  <div class="stage" bind:clientWidth={width} bind:clientHeight={height}>
    <canvas bind:this={canvas} aria-hidden="true" onpointermove={hover} onpointerleave={() => (hovered = -1)}></canvas>
    {#if hovered >= 0}
      <div
        class="bubble"
        style:left="{Math.min(width - 84, Math.max(84, (hovered + 0.5) * pitch))}px"
        style:bottom="{height - base + Math.min(rows, Math.ceil(tip.sum / perDot)) * pitch * 1.08 + 12}px"
      >
        <strong>{tip.name}</strong>
        {#each tip.parts as part (part.key)}
          <span><i style:background={part.color}></i>{part.label}<b>{part.count}</b></span>
        {:else}
          <span>{t('No commits')}</span>
        {/each}
      </div>
    {/if}
  </div>
  {#if total}
    <figcaption>
      <p><strong>{sum === 1 ? t('1 commit') : t('{n} commits', { n: sum })}</strong> {t('in the last {n} days', { n: DAYS })}</p>
      <ul onpointerleave={() => (focus = '')}>
        {#each legend as g (g.key)}
          <li class={{ wrong: g.key === 'wrong' }} onpointerenter={() => (focus = g.key)}>
            <i style:background={g.color}></i>{g.label}{#key g.count}<b class="swap">{g.count}</b>{/key}
          </li>
        {/each}
      </ul>
      <p class="done"><strong>{t('{done} of {total}', { done, total })}</strong> {t('repos have an account')}</p>
    </figcaption>
  {/if}
</figure>

<style>
  .stage {
    position: relative;
    height: clamp(130px, 23vh, 280px);
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .bubble {
    position: absolute;
    z-index: 2;
    display: grid;
    gap: 2px;
    min-width: 136px;
    padding: 9px 13px;
    border-radius: 12px;
    background: var(--ink);
    color: var(--on-ink);
    font-size: 13px;
    white-space: nowrap;
    pointer-events: none;
    opacity: 1;
    transform: translateX(-50%);
    transition: opacity 140ms ease, transform 140ms var(--ease-out);
  }

  @starting-style {
    .bubble {
      opacity: 0;
      transform: translateX(-50%) translateY(6px);
    }
  }

  .bubble span,
  li {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .bubble b {
    margin-left: auto;
    padding-left: 12px;
  }

  i {
    flex-shrink: 0;
    width: 9px;
    height: 9px;
    border-radius: 50%;
  }

  strong,
  b {
    font-weight: 600;
  }

  figcaption {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 18px;
    color: var(--quiet);
  }

  p strong {
    color: var(--ink);
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    padding: 2px 10px;
    border-radius: 999px;
    font-size: 13px;
    transition: background-color 140ms ease;
    animation: join 320ms var(--ease-out);
  }

  @keyframes join {
    from {
      opacity: 0;
      transform: translateX(-8px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    li {
      animation: none;
    }
  }

  li:hover {
    background: var(--panel);
  }

  li b {
    color: var(--ink);
  }

  .wrong,
  .wrong b {
    color: var(--alert-text);
  }

  .done {
    margin-left: auto;
  }

  @media (max-width: 820px) {
    .stage {
      height: clamp(110px, 19vh, 200px);
    }

    .done {
      display: none;
    }
  }
</style>
