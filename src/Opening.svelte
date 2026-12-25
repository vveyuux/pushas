<script lang="ts">
  import { onMount } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { spell } from './glyphs'
  import { t } from './i18n.svelte'
  import { isDark } from './theme.svelte'

  let { scene, again, onstart }: { scene: 'in' | 'welcome' | 'leaving'; again: boolean; onstart: () => void } = $props()

  type Rgb = [number, number, number]
  type Dot = { x: number; y: number; vx: number; vy: number; tx: number; ty: number; color: Rgb; goal: Rgb; size: number; wait: number; column: number }

  const name = spell('PUSH AS')
  const words: { word: ReturnType<typeof spell>; color: Rgb }[] = [
    { word: spell('WORK'), color: [61, 109, 242] },
    { word: spell('HOME'), color: [31, 163, 122] },
    { word: spell('YOU'), color: [217, 71, 143] },
    { word: spell('CLIENT'), color: [143, 91, 234] },
  ]
  // Sorted by column, so a word turns into the next one without its dots crossing.
  for (const { word } of words) word.dots.sort((a, b) => a.column - b.column || a.row - b.row)
  const most = Math.max(...words.map((w) => w.word.dots.length))

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)
  let turn = $state(0) // which word is showing
  let visible = $state(document.visibilityState)

  const step = $derived(Math.min(620, width * 0.8, height * 0.95) / name.width)
  const top = $derived(scene === 'in' ? (height - 7 * step) / 2 : Math.max(30, (height - 17 * step - 230) / 2))
  const ink = $derived<Rgb>(isDark() ? [241, 241, 243] : [28, 28, 30])

  let first: Dot[] = []
  let second: Dot[] = []
  let frame = 0
  let last = 0
  let born = 0
  let left = 0 // when the dots were let go
  const pointer = { x: -1e4, y: -1e4 }

  $effect(() => {
    if (!width || !height || scene === 'leaving') return
    canvas.width = width * window.devicePixelRatio
    canvas.height = height * window.devicePixelRatio
    const still = prefersReducedMotion.current
    const edge = (width - name.width * step) / 2

    name.dots.forEach(({ column, row }, i) => {
      const tx = edge + (column + 0.5) * step
      const ty = top + (row + 0.5) * step
      // They start out scattered, as if the background dots woke up.
      first[i] ??= {
        x: still ? tx : Math.random() * width,
        y: still ? ty : Math.random() * height,
        vx: 0,
        vy: 0,
        tx,
        ty,
        color: [...ink],
        goal: ink,
        size: 0,
        wait: column * 4,
        column,
      }
      Object.assign(first[i], { tx, ty, goal: ink })
    })

    if (scene === 'welcome') {
      const { word, color } = words[turn % words.length]
      const start = (width - word.width * step) / 2
      for (let i = 0; i < most; i++) {
        const { column, row } = word.dots[Math.floor((i * word.dots.length) / most)]
        const tx = start + (column + 0.5) * step
        const ty = top + (row + 10.5) * step
        const from = first[Math.floor((i * first.length) / most)]
        second[i] ??= { ...from, x: still ? tx : from.x, y: still ? ty : from.y, vx: 0, vy: 0, size: 0, wait: 0, color: [...ink] }
        Object.assign(second[i], { tx, ty, goal: color })
      }
    }
    wake()
  })

  $effect(() => {
    if (scene !== 'leaving') return
    left = performance.now()
    for (const dot of [...first, ...second]) {
      dot.vx = (Math.random() - 0.5) * 260
      dot.vy = -Math.random() * 320
    }
    wake()
  })

  function wake() {
    if (frame) return
    last = performance.now()
    frame = requestAnimationFrame(draw)
  }

  function draw(time: number) {
    born ||= time
    const dt = Math.min(Math.max(0, time - last), 32) / 1000
    last = time
    const still = prefersReducedMotion.current
    const leaving = scene === 'leaving'
    const slow = scene === 'in' && time - born > 1500 // still loading: breathe
    let moving = leaving || slow

    const scale = window.devicePixelRatio
    const pen = canvas.getContext('2d')!
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)

    for (const dot of [...first, ...second]) {
      if (time - born < dot.wait) {
        moving = true
        continue
      }
      if (leaving && !still) {
        dot.vy += 2600 * dt
      } else if (still) {
        dot.x = dot.tx
        dot.y = dot.ty
      } else {
        dot.vx += ((dot.tx - dot.x) * 260 - dot.vx * 24) * dt
        dot.vy += ((dot.ty - dot.y) * 260 - dot.vy * 24) * dt
        const dx = dot.x - pointer.x
        const dy = dot.y - pointer.y
        const away = Math.hypot(dx, dy) || 1
        if (away < 90) {
          const push = (1 - away / 90) * 9000 * dt
          dot.vx += (dx / away) * push
          dot.vy += (dy / away) * push
        }
      }
      dot.x += dot.vx * dt
      dot.y += dot.vy * dt
      const ease = still ? 1 : 1 - Math.exp(-dt / 0.14)
      dot.size += (1 - dot.size) * ease
      for (const i of [0, 1, 2]) dot.color[i] += (dot.goal[i] - dot.color[i]) * ease
      if (Math.abs(dot.vx) + Math.abs(dot.vy) > 1 || dot.size < 0.99) moving = true

      pen.globalAlpha = leaving
        ? Math.max(0, 1 - (time - left) / 480)
        : slow && !still
          ? 0.65 + 0.35 * Math.sin(time / 260 - dot.column * 0.3)
          : Math.min(1, dot.size * 1.4)
      pen.fillStyle = `rgb(${dot.color.map(Math.round).join(' ')})`
      pen.beginPath()
      pen.arc(dot.x, dot.y, step * 0.34 * (0.25 + 0.75 * dot.size), 0, 7)
      pen.fill()
    }
    frame = moving ? requestAnimationFrame(draw) : 0
  }

  function follow(event: PointerEvent) {
    pointer.x = event.clientX
    pointer.y = event.clientY
    wake()
  }

  // Counts from when a word shows up, so each one stays equally long. A hidden window waits.
  $effect(() => {
    if (scene !== 'welcome' || visible !== 'visible') return
    void turn
    const timer = setTimeout(() => turn++, 2400)
    return () => clearTimeout(timer)
  })

  onMount(() => () => cancelAnimationFrame(frame))
</script>

<svelte:window onpointermove={follow} />
<svelte:document bind:visibilityState={null, (now) => (visible = now)} onpointerleave={() => (pointer.x = -1e4)} />

<div class={['opening', scene]} bind:clientWidth={width} bind:clientHeight={height} data-tauri-drag-region>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  {#if scene === 'in'}
    <p class="hidden" role="status">{t('Opening PushAs')}</p>
  {:else if scene === 'welcome'}
    <section style:top="{top + 17 * step + 44}px">
      <h1>{t('Give every repo its own account')}</h1>
      <p>{t('Git then commits and pushes as that account, from any terminal or editor.')}</p>
      <button class="button main" onclick={onstart}>{again ? t('Go to your repos') : t('Add your first account')}</button>
    </section>
  {/if}
</div>

<style>
  .opening {
    position: fixed;
    inset: 0;
    z-index: 1;
    overflow: hidden;
  }

  .leaving {
    pointer-events: none;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  .hidden {
    position: absolute;
    opacity: 0;
  }

  section {
    position: absolute;
    right: 24px;
    left: 24px;
    display: grid;
    justify-items: center;
    gap: 10px;
    text-align: center;
  }

  h1 {
    font-size: clamp(24px, 4vw, 34px);
    line-height: 1.15;
    letter-spacing: -0.025em;
    text-wrap: balance;
  }

  p {
    max-width: 380px;
    color: var(--quiet);
    font-size: 16px;
    text-wrap: balance;
  }

  .button {
    margin-top: 12px;
    padding: 11px 22px;
    font-size: 15px;
  }

  /* The words settle first, then the text, then the button. */
  section > * {
    animation: arrive 420ms var(--ease-out) backwards;
  }

  h1:lang(th) {
    line-height: 1.4;
  }

  h1 {
    animation-delay: 450ms;
  }

  section p {
    animation-delay: 530ms;
  }

  section .button {
    animation-delay: 610ms;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    section > * {
      animation: none;
    }
  }
</style>
