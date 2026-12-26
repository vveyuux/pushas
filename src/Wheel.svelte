<script lang="ts">
  import { untrack } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Segments from './Segments.svelte'
  import { play, setKit, sound } from './sound.svelte'
  import { isDark, style } from './theme.svelte'

  /** A ribbed wheel you push sideways, like the volume of a pocket radio. */
  let { open, value, label, onchange }: { open: boolean; value: number; label: string; onchange: (value: number) => void } = $props()

  const MOST = 10
  const NOTCH = 17 // how far it is pushed for one step
  const RADIUS = 100
  const RIB = ((NOTCH / RADIUS) * 2) / 3
  const [WIDTH, HEIGHT] = [188, 68]

  let canvas: HTMLCanvasElement
  let at = $state(0) // where the wheel is, between two steps while it turns
  let speed = 0 // in steps per second
  let held: { x: number; from: number; time: number } | undefined
  let heard = 0 // the step of the last tick
  let mute = true // winding up is silent
  let frame = 0
  let last = 0

  const within = (n: number) => Math.min(MOST, Math.max(0, n))

  function set(next: number) {
    next = within(Math.round(next))
    if (next !== value) onchange(next)
    mute = false
    wake()
  }

  // Opening winds it up from silent.
  $effect(() => {
    if (!open) return
    untrack(() => {
      at = speed = 0
      heard = value
      mute = true
      wake()
    })
  })

  $effect(() => {
    void [style.look, isDark()]
    untrack(wake)
  })

  // The color of the music has come in.
  $effect(() => {
    const page = document.documentElement
    const blended = (e: TransitionEvent) => e.target === page && wake()
    page.addEventListener('transitionend', blended)
    return () => page.removeEventListener('transitionend', blended)
  })

  function wake() {
    if (frame || !canvas) return
    last = performance.now()
    frame = requestAnimationFrame(run)
  }
  $effect(() => () => cancelAnimationFrame(frame))

  function run(time: number) {
    const dt = Math.min(Math.max(0, time - last), 32) / 1000
    last = time
    if (!held) {
      speed += ((value - at) * 420 - speed * 27) * dt
      at += speed * dt
      if (prefersReducedMotion.current || (Math.abs(value - at) < 0.003 && Math.abs(speed) < 0.03)) {
        at = value
        speed = 0
      }
    }
    // One tick for every step that goes by, so a flick rattles.
    const step = within(Math.round(at))
    if (step !== heard && !mute) play.tick(step + 1)
    if (!mute || at === value) heard = step
    draw()
    frame = held || at !== value ? requestAnimationFrame(run) : 0
  }

  function draw() {
    const scale = window.devicePixelRatio
    if (canvas.width !== WIDTH * scale) [canvas.width, canvas.height] = [WIDTH * scale, HEIGHT * scale]
    const pen = canvas.getContext('2d')!
    const dark = isDark()
    const shade = (x: number, y: number, stops: string[]) => {
      const gradient = pen.createLinearGradient(0, 0, x, y)
      stops.forEach((color, i) => gradient.addColorStop(i / (stops.length - 1), color))
      pen.fillStyle = gradient
      pen.fillRect(0, 0, WIDTH, HEIGHT)
    }
    const bar = (x: number, y: number, width: number) => {
      pen.beginPath()
      pen.roundRect(x - width / 2, y, width, HEIGHT - y * 2, 3)
      pen.fill()
    }
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    shade(WIDTH, 0, dark ? ['#0b0b0d', '#2c2c32', '#4b4b53', '#2c2c32', '#0b0b0d'] : ['#8f8f9a', '#d8d8df', '#f8f8fb', '#d8d8df', '#8f8f9a'])

    for (let rib = -26; rib <= 26; rib++) {
      const angle = rib * RIB + ((at - MOST / 2) * NOTCH) / RADIUS
      if (Math.abs(angle) > 1.5) continue
      const x = WIDTH / 2 + Math.sin(angle) * RADIUS
      const facing = Math.cos(angle)
      const width = 5 * facing
      if (rib) {
        pen.fillStyle = dark ? `rgb(0 0 0 / ${0.6 * facing + 0.15})` : `rgb(60 60 75 / ${0.42 * facing + 0.1})`
        bar(x, 5, width)
        pen.fillStyle = `rgb(255 255 255 / ${(dark ? 0.2 : 0.95) * facing})`
        pen.fillRect(x + width / 2, 8, 1.2 * facing, HEIGHT - 16)
        continue
      }
      // The one with the light in it shows how far the wheel is turned.
      pen.save()
      pen.shadowColor = pen.fillStyle = getComputedStyle(canvas).getPropertyValue('--tint')
      pen.shadowBlur = 20 * scale
      bar(x, 7, width)
      pen.restore()
      pen.fillStyle = 'rgb(255 255 255 / 0.3)'
      bar(x, 7, width)
    }
    shade(0, HEIGHT, ['rgb(0 0 0 / 0.34)', 'rgb(0 0 0 / 0)', 'rgb(0 0 0 / 0)', 'rgb(0 0 0 / 0)', 'rgb(0 0 0 / 0.3)'])
  }

  function grab(event: PointerEvent & { currentTarget: HTMLElement }) {
    event.currentTarget.setPointerCapture(event.pointerId)
    held = { x: event.clientX, from: at, time: event.timeStamp }
    speed = 0
    set(at)
  }

  function push(event: PointerEvent) {
    if (!held) return
    const to = held.from + (event.clientX - held.x) / NOTCH
    const next = within(to) + (to - within(to)) * 0.22 // gives a little at the ends
    const passed = Math.max(1, event.timeStamp - held.time) / 1000
    speed = speed * 0.4 + ((next - at) / passed) * 0.6
    held.time = event.timeStamp
    at = next
    set(at)
  }

  /** It rolls on as fast as it was pushed. */
  function release(event: PointerEvent) {
    if (!held) return
    if (event.timeStamp - held.time > 80) speed = 0
    held = undefined
    speed = Math.min(60, Math.max(-60, speed))
    set(at + speed * 0.07)
  }

  let rolled = 0
  function roll(event: WheelEvent) {
    event.preventDefault()
    rolled += Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : -event.deltaY
    if (Math.abs(rolled) < 30) return
    set(value + Math.sign(rolled))
    rolled = 0
  }

  function key(event: KeyboardEvent) {
    const next = { ArrowUp: value + 1, ArrowRight: value + 1, ArrowDown: value - 1, ArrowLeft: value - 1, Home: 0, End: MOST }[event.key]
    if (next === undefined) return
    event.preventDefault()
    set(next)
  }
</script>

<div class={['wheel', { open }]} inert={!open}>
  <div class="screen" aria-hidden="true">
    {#each String(value) as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={24} />{/each}
  </div>
  <div class="lights" aria-hidden="true">
    {#each { length: MOST }, i}<i class={{ on: i + 0.5 < at }}></i>{/each}
  </div>
  <div
    class="bed"
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={MOST}
    aria-valuenow={value}
    onpointerdown={grab}
    onpointermove={push}
    onpointerup={release}
    onpointercancel={release}
    onwheel={roll}
    onkeydown={key}
  >
    <canvas bind:this={canvas}></canvas>
  </div>
  <Segments
    label={t('Sound style')}
    options={[
      { name: t('Amp'), value: 'amp' },
      { name: t('Click'), value: 'click' },
      { name: t('Wood'), value: 'wood' },
    ]}
    value={sound.kit}
    onpick={setKit}
  />
</div>

<style>
  /* Grows out of the settings button it floats over. */
  .wheel {
    position: absolute;
    right: 0;
    bottom: calc(100% + 10px);
    z-index: 5;
    display: grid;
    gap: 15px;
    justify-items: center;
    padding: 18px 20px 20px;
    border-radius: 24px;
    background: var(--card) var(--sheet);
    box-shadow: var(--float);
    opacity: 0;
    visibility: hidden;
    transform: translateY(6px) scale(0.92);
    transform-origin: calc(100% - 28px) calc(100% + 38px);
    transition: opacity 200ms var(--ease-out), transform 200ms var(--ease-out), visibility 0s 200ms;
  }

  .open {
    opacity: 1;
    visibility: visible;
    transform: none;
    transition-delay: 0s;
  }

  .screen {
    display: flex;
    gap: 5px;
    justify-content: center;
    width: 58px;
    padding: 8px 0;
  }

  .lights {
    display: flex;
    gap: 9.5px;
  }

  i {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 120ms ease, box-shadow 120ms ease;
  }

  .on {
    background: color-mix(in oklab, var(--tint) 82%, #fff);
    box-shadow: var(--led), 0 0 9px var(--tint);
  }

  .bed {
    padding: 9px;
    border-radius: 20px;
    background: light-dark(#c4c4ce, #101012);
    box-shadow: var(--well-shadow);
    cursor: grab;
    touch-action: none;
  }

  .bed:active {
    cursor: grabbing;
  }

  .wheel > :global(.group) {
    width: 100%;
  }

  .wheel > :global(.group label) {
    flex: 1;
    padding-inline: 0;
  }

  canvas {
    display: block;
    width: 188px;
    height: 68px;
    border-radius: 12px;
  }

  @media (prefers-reduced-motion: reduce) {
    .wheel {
      transform: none;
    }
  }
</style>
