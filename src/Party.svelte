<script lang="ts">
  import { onMount } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { Beads, dance, pose, rest, word } from './cat'
  import { changes } from './changes'
  import { blue, clamp, ember, Fireworks, gold, green, heard, loop, party, pink, sized, violet } from './fireworks'
  import { renewed, spell } from './glyphs'
  import { language, t } from './i18n.svelte'
  import { play } from './sound.svelte'
  import { isDark } from './theme.svelte'

  /** The first time a new version opens: its number changes, a cat jumps out of it and dances. */
  let { from, leaving, onstart, onnews }: { from: string; leaving: boolean; onstart: () => void; onnews: () => void } = $props()

  const NAME = 'PUSH AS' // the opening screen leaves these beads behind
  const BEAT = 60 / 118
  const { version, brief } = changes[0]
  // svelte-ignore state_referenced_locally
  const old = from.toUpperCase()
  const count = Math.max(...[NAME, old, version].map((text) => spell(text).dots.length))
  const wide = Math.max(spell(old).width, spell(version).width)
  const fresh = renewed(version, old)

  let canvas: HTMLCanvasElement
  let start: HTMLButtonElement
  let width = $state(0)
  let height = $state(0)
  let tall = $state(0) // the words under the cat
  let told = $state(false)

  // Everything is drawn for a window of 1120 by 820, and grows or shrinks with the real one.
  const foot = $derived(Math.min(56, height * 0.05))
  const size = $derived(clamp(Math.min((height - tall - foot - 44) / 552, width / 390), 0.3, 1.5))
  const step = $derived(Math.min(12.5 * size, (width * 0.84) / wide))
  const cell = $derived(17 * size)
  const top = $derived((height - 552 * size - 44 - tall - foot) / 2 + 74 * size)
  const ground = $derived(top + 478 * size)
  const ink = $derived(isDark() ? '#f1f1f3' : '#1c1c1e')
  const still = $derived(prefersReducedMotion.current)

  const works = new Fireworks()
  const digits = new Beads()
  const cat = new Beads()
  let stage = 0
  let at = -1 // which step of the dance
  let gone = 0 // seconds since they left

  // Seconds, a place in that window, a shape, its colors and how big it opens.
  const show = [
    [2.35, 210, 250, 'ring', [blue, gold], 150], [2.75, 910, 210, 'ring', [green, '#ffffff'], 160], [3.4, 160, 470, 'ring', [violet, pink], 120], [3.75, 960, 450, 'ring', [ember, gold], 130],
    [4.6, 215, 280, 'heart', [pink], 105], [5, 905, 260, 'arrow', [ember], 110], [5.8, 150, 190, 'ring', [gold, ember], 130], [6.05, 975, 180, 'ring', [blue, violet], 130], [6.4, 250, 420, 'star', [gold], 95], [6.7, 880, 420, 'ring', [pink, gold], 150],
    [7.3, 190, 240, 'ring', [green, blue], 160], [7.42, 930, 230, 'ring', [violet, pink], 160], [7.6, 560, 120, 'ring', [gold, ember], 120],
  ] as const

  const number = () => word(stage > 1 ? version : old, count, width / 2, top, step, (column) => (stage > 1 && fresh.has(column) ? ember : ink))
  const cats = () => pose(at < 0 ? rest : dance[at], isDark()).map((dot) => ({ x: width / 2 + dot.x * cell, y: ground + (dot.y + 0.5) * cell, r: cell * 0.46 * dot.size, color: dot.color }))

  /** The beads of the opening screen, where it had them. */
  function before(i: number) {
    const step = Math.min(620, width * 0.8, height * 0.95) / 38
    const { x, y, r } = word(NAME, count, width / 2, (height - 7 * step) / 2, step, () => ink, 0.34)[i]
    return { x, y, r }
  }

  /** Out of the number, in every direction. */
  function out() {
    const turn = Math.random() * 6.3
    const speed = (500 + Math.random() * 900) * size
    return { x: width / 2, y: top + 3.5 * step, vx: Math.cos(turn) * speed, vy: Math.sin(turn) * speed * 0.7 }
  }

  // The window or the theme changed. The next step of the dance would do it for the cat, but not for the number.
  $effect(() => {
    void [width, height, tall, ink]
    if (!width || leaving) return
    if (still) {
      stage = 3
      told = true
      digits.aim(number())
      cat.aim(cats())
      digits.still()
      cat.still()
      draw(0, 0)
    } else if (stage) digits.aim(number(), 260)
  })

  $effect(() => {
    if (!leaving) return
    told = false
    digits.fall()
    cat.fall()
    if (still) sized(canvas)
  })

  $effect(() => {
    if (told) start.focus()
  })

  function next(t: number) {
    if (!stage) {
      stage = 1
      const beads = Array.from({ length: count }, (_, i) => before(i))
      digits.aim(number(), 200, (i) => beads[i])
      const k = clamp(Math.min(width / 1120, height / 820), 0.5, 1.4)
      for (const [when, x, y, shape, colors, wide] of show) works.launch({ x: (x * width) / 1120, y: (y * height) / 820, at: when - works.climb, shape, colors: [...colors], size: wide * k }, height)
    } else if (stage === 1 && t > 1.15) {
      stage = 2
      digits.aim(number(), 260)
      for (const dot of digits.dots) Object.assign(dot, { vx: dot.vx + (dot.tx - width / 2) * 5, vy: dot.vy - (520 + Math.random() * 260) * size })
      works.burst(t, { x: width / 2, y: top + 3.5 * step, shape: 'ring', colors: party.slice(0, 3), size: 210 * size })
      if (heard()) play.success()
    } else if (stage === 2 && t > 1.3) {
      stage = 3
      cat.aim(cats(), 70, out)
      told = true
    } else if (stage === 3 && t > 2.1) {
      const now = Math.floor((t - 2.1) / (BEAT / 2)) % dance.length
      if (now !== at) {
        at = now
        cat.aim(cats(), 560)
      }
    }
  }

  function draw(t: number, dt: number) {
    const { pen, w, h } = sized(canvas)
    if (!w || !h) return
    if (!still && !leaving) next(t)
    if (leaving) gone += dt
    const seen = Math.max(0, 1 - gone / 0.45)
    if (!seen) return
    works.ripple(pen, t, w, h, ink)
    works.draw(pen, t)
    pen.globalAlpha = seen
    if (cat.dots.length) shade(pen)
    digits.draw(pen, dt)
    cat.draw(pen, dt)
    pen.globalAlpha = 1
  }

  /** Its shadow, darker the closer the feet are. */
  function shade(pen: CanvasRenderingContext2D) {
    const low = cat.dots.reduce((low, dot) => Math.max(low, dot.y), 0)
    const near = Math.max(0, 1 - Math.abs(ground - low) / (130 * size))
    const r = 120 * size
    const dark = pen.createRadialGradient(0, 0, 0, 0, 0, r)
    dark.addColorStop(0, `rgb(0 0 0 / ${(isDark() ? 0.6 : 0.26) * near})`)
    dark.addColorStop(1, 'rgb(0 0 0 / 0)')
    pen.save()
    pen.translate(width / 2, ground + 4)
    pen.scale(1, 0.16)
    pen.fillStyle = dark
    pen.fillRect(-r, -r, r * 2, r * 2)
    pen.restore()
  }

  onMount(() => (prefersReducedMotion.current ? undefined : loop(draw)))
</script>

<section class={['party', { told }]} bind:clientWidth={width} bind:clientHeight={height} data-tauri-drag-region>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <div class="words" style:top="{ground + 44 * Math.min(1, size)}px" bind:clientHeight={tall} inert={!told}>
    <h1>{t('Updated to {version}', { version })}</h1>
    {#if brief}<p>{brief[language.now]}</p>{/if}
    <div class="keys">
      <button class="button main" bind:this={start} onclick={onstart}>{t('Start using it')}</button>
      <button class="button" onclick={onnews}>{t("See what's new")}</button>
    </div>
  </div>
</section>

<style>
  .party {
    position: fixed;
    inset: 0;
    z-index: 1;
    overflow: hidden;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  .words {
    position: absolute;
    inset-inline: 0;
    display: grid;
    gap: 6px;
    justify-items: center;
    padding: 0 20px;
    text-align: center;
  }

  .words > * {
    opacity: 0;
    transform: translateY(12px);
    transition: opacity 320ms var(--ease-out), transform 320ms var(--ease-out);
  }

  .told .words > * {
    opacity: 1;
    transform: none;
  }

  .told .words > :nth-child(2) {
    transition-delay: 60ms;
  }

  .told .words > :nth-child(3) {
    transition-delay: 120ms;
  }

  h1 {
    font-size: 26px;
  }

  p {
    color: var(--quiet);
    font-size: 15px;
    text-wrap: balance;
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
    margin-top: 14px;
  }

  @media (max-height: 620px) {
    h1 {
      font-size: 21px;
    }

    .keys {
      margin-top: 6px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .words > * {
      transition: none;
    }
  }
</style>
