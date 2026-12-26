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
    onchange,
  }: {
    open: boolean
    hue: number
    tone: number // 1 to 11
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
    play.tick(next)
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

<div class={['knob', { open }]} style:--color={paint(hue, tone)} inert={!open}>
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
      aria-label={t('Shade')}
      aria-valuemin={1}
      aria-valuemax={TONES}
      aria-valuenow={tone}
      onpointerdown={grab}
      onpointermove={turn}
      onpointerup={() => (turning = false)}
      onpointercancel={() => (turning = false)}
      onwheel={wheel}
      onkeydown={key}
    >
      <span class="metal"></span>
      <span class="hand" style:transform="rotate({turned(at.current)}deg)"><i></i></span>
    </div>
  </div>
  <div class="screen" aria-hidden="true">
    {#each String(tone) as digit, i (i)}<Letter label={digit} color="var(--color)" size={24} />{/each}
  </div>
</div>

<style>
  /* Floats over the form and grows out of the Shade button, so nothing else moves. */
  .knob {
    position: absolute;
    top: calc(100% + 10px);
    right: -10px;
    z-index: 5;
    display: grid;
    justify-items: center;
    width: 244px;
    padding: 12px 0 20px;
    border-radius: 24px;
    background: var(--card) var(--sheet);
    box-shadow: var(--float);
    opacity: 0;
    visibility: hidden;
    transform: translateY(-6px) scale(0.92);
    transform-origin: calc(100% - 84px) -28px;
    transition: opacity 200ms var(--ease-out), transform 200ms var(--ease-out), visibility 0s 200ms;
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
    width: 9px;
    height: 9px;
    margin: auto;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 90ms ease, box-shadow 90ms ease;
  }

  .on::before {
    background: var(--shade);
    box-shadow: var(--led), 0 0 8px var(--shade);
  }

  /* A turned piece of aluminum: the edge, and the face it is brushed on. */
  .dial {
    --top: light-dark(#ffffff, #62626b);
    --mid: light-dark(#ececf0, #45454d);
    --low: light-dark(#cbcbd3, #2a2a30);
    position: absolute;
    top: 32px;
    left: 38px;
    width: 124px;
    height: 124px;
    border-radius: 50%;
    background: linear-gradient(var(--top), var(--low));
    box-shadow: inset 0 1px 1px var(--hi), 0 0 0 9px var(--well), 0 0 0 10px var(--rim), 0 3px 3px var(--dusk), 0 22px 24px -4px light-dark(rgb(34 34 56 / 0.4), rgb(0 0 0 / 0.7));
    cursor: grab;
    touch-action: none;
  }

  .metal {
    position: absolute;
    inset: 9px;
    border-radius: 50%;
    background: conic-gradient(from 20deg, var(--mid), var(--top) 12%, var(--mid) 25%, var(--low) 38%, var(--mid) 50%, var(--top) 62%, var(--mid) 75%, var(--low) 88%, var(--mid));
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.16), inset 0 1px 2px var(--hi);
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
    top: 15px;
    left: 50%;
    width: 7px;
    height: 25px;
    margin-left: -3.5px;
    border-radius: 4px;
    background: var(--color);
    box-shadow: var(--led), 0 0 9px var(--color);
  }

  .screen {
    display: flex;
    gap: 5px;
    justify-content: center;
    width: 58px;
    margin-top: 4px;
    padding: 8px 0;
  }

  @media (prefers-reduced-motion: reduce) {
    .knob {
      transform: none;
    }
  }
</style>
