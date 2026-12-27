<script lang="ts" module>
  import { SvelteMap } from 'svelte/reactivity'
  import type { Size } from './api'

  // Kept while the app is open, so looking again is instant.
  const sizes = new SvelteMap<string, Size>()
</script>

<script lang="ts">
  import { revealItemInDir } from '@tauri-apps/plugin-opener'
  import { onMount, untrack } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { api, type Repo } from './api'
  import Folder, { shades } from './Folder.svelte'
  import { t } from './i18n.svelte'
  import { leave } from './leave'
  import { play } from './sound.svelte'

  let { repos, onclose }: { repos: Repo[]; onclose: () => void } = $props()

  const PITCH = 9
  const colors = ['#4d8dff', '#3fd488', '#ff5fa8', '#9a6bff', '#35c4dc', '#ffd24a', '#f07be0', '#7f9cff', '#a8dc5a', '#45d6b5']
  const color = (rank: number) => colors[rank] ?? '#8a8a94'

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)
  let phase = $state<'measuring' | 'running' | 'done'>('measuring')
  let current = $state('')
  let failed = $state(0)
  let active = $state(-1)
  let clock = $state(0) // 0 to 1, how far the projects have run out
  let closed = false

  const items = $derived(
    repos
      .flatMap((repo) => {
        const size = sizes.get(repo.path)
        return size ? [{ repo, size }] : []
      })
      .sort((a, b) => b.size.total - a.size.total),
  )
  const add = (part: keyof Size) => items.reduce((sum, item) => sum + item.size[part], 0)
  const total = $derived(add('total') || 1)
  const picked = $derived(items[active])

  // Where each project sits on the bar, and when it runs out. Small ones still get a moment.
  const plan = $derived.by(() => {
    const weights = items.map((item) => Math.sqrt(item.size.total / total) + 0.12)
    const all = weights.reduce((a, b) => a + b, 0)
    let at = 0
    let time = 0
    return items.map((item, i) => {
      const spot = { from: at, start: time, end: time + weights[i] / all, to: at + item.size.total / total }
      at = spot.to
      time = spot.end
      return spot
    })
  })
  const passed = (rank: number) => {
    const { start, end } = plan[rank]
    return 1 - (1 - Math.min(1, Math.max(0, (clock - start) / (end - start)))) ** 3
  }
  const leading = $derived(plan.findLastIndex((spot) => clock > spot.start))
  const front = $derived(leading < 0 ? 0 : plan[leading].from + (plan[leading].to - plan[leading].from) * passed(leading))

  const sum = $derived(bytes(phase === 'done' ? add('total') : front * total))

  function bytes(n: number) {
    if (n >= 1e9) return `${(n / 1e9).toFixed(1)} GB`
    if (n >= 1e6) return `${Math.round(n / 1e6)} MB`
    return `${Math.ceil(n / 1e3)} KB`
  }

  /** What a project is made of, biggest first, for the papers in its folder. */
  function parts({ total, git, rebuildable }: Size) {
    const all: [string, number][] = [[t('Your files'), total - git - rebuildable], [t('Git history'), git], [t('Dependencies'), rebuildable]]
    return all.filter(([, size]) => size > 0).sort((a, b) => b[1] - a[1]).map(([name, size]) => `${name} ${bytes(size)}`)
  }

  async function measure() {
    phase = 'measuring'
    clock = 0
    failed = 0
    active = -1
    wake()
    const queue = repos.filter((r) => !sizes.has(r.path))
    const worker = async () => {
      for (let repo; !closed && (repo = queue.shift()); ) {
        current = repo.name
        try {
          sizes.set(repo.path, await api.measure(repo.path))
        } catch {
          failed++
        }
      }
    }
    await Promise.all([worker(), worker(), worker(), worker()])
    if (closed) return
    phase = 'running'
    started = 0
    wake()
  }

  function finish() {
    if (phase !== 'running') return
    clock = 1
    phase = 'done'
    play.success()
  }

  onMount(() => {
    measure()
    return () => {
      closed = true
      cancelAnimationFrame(frame)
    }
  })

  // One rising tick for each project that starts to run out.
  $effect(() => {
    if (phase === 'running' && leading >= 0) play.tick(Math.min(leading, 11))
  })

  let frame = 0
  let last = 0
  let started = 0
  let heat = 0
  const warm: number[] = [] // how far each project is lit up by the pointer
  let focus = 0 // how far the others are dimmed
  const pointer = { x: 0, y: 0, on: false }
  const lens = { x: 0, y: 0, power: 0 } // swells the dots, trails the pointer a little
  const ring = { x: 0, y: 0, sent: -1e9 } // runs out when a project is pointed at

  function wake() {
    if (frame) return
    last = performance.now()
    frame = requestAnimationFrame(draw)
  }

  function draw(time: number) {
    const still = prefersReducedMotion.current
    if (phase === 'running') {
      started ||= time
      clock = still ? 1 : Math.min(1, (time - started) / Math.min(4200, 1300 + items.length * 210))
      if (clock === 1) finish()
    }
    const goal = phase === 'done' || still ? 0 : 1
    heat += (goal - heat) * (still ? 1 : 1 - Math.exp(-Math.min(Math.max(0, time - last), 50) / 180))
    if (heat < 0.01) heat = 0
    const near = (now: number, to: number, speed: number) => {
      const next = still ? to : now + (to - now) * (1 - Math.exp(-Math.min(Math.max(0, time - last), 50) / speed))
      return Math.abs(to - next) < 0.005 ? to : next
    }
    focus = near(focus, active < 0 ? 0 : 1, 90)
    items.forEach((_, i) => (warm[i] = near(warm[i] ?? 0, active === i ? 1 : 0, 90)))
    if (!lens.power) Object.assign(lens, { x: pointer.x, y: pointer.y })
    lens.x = near(lens.x, pointer.x, 55)
    lens.y = near(lens.y, pointer.y, 55)
    lens.power = near(lens.power, pointer.on && active >= 0 && !still ? 1 : 0, 110)
    const wave = still ? 1 : Math.min(1, (time - ring.sent) / 900)
    last = time

    const scale = window.devicePixelRatio
    const pen = canvas.getContext('2d')!
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)
    const columns = Math.max(1, Math.floor(width / PITCH))
    const rows = Math.floor(height / PITCH)
    const step = width / columns
    const measured = (items.length + failed) / repos.length
    const crest = ((time / 1100) % 1) * (columns + 24) - 12
    let rank = 0

    for (let c = 0; c < columns; c++) {
      const at = (c + 0.5) / columns
      const lit = phase !== 'measuring' && at <= front
      while (lit && rank < plan.length - 1 && at > plan[rank].to) rank++
      const glow = lit ? (warm[rank] ?? 0) : 0
      const dim = focus * (1 - glow)
      const edge = lit ? heat * Math.exp((at - front) * columns * 0.28) : 0
      const sweep = phase === 'measuring' && !still ? Math.exp(-(((c - crest) / 5) ** 2)) : 0
      if (lit) {
        pen.globalAlpha = 0.17 - dim * 0.12 + glow * 0.05
        pen.fillStyle = color(rank)
        pen.fillRect(c * step, 0, step, height)
      }
      for (let r = 0; r < rows; r++) {
        const noise = Math.abs(Math.sin(c * 12.9898 + r * 78.233) * 43758.5453) % 1
        const alive = still ? 0 : Math.max(heat, glow)
        const glint = noise * (1 - alive) + alive * (0.5 + 0.5 * Math.sin(noise * 40 + time / (160 + glow * 160)))
        const dot = (radius: number, alpha: number, fill: string) => {
          pen.globalAlpha = alpha
          pen.fillStyle = fill
          pen.beginPath()
          pen.arc((c + 0.5) * step, ((r + 0.5) * height) / rows, radius, 0, 7)
          pen.fill()
        }
        if (!lit) dot(1 + sweep * 1.6 * noise, Math.min(1, (phase === 'measuring' && at < measured ? 0.4 : 0.12) + sweep * 0.7), '#ffffff')
        else {
          const x = (c + 0.5) * step
          const y = ((r + 0.5) * height) / rows
          const bulge = lens.power * Math.exp(-((x - lens.x) ** 2 + (y - lens.y) ** 2) / 1500)
          const crest = wave < 1 ? (1 - wave) * Math.exp(-(((Math.hypot(x - ring.x, y - ring.y) - wave * 420) / 26) ** 2)) * glow : 0
          const up = Math.min(1, bulge + crest)
          dot(Math.min(4.4, 1.7 + glint * 1.4 * (1 - dim) + up * 2), Math.min(1, (0.5 + glint * 0.5) * (1 - dim * 0.6) + up), color(rank))
          if (up > 0.03) dot(1 + up * 2.4, up * 0.7, '#ffffff')
        }
        if (edge > 0.03) dot(1.6 + edge * 2.2, edge, '#ffffff')
      }
    }
    const lively = !still && (active >= 0 || focus || lens.power || warm.some(Boolean))
    frame = phase !== 'done' || heat || lively ? requestAnimationFrame(draw) : 0
  }

  $effect(() => {
    if (!width || !height) return
    canvas.width = width * window.devicePixelRatio
    canvas.height = height * window.devicePixelRatio
    wake()
  })

  $effect(() => {
    if (active >= 0) {
      const middle = untrack(() => ((plan[active].from + plan[active].to) / 2) * width)
      Object.assign(ring, pointer.on ? { x: pointer.x, y: pointer.y } : { x: middle, y: height / 2 }, { sent: performance.now() })
    }
    wake()
  })

  function point(event: PointerEvent) {
    const at = event.offsetX / width
    Object.assign(pointer, { x: event.offsetX, y: event.offsetY, on: true })
    active = phase === 'done' ? plan.findIndex((spot) => spot.to > at) : -1
  }
</script>

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="storage-title">
  <header>
    <div>
      <h2 id="storage-title">
        {#if phase === 'measuring'}
          {repos.length === 1 ? t('Measuring 1 project') : t('Measuring {n} projects', { n: repos.length })}
        {:else}
          {items.length === 1 ? t('{size} in 1 project', { size: sum }) : t('{size} in {n} projects', { size: sum, n: items.length })}
        {/if}
      </h2>
      <p>
        {#if phase === 'measuring'}
          {current}
        {:else if picked}
          {#key active}
            <span class="swap inside">
              <b>{picked.repo.name}</b><span>{t('Git history {git}, dependencies and builds {rebuildable}', { git: bytes(picked.size.git), rebuildable: bytes(picked.size.rebuildable) })}</span>
            </span>
          {/key}
        {:else if failed}
          {failed === 1 ? t("1 project couldn't be read") : t("{n} projects couldn't be read", { n: failed })}
        {:else}
          {t("Point at a project to see what's inside")}
        {/if}
      </p>
    </div>
    <button
      class="button"
      disabled={phase !== 'done'}
      onclick={() => {
        play.tap()
        sizes.clear()
        measure()
      }}>{t('Measure again')}</button
    >
  </header>

  <!-- Clicking the bar skips to the end. -->
  <div class="bar screen" bind:clientWidth={width} bind:clientHeight={height}>
    <canvas bind:this={canvas} aria-hidden="true" style:cursor={phase === 'running' ? 'pointer' : null} onclick={finish} onpointermove={point} onpointerleave={() => ((pointer.on = false), (active = -1))}></canvas>
  </div>

  <ul aria-busy={phase !== 'done'}>
    {#if phase === 'measuring'}
      {#each repos as repo, i (repo.path)}
        <li class={['blank', { big: i < 3 }]} aria-hidden="true"><i></i><span></span></li>
      {/each}
    {:else}
      {#each items as { repo, size }, rank (repo.path)}
        <li class={['project', { out: rank <= leading, big: rank < 3 }]} style:--color={color(rank)}>
          <button
            class={{ dim: active >= 0 && active !== rank }}
            title={t('Show {path} in its folder', { path: repo.path })}
            onclick={() => revealItemInDir(repo.path)}
            onpointerenter={() => (active = phase === 'done' ? rank : -1)}
            onpointerleave={() => (active = -1)}
            onfocus={(e) => (active = phase === 'done' && e.currentTarget.matches(':focus-visible') ? rank : active)}
            onblur={() => (active = -1)}
          >
            {#if rank < 3}
              <Folder papers={shades(parts(size), color(rank))} open={active === rank}>
                <span class="info">
                  <span class="name">{repo.name}</span>
                  <span>{bytes(size.total * passed(rank))}</span>
                </span>
              </Folder>
            {:else}
              <i style:background={color(rank)}></i>
              <span class="name">{repo.name}</span>
              <span class="size">{bytes(size.total * passed(rank))}</span>
            {/if}
          </button>
        </li>
      {/each}
    {/if}
  </ul>

  <footer>
    <p class={['sums', { out: phase === 'done' }]}>
      {t('Dependencies and builds take {rebuildable}. Git history takes {git}.', { rebuildable: bytes(add('rebuildable')), git: bytes(add('git')) })}
    </p>
    <button class="button main" onclick={onclose}>{t('Done')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(720px, calc(100vw - 24px));
    max-height: calc(100vh - 48px);
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  header,
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  header {
    align-items: flex-start;
  }

  header > div {
    flex: 1;
    min-width: 0;
  }

  p {
    color: var(--quiet);
  }

  /* One line, so the bar below never moves while you point at it. */
  .inside {
    gap: 8px;
  }

  .inside b {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .inside span {
    flex-shrink: 0;
  }

  @media (max-width: 620px) {
    ul {
      grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    }

    header p {
      min-height: 4.35em;
    }

    .inside {
      display: block;
      white-space: normal;
    }

    .inside b {
      display: block;
    }
  }

  b {
    color: var(--ink);
    font-weight: 600;
  }

  .bar {
    position: relative;
    flex-shrink: 0;
    height: 108px;
    overflow: hidden;
    border-radius: 14px;
  }

  /* The glass lies over the lights. */
  .bar::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(rgb(255 255 255 / 0.09), transparent 46%);
    box-shadow: inset 0 3px 8px rgb(0 0 0 / 0.7);
    pointer-events: none;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 2px 12px;
    min-height: 68px;
    margin: -10px -16px 0;
    padding: 14px 8px 8px;
    overflow-y: auto;
    list-style: none;
  }

  li button {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 8px;
    background: none;
    text-align: left;
    transition: opacity 140ms ease, background-color 140ms ease;
  }

  li:not(.big) button:hover {
    background: var(--hover);
  }

  .big {
    --lift: 10px;
    --turn: 1.2deg;
    --paper: 104px;
    --back: color-mix(in oklab, var(--color) 60%, var(--card));
    --glass: color-mix(in srgb, color-mix(in oklab, var(--color) 10%, var(--card)) 88%, transparent);
    --frost: none; /* WebKit leaves a copy of the papers behind when something with a blur in it fades */
    height: 124px;
    margin-bottom: 10px;
  }

  .big button {
    display: block;
    height: 100%;
    padding: 0;
    border-radius: 16px;
  }

  .info {
    position: absolute;
    right: 14px;
    bottom: 11px;
    left: 16px;
    display: grid;
  }

  .info span + span {
    color: var(--quiet);
    font-size: 13px;
  }

  .dim {
    opacity: 0.45;
  }

  i {
    flex-shrink: 0;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    box-shadow: var(--led);
    transition: transform 220ms var(--ease-out);
  }

  li button:hover i {
    transform: scale(1.5);
  }

  .name {
    transition: transform 220ms var(--ease-out);
  }

  li button:hover .name {
    transform: translateX(3px);
  }

  /* Each row slides out when the light reaches its part of the bar. */
  .project,
  .sums {
    opacity: 0;
    transform: translateX(-14px);
    transition: opacity 260ms var(--ease-out), transform 320ms var(--ease-out);
  }

  .out {
    opacity: 1;
    transform: none;
  }

  .blank {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 32px;
    padding: 0 8px;
  }

  .blank.big {
    border-radius: 16px;
    background: color-mix(in srgb, var(--well) 55%, transparent);
  }

  .blank i,
  .blank span {
    background: var(--well);
  }

  .blank span {
    width: 55%;
    height: 9px;
    border-radius: 5px;
  }

  @media (prefers-reduced-motion: reduce) {
    .project,
    .sums,
    li button:hover i,
    li button:hover .name {
      transform: none;
    }
  }

  .name {
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .size {
    margin-left: auto;
    color: var(--quiet);
    white-space: nowrap;
  }
</style>
