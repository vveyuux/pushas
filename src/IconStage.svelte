<script lang="ts">
  import { onMount } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { drawDot, drawFace, iconDots, type Icon } from './icons'
  import { isDark } from './theme.svelte'

  let { icon, picks }: { icon: Icon; picks: number } = $props()

  const GRID = 22
  const WAVE = 1100

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)

  // Icons are drawn on a 1024 grid, their face is 824 of it.
  const low = $derived(width < 520 ? 22 : 0) // leaves room for the title above it
  const zoom = $derived(Math.min(176, (height - low * 2) * 0.74) / 824)
  const middle = $derived(height / 2 + low)

  let goals: ReturnType<typeof iconDots> = []
  let dots: ((typeof goals)[0] & { vx: number; vy: number })[] = []
  let faces: { icon: Icon; shown: number }[] = []
  let lift = 0 // the whole icon hops when it is picked
  let speed = 0
  let sent = -1e9 // when the last wave left the icon
  let frame = 0
  let last = 0
  const pointer = { x: -1e5, y: -1e5 }

  $effect(() => {
    goals = iconDots(icon)
    // The first time, they shoot up from the bottom of the icon.
    if (!dots.length) dots = goals.map((goal) => ({ ...goal, x: 512, y: 860, r: 0, vx: 0, vy: 0 }))
    if (faces.at(-1)?.icon !== icon) faces.push({ icon, shown: faces.length ? 0 : 1 })
    wake()
  })

  $effect(() => {
    void picks
    if (prefersReducedMotion.current) return
    sent = performance.now()
    speed = -190
    dots.forEach((dot, i) => (dot.vy -= 500 + 260 * Math.floor(i / 5)))
    wake()
  })

  $effect(() => {
    if (!width || !height) return
    void isDark()
    canvas.width = width * window.devicePixelRatio
    canvas.height = height * window.devicePixelRatio
    wake()
  })

  function wake() {
    if (frame) return
    last = performance.now()
    frame = requestAnimationFrame(draw)
  }

  function draw(time: number) {
    const still = prefersReducedMotion.current
    const dt = Math.min(Math.max(0, time - last), 32) / 1000
    const ease = still ? 1 : 1 - Math.exp(-dt / 0.07)
    last = time
    const wave = (time - sent) / WAVE
    let moving = wave < 1

    const pen = canvas.getContext('2d')!
    const scale = window.devicePixelRatio
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)

    pen.fillStyle = getComputedStyle(canvas).color
    const crest = Math.max(0, wave) * (width / 2 + 60)
    for (let x = (width / 2) % GRID; x < width; x += GRID) {
      for (let y = (height / 2) % GRID; y < height; y += GRID) {
        const far = Math.hypot(x - width / 2, y - middle)
        const up = wave < 1 ? Math.exp(-(((far - crest) / 30) ** 2)) * (1 - wave) : 0
        pen.globalAlpha = 0.12 + up * 0.75
        pen.beginPath()
        pen.arc(x, y, 1.1 + up * 4, 0, 7)
        pen.fill()
      }
    }

    speed += (-lift * 260 - speed * 17) * dt
    lift += speed * dt
    if (Math.abs(lift) + Math.abs(speed) > 0.3) moving = true
    pen.translate(width / 2, middle + lift)
    pen.scale(zoom, zoom)
    pen.translate(-512, -512)

    for (const face of faces) {
      face.shown = 1 - face.shown < 0.01 ? 1 : face.shown + (1 - face.shown) * ease
      if (face.shown < 1) moving = true
    }
    faces = faces.slice(Math.max(0, faces.findLastIndex((face) => face.shown === 1)))
    faces.forEach((face, i) => {
      pen.globalAlpha = face.shown
      if (!i) {
        pen.shadowColor = 'rgb(0 0 0 / 0.3)'
        pen.shadowBlur = 26 * scale
        pen.shadowOffsetY = 10 * scale
      }
      drawFace(pen, face.icon)
      pen.shadowColor = 'transparent'
    })

    pen.globalAlpha = 1
    dots.forEach((dot, i) => {
      const goal = goals[i]
      if (still) Object.assign(dot, { x: goal.x, y: goal.y, vx: 0, vy: 0 })
      else {
        dot.vx += ((goal.x - dot.x) * 210 - dot.vx * 17) * dt
        dot.vy += ((goal.y - dot.y) * 210 - dot.vy * 17) * dt
        const dx = dot.x - pointer.x
        const dy = dot.y - pointer.y
        const away = Math.hypot(dx, dy) || 1
        if (away < 260) {
          const push = (1 - away / 260) * 26000 * dt
          dot.vx += (dx / away) * push
          dot.vy += (dy / away) * push
        }
        dot.x += dot.vx * dt
        dot.y += dot.vy * dt
      }
      dot.r += (goal.r - dot.r) * ease
      dot.color = dot.color.map((part, n) => part + (goal.color[n] - part) * ease)
      if (Math.abs(dot.vx) + Math.abs(dot.vy) > 3 || Math.abs(goal.r - dot.r) > 0.3) moving = true
      drawDot(pen, dot)
    })
    frame = moving ? requestAnimationFrame(draw) : 0
  }

  /** Dots move out of the pointer's way. */
  function dodge(event: PointerEvent) {
    pointer.x = (event.offsetX - width / 2) / zoom + 512
    pointer.y = (event.offsetY - middle) / zoom + 512
    wake()
  }

  function calm() {
    pointer.x = -1e5
    wake()
  }

  onMount(() => () => cancelAnimationFrame(frame))
</script>

<div bind:clientWidth={width} bind:clientHeight={height}>
  <canvas bind:this={canvas} aria-hidden="true" onpointermove={dodge} onpointerleave={calm}></canvas>
</div>

<style>
  div {
    position: absolute;
    inset: 0;
  }

  canvas {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
