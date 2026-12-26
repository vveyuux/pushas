<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import { paint, TONES, turned } from './color'
  import { t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'

  let {
    open,
    hue,
    tone,
    label = t('Shade'),
    zero = 0,
    up = false,
    onchange,
  }: {
    open: boolean
    hue: number
    tone: number // 1 to 11
    label?: string
    /** The tone that reads as 0. */
    zero?: number
    /** Opens above the button instead of below. */
    up?: boolean
    onchange: (tone: number) => void
  } = $props()

  let dial: HTMLElement
  let turning = $state(false)

  // One value turns the hand and lights the marks, so they can't drift apart.
  // Opening winds it up from the lightest shade, closing winds it back.
  const at = new Tween(1, { easing: cubicOut })
  let wasOpen = false
  $effect(() => {
    const duration = prefersReducedMotion.current ? 0 : open === wasOpen ? 110 : open ? 420 : 200
    wasOpen = open
    at.set(open ? tone : 1, { duration })
  })

  function set(next: number) {
    next = Math.min(TONES, Math.max(1, Math.round(next)))
    if (next === tone) return
    onchange(next)
    play.tick(next) // after, so a new volume is heard right away
  }

  function turn(event: PointerEvent) {
    if (!turning) return
    const box = dial.getBoundingClientRect()
    const x = event.clientX - box.left - box.width / 2
    const y = event.clientY - box.top - box.height / 2
    const degrees = (Math.atan2(x, -y) * 180) / Math.PI
    // The gap at the bottom belongs to neither end.
    if (Math.abs(degrees) < 150) set(degrees / 22.5 + (TONES + 1) / 2)
  }

  function grab(event: PointerEvent) {
    dial.setPointerCapture(event.pointerId)
    turning = true
  }

  let rolled = 0
  function wheel(event: WheelEvent) {
    event.preventDefault()
    rolled += event.deltaY
    if (Math.abs(rolled) < 30) return
    set(tone + Math.sign(rolled))
    rolled = 0
  }

  function key(event: KeyboardEvent) {
    const next = { ArrowUp: tone + 1, ArrowRight: tone + 1, ArrowDown: tone - 1, ArrowLeft: tone - 1, Home: 1, End: TONES }[event.key]
    if (next === undefined) return
    event.preventDefault()
    set(next)
  }
</script>

<div class={['knob', { open, up }]} style:--color={paint(hue, tone)} inert={!open}>
  <div class="face">
    {#each { length: TONES }, i}
      <button
        type="button"
        class={['tick', { on: i + 0.5 < at.current }]}
        tabindex="-1"
        aria-hidden="true"
        style:--at="{turned(i + 1)}deg"
        style:--shade={paint(hue, i + 1)}
        onclick={() => set(i + 1)}
      ></button>
    {/each}
    <div
      class="dial"
      bind:this={dial}
      role="slider"
      tabindex="0"
      aria-label={label}
      aria-valuemin={1 - zero}
      aria-valuemax={TONES - zero}
      aria-valuenow={tone - zero}
      onpointerdown={grab}
      onpointermove={turn}
      onpointerup={() => (turning = false)}
      onpointercancel={() => (turning = false)}
      onwheel={wheel}
      onkeydown={key}
    >
      <span class="hand" style:transform="rotate({turned(at.current)}deg)"><i></i></span>
    </div>
  </div>
  <div class="screen" aria-hidden="true">
    {#each String(tone - zero).padStart(2, ' ') as digit, i (i)}<Letter label={digit} color="#1c1c1e" size={24} />{/each}
  </div>
</div>

<style>
  /* Floats over the form and grows out of the Shade button, so nothing else moves. */
  .knob {
    position: absolute;
    top: calc(100% + 10px);
    right: 0;
    z-index: 5;
    display: grid;
    justify-items: center;
    width: 244px;
    padding: 12px 0 14px;
    border-radius: 20px;
    background: linear-gradient(
      color-mix(in oklab, var(--color) 26%, var(--card)),
      color-mix(in oklab, var(--color) 9%, var(--card))
    );
    box-shadow: 0 0 0 1px var(--edge), 0 18px 44px rgb(20 20 22 / 0.34);
    opacity: 0;
    visibility: hidden;
    transform: translateY(-6px) scale(0.92);
    transform-origin: calc(100% - 74px) -28px;
    transition: opacity 200ms var(--ease-out), transform 200ms var(--ease-out), visibility 0s 200ms;
  }

  .up {
    top: auto;
    bottom: calc(100% + 10px);
    transform: translateY(6px) scale(0.92);
    transform-origin: calc(100% - 28px) calc(100% + 38px);
  }

  .open {
    opacity: 1;
    visibility: visible;
    transform: none;
    transition-delay: 0s;
  }

  .face {
    position: relative;
    width: 200px;
    height: 176px;
  }

  .tick {
    position: absolute;
    top: 84px;
    left: 92px;
    width: 16px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    transform: rotate(var(--at)) translateY(-80px);
  }

  .tick::before {
    content: '';
    display: block;
    width: 4px;
    height: 13px;
    margin: auto;
    border-radius: 2px;
    background: var(--line);
    transition: background-color 90ms ease, transform 90ms ease;
  }

  .on::before {
    background: var(--shade);
    transform: scaleY(1.2);
  }

  .dial {
    position: absolute;
    top: 38px;
    left: 44px;
    width: 112px;
    height: 112px;
    border-radius: 50%;
    background:
      radial-gradient(circle, transparent 46px, rgb(28 28 30 / 0.1) 47px, transparent 49px),
      radial-gradient(circle, #fbfbfc 46px, transparent 46.5px),
      repeating-conic-gradient(#ffffff 0 2.5deg, #cfcfd5 2.5deg 5deg);
    box-shadow: 0 0 0 6px var(--color), 0 14px 26px rgb(28 28 30 / 0.28);
    cursor: grab;
    touch-action: none;
    transition: box-shadow 160ms ease;
  }

  .dial:active {
    cursor: grabbing;
  }

  .dial:focus-visible {
    outline-offset: 9px;
  }

  .hand {
    position: absolute;
    inset: 0;
  }

  .hand i {
    position: absolute;
    top: 17px;
    left: 50%;
    width: 13px;
    height: 13px;
    margin-left: -6.5px;
    border-radius: 50%;
    background: var(--color);
  }

  .screen {
    --unlit: rgb(28 28 30 / 0.09);
    display: flex;
    gap: 5px;
    margin-top: -8px;
    padding: 7px 12px;
    border-radius: 9px;
    background: #d9dfcb;
    box-shadow: inset 0 0 0 1.5px rgb(28 28 30 / 0.12);
  }

  @media (prefers-reduced-motion: reduce) {
    .knob {
      transform: none;
    }
  }
</style>
