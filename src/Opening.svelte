<script lang="ts">
  import { onMount, type Snippet } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { bead } from './gloss'
  import { spell } from './glyphs'
  import { t } from './i18n.svelte'
  import { isDark } from './theme.svelte'

  /** The dots of the opening screen. They spell `first` with one of `words` under it. */
  let {
    scene,
    first,
    words,
    room,
    joined,
    children,
  }: {
    scene: 'in' | 'welcome' | 'leaving'
    first: string
    words: { text: string; color: string }[]
    room: number // how tall the text under the dots is
    joined: boolean // the dots jump when this comes true
    children: Snippet<[number]>
  } = $props()

  type Rgb = [number, number, number]
  type Dot = { x: number; y: number; vx: number; vy: number; tx: number; ty: number; color: Rgb; goal: Rgb; size: number; wait: number; column: number }

  // Sorted by column, so a word turns into the next one without its dots crossing.
  function sorted(text: string) {
    const word = spell(text)
    word.dots.sort((a, b) => a.column - b.column || a.row - b.row)
    return word
  }

  /** Any CSS color as numbers, so it can fade. */
  const probe = Object.assign(document.createElement('canvas'), { width: 1, height: 1 }).getContext('2d', { willReadFrequently: true })!
  function rgb(color: string) {
    probe.fillStyle = color
    probe.fillRect(0, 0, 1, 1)
    return [...probe.getImageData(0, 0, 1, 1).data.slice(0, 3)] as Rgb
  }

  const name = $derived(sorted(first))
  const spelled = $derived(words.map(({ text, color }) => ({ word: sorted(text), color: rgb(color) })))

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)
  let turn = $state(0) // which word is showing
  let visible = $state(document.visibilityState)

  const small = $derived(room > 230)
  const wide = $derived(Math.max(38, name.width, ...spelled.map((s) => s.word.width))) // 38 is PUSH AS
  const step = $derived(Math.min(small ? 400 : 620, width * 0.8, height * (small ? 0.45 : 0.95)) / wide)
  const top = $derived(scene === 'in' ? (height - 7 * step) / 2 : Math.max(30, (height - 17 * step - room) / 2))
  const ink = $derived<Rgb>(isDark() ? [241, 241, 243] : [28, 28, 30])

  let upper: Dot[] = []
  let lower: Dot[] = []
  let size = 0 // of the dots right now, follows `step`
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

    for (let i = 0; i < Math.max(upper.length, name.dots.length); i++) {
      const { column, row } = name.dots[Math.floor((i * name.dots.length) / Math.max(upper.length, name.dots.length))]
      const tx = edge + (column + 0.5) * step
      const ty = top + (row + 0.5) * step
      // They start out scattered, as if the background dots woke up.
      upper[i] ??= {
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
      Object.assign(upper[i], { tx, ty, goal: ink })
    }

    if (scene === 'welcome') {
      const { word, color } = spelled[turn % spelled.length]
      const most = Math.max(lower.length, ...spelled.map((s) => s.word.dots.length))
      const start = (width - word.width * step) / 2
      for (let i = 0; i < most; i++) {
        const { column, row } = word.dots[Math.floor((i * word.dots.length) / most)]
        const tx = start + (column + 0.5) * step
        const ty = top + (row + 10.5) * step
        const from = upper[Math.floor((i * upper.length) / most)]
        lower[i] ??= { ...from, x: still ? tx : from.x, y: still ? ty : from.y, vx: 0, vy: 0, size: 0, wait: 0, color: [...ink] }
        Object.assign(lower[i], { tx, ty, goal: color })
      }
    }
    wake()
  })

  $effect(() => {
    if (scene !== 'leaving') return
    left = performance.now()
    for (const dot of [...upper, ...lower]) {
      dot.vx = (Math.random() - 0.5) * 260
      dot.vy = -Math.random() * 320
    }
    wake()
  })

  let was = false
  $effect(() => {
    if (joined && !was && !prefersReducedMotion.current) {
      for (const dot of lower) {
        dot.vx += (dot.tx - width / 2) * (3 + Math.random() * 6)
        dot.vy += (Math.random() - 0.5) * 1100
      }
      wake()
    }
    was = joined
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

    size += (step - size) * (size && !still ? 1 - Math.exp(-dt / 0.14) : 1)
    if (Math.abs(step - size) > 0.02) moving = true

    const scale = window.devicePixelRatio
    const pen = canvas.getContext('2d')!
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)

    for (const dot of [...upper, ...lower]) {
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
      const r = size * 0.34 * (0.25 + 0.75 * dot.size)
      pen.arc(dot.x, dot.y, r, 0, 7)
      pen.fill()
      pen.drawImage(bead(), dot.x - r, dot.y - r, r * 2, r * 2)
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
    if (scene !== 'welcome' || visible !== 'visible' || words.length < 2) return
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
    {@render children(top + 17 * step + (small ? 30 : 44))}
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
</style>
