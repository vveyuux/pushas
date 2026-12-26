<script lang="ts">
  import { onMount } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import type { Activity } from './activity'
  import type { Account, Commits, Repo } from './api'
  import DayPanel from './DayPanel.svelte'
  import { bead, tile } from './gloss'
  import { glyphs, lit, spell } from './glyphs'
  import { commitCount, language, t } from './i18n.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'
  import { isDark } from './theme.svelte'

  let {
    activity,
    commits,
    repos,
    accounts,
    busy,
    year,
    view,
    onview,
    onyear,
    ongraph,
  }: {
    activity: Activity
    commits: Commits
    repos: Repo[]
    accounts: Account[]
    busy: boolean
    year: boolean
    /** 'all', or the one key the list shows. */
    view: string
    onview: (view: string) => void
    onyear: (year: boolean) => void
    ongraph: (repo: Repo, day: string) => void
  } = $props()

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
    level: number // how strong its color is
    square: boolean // a day in the year
    mark: boolean // some of its commits are wrong
    was: string // its color before it flipped
    flip: number // when it starts to flip to another account
  }

  const FLIP = 460

  let canvas: HTMLCanvasElement
  let stage = $state<HTMLElement>()!
  let width = $state(0)
  let height = $state(0)
  let hovered = $state(-1)
  let picked = $state(-1) // the day whose panel is open
  let focus = $state('') // the account pointed at in the legend

  const total = $derived(repos.length)
  const roomy = $derived(width >= 720)
  const pitch = $derived(Math.min(27, (roomy ? width * 0.6 : width) / DAYS))
  const base = $derived(height - 28) // the dates are below it
  const rows = $derived(Math.floor(base / pitch))
  // The year: one column per week, Sunday on top, today in the last one. A narrow window shows fewer weeks.
  const weeks = $derived(Math.max(1, Math.min(53, Math.floor(width / 13))))
  const cell = $derived(Math.min(width / weeks, height / 7))
  const above = $derived((height - cell * 7) / 2)
  const columns = $derived(year ? weeks : total ? DAYS : Math.floor(width / pitch))
  const tones = $derived(
    isDark()
      ? { none: '#6b6b74', wrong: '#f0834c', ink: '#f1f1f3', off: '#36363c', word: '#5f5f68' }
      : { none: '#8b8b95', wrong: '#e2621f', ink: '#1c1c1e', off: '#a9a9b3', word: '#8b8b95' },
  )

  const groups = $derived([
    ...accounts.map((a) => ({ key: a.id, label: a.label, color: a.color })),
    { key: 'none', label: t('No account'), color: tones.none },
    { key: 'wrong', label: t('Wrong account'), color: tones.wrong },
  ])

  const length = $derived(year ? weeks * 7 - 6 + new Date().getDay() : DAYS)
  const days = $derived(
    Array.from({ length }, (_, i) => {
      const date = new Date()
      date.setHours(12)
      date.setDate(date.getDate() - (length - 1 - i))
      const key = [date.getFullYear(), date.getMonth() + 1, date.getDate()].map((n) => `${n}`.padStart(2, '0')).join('-')
      const counts = activity[key] ?? {}
      const parts = groups.map((g) => ({ ...g, count: counts[g.key] ?? 0 })).filter((g) => g.count)
      return {
        key,
        date,
        parts,
        sum: parts.reduce((n, g) => n + g.count, 0),
      }
    }),
  )
  const tip = $derived(days[Math.max(0, hovered)])
  const dayName = (date: Date) => date.toLocaleDateString(language.now, { weekday: 'short', day: 'numeric', month: 'short' })
  const tipName = $derived(dayName(tip.date))
  const sum = $derived(days.reduce((n, d) => n + d.sum, 0))
  const most = $derived(Math.max(1, ...days.map((d) => d.sum)))
  const legend = $derived(
    groups
      .map((g) => ({ ...g, count: days.reduce((n, d) => n + (d.parts.find((p) => p.key === g.key)?.count ?? 0), 0) }))
      .filter((g) => g.count)
      .sort((a, b) => b.count - a.count),
  )
  const named = $derived(legend.filter((g) => g.key !== 'wrong'))
  const wrong = $derived(legend.find((g) => g.key === 'wrong')) // always in sight
  const lamp = $derived(focus || (legend.some((g) => g.key === view) ? view : '')) // the others are dimmed
  let fits = $state(99) // how many names one line has room for
  let listing = $state(false) // the ones without room
  let rest = $state<HTMLElement>()
  const behind = $derived(named.slice(fits).find((g) => g.key === view)) // the chosen one is among them
  const pile = $derived([...(behind ? [behind] : []), ...named.slice(fits).filter((g) => g !== behind)].slice(0, 3)) // as wide either way, or the names would never settle
  /** How far their list has to move to the right to leave the chart free. The year has no space beside it. */
  const aside = $derived(listing && rest && roomy && !year ? Math.max(0, DAYS * pitch + 8 - rest.getBoundingClientRect().left + stage.getBoundingClientRect().left) : -1)

  /** Names that don't fit wrap to a line that is cut off. */
  function room(node: HTMLElement) {
    void named
    const measure = () => {
      const names = [...node.children] as HTMLElement[]
      fits = names.filter((li) => li.offsetTop === names[0].offsetTop).length
    }
    measure()
    const watch = new ResizeObserver(() => requestAnimationFrame(measure)) // the +N key changes the width again
    watch.observe(node)
    return () => watch.disconnect()
  }
  // One dot is one commit until the busiest day no longer fits.
  const perDot = $derived(Math.max(1, Math.ceil(most / Math.max(1, rows))))

  // The big number counts what you look at: a day, an account, or everything.
  const about = $derived(picked >= 0 ? picked : hovered)
  const showing = $derived.by(() => {
    const parts = about >= 0 ? days[about].parts : legend
    return parts.reduce((n, g) => n + (!lamp || g.key === lamp ? g.count : 0), 0)
  })
  const caption = $derived.by(() => {
    const who = groups.find((g) => g.key === lamp)
    const whose = !who ? '' : who.key === 'wrong' ? t('from the wrong account') : who.key === 'none' ? t('without an account') : t('by {label}', { label: who.label })
    const when = about >= 0 ? t('on {day}', { day: dayName(days[about].date) }) : t('in 30 days')
    return [commitCount(showing).replace(/^\S+ /, ''), whose, when].filter(Boolean).join(' ')
  })
  const counted = new Tween(0, { easing: cubicOut })
  let opened = false
  $effect(() => {
    counted.set(showing, { duration: opened || prefersReducedMotion.current ? 0 : 900 }) // it only counts up once
    opened ||= showing > 0
  })
  const number = $derived(`${Math.round(counted.current)}`)
  // Today is the last column, and every week before it.
  const marks = $derived([29, 22, 15, 8, 1].map((day) => ({ day, name: day === DAYS - 1 ? t('Today') : days[day].date.toLocaleDateString(language.now, { day: 'numeric', month: 'short' }) })))

  const dots = new Map<string, Dot>()
  const swell: number[] = [] // how far each day is raised under the pointer
  let frame = 0
  let last = 0
  let sweep = -1e9 // when the last wave of light started

  let field = 1 // how much of the unlit grid shows
  let beam = 0 // lights the grid between a day and its panel

  type Rest = 'x' | 'y' | 'r' | 'color' | 'key' | 'day' | 'delay' | 'falls'
  function put(id: string, given: Pick<Dot, Rest> & Partial<Dot>) {
    const dot = { level: 1, square: false, mark: false, ...given }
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
    if (year) return grid()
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

  /** One square per day. The color is the account with the most commits, with an orange mark if some were wrong. */
  function grid() {
    days.forEach(({ parts, sum }, day) => {
      const main = parts.toSorted((a, b) => b.count - a.count)[0]
      const [column, row] = [Math.floor(day / 7), day % 7]
      put(`cell ${days.length - day}`, {
        x: (column + 0.5) * cell,
        y: above + (row + 0.5) * cell,
        r: cell * 0.41,
        color: main?.color ?? tones.off,
        key: main?.key ?? 'empty',
        day,
        delay: column * 9 + row * 16,
        falls: false,
        square: true,
        mark: main?.key !== 'wrong' && parts.some((p) => p.key === 'wrong'),
        level: main ? 0.32 + (0.68 * Math.log1p(sum)) / Math.log1p(most) : 0.5,
      })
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

  /** How far a day under the pointer stretches, the grid behind it too. */
  const lift = (up: number, row: number) => up * row * 1.6

  function draw(time: number) {
    const still = prefersReducedMotion.current
    const dt = Math.min(Math.max(0, time - last), 40) / 1000 // Windows can hand out a time from before `last`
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

    const toward = (now: number, goal: number) => {
      if (Math.abs(goal - now) < 0.005) return goal
      moving = true
      return now + (goal - now) * ease
    }
    field = toward(field, year ? 0 : 1)
    beam = toward(beam, picked >= 0 && !year ? 1 : 0)

    // The unlit grid. Commits land on its dots.
    const across = year ? DAYS : columns
    for (let i = 0; field && i < across * rows; i++) {
      const column = i % across
      const row = Math.floor(i / across)
      const over = dots.get(`day ${column} ${row}`)
      if (over?.shown === 1 && over.at === over.y) continue // it would show through while the commit is dimmed
      const raised = swell[column] ?? 0
      const lead = column === hovered && column !== picked ? 0 : beam * raised ** 4
      const up = Math.max(year ? 0 : wave(column, row), lead)
      pen.fillStyle = lead > 0.1 ? tones.ink : tones.off
      pen.globalAlpha = field * (0.7 + up * 0.3)
      circle((column + 0.5) * pitch, base - (row + 0.5) * pitch - lift(raised, row), pitch * (0.07 + up * 0.13))
    }

    const near = (day: number, to: number) => (to < 0 ? 0 : year ? +(day === to) : Math.exp(-(((day - to) / 1.2) ** 2)))
    for (let day = 0; day < days.length; day++) swell[day] = toward(swell[day] ?? 0, Math.max(near(day, picked), near(day, hovered)))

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
      const row = dot.square ? dot.day % 7 : Math.round((base - dot.y) / pitch - 0.5)
      const up = dot.day < 0 || dot.square !== year ? 0 : (swell[dot.day] ?? 0)
      const glow = dot.square ? wave(dot.x / cell, row) : dot.falls ? wave(dot.x / pitch, row) : 0
      const other = lamp && dot.key && (dot.square ? !days[dot.day]?.parts.some((p) => p.key === lamp) : dot.key !== lamp)
      const quiet = other || (!dot.square && (hovered >= 0 || picked >= 0) && dot.day >= 0 && up < 0.05)
      const alpha = dot.shown * (quiet ? 0.3 : 1) * Math.min(1, dot.level + up + glow * 0.4)
      const turn = still ? 1 : Math.min(1, (time - dot.flip) / FLIP)
      if (turn < 1) moving = true
      const over = Math.max(0, turn) * 2 - 1 // -1 to 0 shrinks in the old color, 0 to 1 grows in the new one
      const size = turn >= 1 || turn <= 0 ? 1 : over < 0 ? 1 - (1 + over) ** 2 : 1 + 2.2 * (over - 1) ** 3 + 1.2 * (over - 1) ** 2
      const hop = turn > 0 && turn < 1 ? Math.sin(turn * Math.PI) * pitch * 0.3 : 0
      const color = over < 0 ? dot.was : dot.color
      pen.globalAlpha = alpha
      if (dot.square) {
        // The square under the pointer turns into a dot with small ones around it.
        const half = dot.r * dot.shown * (1 - up * 0.22 + glow * 0.12) * Math.max(0, size)
        pen.fillStyle = color
        const lies = [dot.x - half, dot.y - half, half * 2, half * 2] as const
        if (up || dot.key === 'empty') {
          pen.beginPath()
          pen.roundRect(...lies, half * (0.42 + 0.58 * up))
          pen.fill()
          if (dot.key !== 'empty') pen.drawImage(up > 0.5 ? bead() : tile(), ...lies)
        } else pen.drawImage(tile(color), ...lies)
        if (dot.mark) {
          pen.fillStyle = tones.wrong
          pen.globalAlpha = dot.shown * (quiet ? 0.3 : 1)
          circle(dot.x + half * 0.62, dot.y - half * 0.62, cell * 0.15)
        }
        if (!up) continue
        if (dot.day === hovered && !still) moving = true
        for (let i = 0; i < 8; i++) {
          const turned = i * (Math.PI / 4) + (still ? 0 : time / 900)
          circle(dot.x + Math.cos(turned) * cell * 0.46 * up, dot.y + Math.sin(turned) * cell * 0.46 * up, cell * 0.045 * up)
        }
        continue
      }
      const r = dot.r * (0.6 + 0.4 * dot.shown) * (1 + up * 0.3 + glow * 0.25) * Math.max(0, size)
      const y = dot.at - lift(up, row) - hop
      pen.drawImage(bead(color), dot.x - r, y - r, r * 2, r * 2)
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
    void [hovered, picked, busy, lamp]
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

  function hover(event: MouseEvent) {
    const row = Math.floor((event.offsetY - above) / cell)
    const day = !year ? Math.floor(event.offsetX / pitch) : row >= 0 && row < 7 ? Math.floor(event.offsetX / cell) * 7 + row : -1
    hovered = day < days.length ? day : -1
  }

  /** How high the dots of the days around one reach, so nothing that opens above it covers them. */
  const reach = (from: number, to: number) => {
    const tall = Math.max(...days.slice(Math.max(0, from), to + 1).map((d) => d.sum))
    return height - base + Math.min(rows, Math.ceil(tall / perDot)) * pitch * 1.08 + 12
  }
  const middle = $derived((year ? (Math.floor(hovered / 7) + 0.5) * cell : (hovered + 0.5) * pitch))
  const beside = $derived(Math.ceil(84 / pitch))

  let spot = $state({ x: 0, bottom: 0 })

  function pick(day: number) {
    if (day === picked || !days[day]?.sum) return void (picked = -1)
    const box = stage.getBoundingClientRect()
    spot = {
      x: box.left + (year ? (Math.floor(day / 7) + 0.5) * cell : (day + 0.5) * pitch),
      bottom: Math.round(innerHeight - box.bottom + (year ? height - above + 8 : reach(0, DAYS))),
    }
    if (picked < 0) play.tap()
    else play.tick(day % 11)
    picked = day
  }

  /** The nearest day with commits before or after one. */
  const next = (from: number, by: 1 | -1) => {
    let day = from + by
    while (days[day] && !days[day].sum) day += by
    return days[day] ? day : -1
  }

  function key(event: KeyboardEvent) {
    const by = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0
    if (!by) return
    event.preventDefault()
    const from = picked >= 0 ? picked : hovered
    const day = next(from < 0 ? days.length : from, from < 0 ? -1 : by)
    if (day < 0) return
    if (picked >= 0) pick(day)
    else hovered = day
  }

  // The same day has another place in the other view.
  function change(next: boolean) {
    picked = hovered = -1
    swell.length = 0
    onyear(next)
  }
</script>

{#snippet entry(g: (typeof legend)[number], cut = false)}
  <li style:visibility={cut ? 'hidden' : undefined}>
    <button class={['name', { wrong: g.key === 'wrong' }]} aria-pressed={view === g.key} onpointerenter={() => (focus = g.key)} onclick={() => onview(view === g.key ? 'all' : g.key)}>
      <i style:background={g.color}></i><span>{g.label}</span>{#key g.count}<b class="swap">{g.count}</b>{/key}
    </button>
  </li>
{/snippet}

<figure>
  <div class="stage" bind:this={stage} bind:clientWidth={width} bind:clientHeight={height}>
    <canvas bind:this={canvas} aria-hidden="true"></canvas>
    {#if total && !year}
      {#each marks as { day, name } (day)}
        <span class="mark" aria-hidden="true" style:left="{Math.min(width - 20, Math.max(22, (day + 0.5) * pitch))}px">{name}</span>
      {/each}
      {#if roomy}
        <p class="what" role="img" aria-label="{showing} {caption}" style:max-width="{width - DAYS * pitch - 24}px">{caption}</p>
      {/if}
    {/if}
    {#if total}
      <button
        class="days"
        style:width="{year ? weeks * cell : DAYS * pitch}px"
        style:cursor={days[hovered]?.sum ? 'pointer' : 'default'}
        aria-label="{t('Commits per day')}{hovered >= 0 ? `, ${tipName}: ${commitCount(tip.sum)}` : ''}"
        aria-expanded={picked >= 0}
        onpointermove={hover}
        onpointerleave={() => (hovered = -1)}
        onblur={() => (hovered = -1)}
        onkeydown={key}
        onclick={(e) => {
          if (e.detail) hover(e) // 0 when it comes from the keyboard
          pick(hovered)
        }}
      ></button>
    {/if}
    {#if picked >= 0}
      <DayPanel
        day={days[picked].key}
        {...spot}
        {commits}
        {repos}
        {accounts}
        before={next(picked, -1) >= 0}
        after={next(picked, 1) >= 0}
        onstep={(by) => pick(next(picked, by))}
        onclose={() => (picked = -1)}
        ongraph={(repo) => ongraph(repo, days[picked].key)}
      />
    {:else if hovered >= 0}
      <div
        class="bubble"
        style:left="{Math.min(width - 84, Math.max(84, middle))}px"
        style:bottom="{year ? height - above - (hovered % 7) * cell + 6 : reach(hovered - beside, hovered + beside)}px"
      >
        <strong>{tipName}</strong>
        {#each tip.parts as part (part.key)}
          <span><i style:background={part.color}></i>{part.label}<b>{part.count}</b></span>
        {:else}
          <span>{t('No commits')}</span>
        {/each}
        {#if tip.sum}<small>{t('Click for details')}</small>{/if}
      </div>
    {/if}
  </div>
  {#if total}
    <figcaption>
      {#if year || !roomy}<p><strong>{commitCount(sum)}</strong></p>{/if}
      <Segments
        label={t('Time shown')}
        options={[
          { name: t('30 days'), value: 'month' },
          { name: weeks > 51 ? t('Year') : t('{n} weeks', { n: weeks }), value: 'year' },
        ]}
        value={year ? 'year' : 'month'}
        onpick={(span) => change(span === 'year')}
      />
      <div class="legend" role="presentation" onpointerleave={() => (focus = '')}>
        <ul {@attach room}>
          {#each named as g, n (g.key)}{@render entry(g, n >= fits)}{/each}
        </ul>
        {#if fits < named.length}
          <div class="rest" role="presentation" bind:this={rest} onpointerenter={() => (listing = true)} onpointerleave={() => (listing = false)} onfocusout={(e) => (listing = !!rest?.matches(':hover') || !!rest?.contains(e.relatedTarget as Node | null))}>
            <button class={['more', { on: behind }]} aria-expanded={listing} aria-label={t('{n} more', { n: named.length - fits })} onclick={() => (listing = true)} onfocus={() => (listing = true)}>
              <span class="pile">{#each pile as g (g.key)}<i style:background={g.color}></i>{/each}</span>+{named.length - fits}
            </button>
            {#if listing}
              <div class={['others', { beside: aside >= 0 }]} style:padding-left="{Math.max(0, aside)}px"><ul>{#each named.slice(fits) as g (g.key)}{@render entry(g)}{/each}</ul></div>
            {/if}
          </div>
        {/if}
        {#if wrong}<ul class="last">{@render entry(wrong)}</ul>{/if}
      </div>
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

  .days {
    position: absolute;
    inset: 0 auto 0 0;
    padding: 0;
    border: 0;
    border-radius: 12px;
    background: none;
  }

  .mark,
  .what {
    position: absolute;
    bottom: 5px;
    color: light-dark(var(--ink), var(--quiet));
    white-space: nowrap;
    pointer-events: none;
  }

  .mark {
    font-size: 12px;
    line-height: 16px;
    transform: translateX(-50%);
  }

  .what {
    right: 0;
    overflow: hidden;
    font-size: 13px;
    line-height: 16px;
    text-overflow: ellipsis;
  }

  small {
    margin-top: 3px;
    font-size: 12px;
    opacity: 0.65;
  }

  .bubble {
    position: absolute;
    z-index: 2;
    display: grid;
    gap: 2px;
    min-width: 136px;
    padding: 9px 13px;
    border-radius: 12px;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked), 0 14px 26px -8px var(--dusk);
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
  .name {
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
    box-shadow: var(--led);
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
    min-height: 28px;
    color: light-dark(var(--ink), var(--quiet));
  }

  figcaption > :global(.group) {
    margin-right: -8px;
    font-size: 13px;
  }

  figcaption > :global(.group label) {
    padding: 2px 11px;
  }

  p strong {
    color: var(--ink);
  }

  /* One line, however many accounts there are. */
  .legend {
    display: flex;
    flex: 1 1 340px;
    gap: 4px;
    min-width: 0;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    min-width: 0;
    height: 26px;
    margin: -4px;
    padding: 4px;
    box-sizing: content-box;
    overflow: clip;
    list-style: none;
  }

  .last {
    flex-shrink: 0;
  }

  .rest {
    position: relative;
    flex-shrink: 0;
  }

  .more {
    display: flex;
    gap: 7px;
    align-items: center;
    height: 26px;
    padding: 0 11px 0 9px;
    border: 0;
    border-radius: 999px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
    font-size: 13px;
    font-weight: 600;
  }

  .pile {
    display: flex;
  }

  .pile i + i {
    margin-left: -3px;
  }

  /* The space under it and beside it is part of it, so the pointer can cross. */
  .others {
    position: absolute;
    z-index: 3;
    right: 0;
    bottom: 100%;
    padding-bottom: 8px;
    transform-origin: 100% 100%;
    transition: opacity 160ms ease, transform 200ms var(--ease-out);
  }

  .beside {
    right: auto;
    left: 0;
    transform-origin: 0 100%;
  }

  .others ul {
    display: grid;
    width: max-content;
    min-width: 170px;
    height: auto;
    max-height: 60vh;
    margin: 0;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 16px;
    background: var(--card) var(--sheet);
    box-shadow: var(--float);
  }

  @starting-style {
    .others {
      opacity: 0;
      transform: translateY(6px) scale(0.97);
    }
  }

  .others b {
    margin-left: auto;
    padding-left: 14px;
  }

  li {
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

  .name {
    width: 100%;
    max-width: 200px;
    height: 26px;
    padding: 2px 10px;
    border: 0;
    border-radius: 999px;
    background: none;
    font-size: 13px;
    white-space: nowrap;
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .name:hover {
    background-color: var(--tile);
    box-shadow: var(--key);
  }

  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .name b {
    color: var(--ink);
  }

  .wrong,
  .wrong b {
    color: var(--alert-text);
  }

  .name[aria-pressed='true'],
  .more.on {
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
  }

  .name[aria-pressed='true'] b {
    color: inherit;
  }

  @media (max-width: 820px) {
    .stage {
      height: clamp(110px, 19vh, 200px);
    }
  }
</style>
