<script lang="ts">
  import { cubicInOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { t } from './i18n.svelte'
  import type { Record } from './records'
  import { music, place, play, push, seek, spin } from './sound.svelte'
  import { setFollow, style } from './theme.svelte'
  import Vinyl from './Vinyl.svelte'
  import Volume from './Volume.svelte'

  /** The player. Its record comes out of a sleeve, and a hand can turn it. `at` is from 0 to 1. */
  let { record, at, sleeve, cue = $bindable() }: { record: Record; at: number; sleeve: (id: string) => Element | null; cue?: number } = $props()

  const SIZE = 196
  const DEGREES = 200 // it turns this far in a second

  let vinyl = $state<Vinyl>()
  let flying = $state(false)

  /** From its sleeve to the player, and the same way back. */
  function carry(node: Element, { id }: { id: string }) {
    const from = sleeve(id)?.getBoundingClientRect()
    if (!from || prefersReducedMotion.current) return { duration: 0 }
    const to = node.getBoundingClientRect()
    const small = 92 / SIZE
    const x = from.left + from.width / 2 + 14 - to.left - to.width / 2
    const y = from.top + from.height / 2 - to.top - to.height / 2
    return {
      duration: 460,
      easing: cubicInOut,
      css: (t: number, u: number) => `opacity: ${Math.min(1, t * 5)}; transform: translate(${x * u}px, ${y * u - Math.sin(t * Math.PI) * 18}px) scale(${1 - (1 - small) * u})`,
    }
  }

  let held = $state(false)
  let last = 0 // the angle of the hand
  let turned = 0
  let moved = 0
  let since = 0
  let begun = 0
  let from = 0
  let rest: ReturnType<typeof setTimeout>

  function angle(e: PointerEvent) {
    const { left, top } = (e.currentTarget as Element).getBoundingClientRect()
    return (Math.atan2(e.clientY - top - SIZE / 2, e.clientX - left - SIZE / 2) * 180) / Math.PI
  }

  function grab(e: PointerEvent) {
    if (e.button || !e.isPrimary) return
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    held = true
    last = angle(e)
    begun = since = e.timeStamp
    turned = moved = 0
    from = place()
    push(0)
  }

  function move(e: PointerEvent) {
    if (!held) return
    const now = angle(e)
    const by = ((now - last + 540) % 360) - 180
    last = now
    turned += by
    moved += Math.abs(by)
    vinyl?.turn(by)
    cue = (((from + turned / DEGREES) % record.seconds) + record.seconds) % record.seconds
    push(((Math.abs(by) / Math.max(1, e.timeStamp - since)) * 1000) / DEGREES)
    since = e.timeStamp
    clearTimeout(rest)
    rest = setTimeout(push, 60, 0) // the hand is still
  }

  function drop(e: PointerEvent) {
    if (!held) return
    held = false
    clearTimeout(rest)
    if (e.type === 'pointerup' && moved < 4 && e.timeStamp - begun < 300) spin()
    else seek(cue ?? from)
    cue = undefined
  }
</script>

<div class={['deck', { on: music.on }]} style:--color={record.color}>
  <div class="platter" aria-hidden="true">
    {#key record.id}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class={['disc', { held }]}
        title={t('Press to play or stop, turn to wind')}
        in:carry={{ id: record.id }}
        out:carry={{ id: record.id }}
        onintrostart={() => (flying = true)}
        onintroend={() => (flying = false)}
        onpointerdown={grab}
        onpointermove={move}
        onpointerup={drop}
        onpointercancel={drop}
      >
        <Vinyl bind:this={vinyl} size={SIZE} {record} on={!flying} {held} />
      </div>
    {/key}
  </div>
  <i class="lamp"></i>
  <svg class={['arm', { down: music.on && !flying }]} style:--at={at} viewBox="0 0 44 190" width="44" height="190" aria-hidden="true">
    <circle class="base" cx="22" cy="24" r="20" />
    <g class="swing">
      <path class="weight" d="M22 3v9" />
      <path class="tube" d="M22 12v128l-6 14" />
      <path class="head" d="M15 156l-5 12" />
      <circle class="pin" cx="22" cy="24" r="8" />
    </g>
  </svg>
  <button
    class="key"
    role="switch"
    aria-checked={style.follow}
    aria-label={t('Change app color with each song')}
    title={t('Change app color with each song')}
    onclick={() => (play.flip(!style.follow), setFollow(!style.follow))}
  >
    <i class="glow"></i><i class="cap"><i class="eye"></i></i>
  </button>
  <Volume />
</div>

<style>
  .deck {
    position: relative;
    flex-shrink: 0;
    width: 300px;
    height: 236px;
    border-radius: 18px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--plate);
  }

  /* A well with a ring of dots around the record. */
  .platter {
    position: absolute;
    top: 10px;
    left: 10px;
    display: grid;
    place-items: center;
    width: 216px;
    height: 216px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .disc {
    grid-area: 1 / 1;
    z-index: 1;
    border-radius: 50%;
    cursor: grab;
    touch-action: none;
  }

  /* Its box is square, and the corners would lie over the key beside it. */
  .disc :global(.vinyl) {
    pointer-events: none;
  }

  .held {
    cursor: grabbing;
  }

  .lamp {
    position: absolute;
    top: 13px;
    right: 13px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 200ms ease, box-shadow 200ms ease;
  }

  .on .lamp {
    background: var(--bead), var(--color);
    box-shadow: var(--led), 0 0 10px var(--color);
  }

  /* Aluminum in a well. The eye lights up, then the light comes out from under the cap. */
  .key {
    --pop: cubic-bezier(0.34, 1.7, 0.5, 1);
    position: absolute;
    bottom: 7px;
    left: 7px;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .key::before,
  .key::after,
  .glow {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }

  .key::before {
    background: color-mix(in oklab, var(--color) 88%, #fff);
    opacity: 0;
    transform: scale(0.74);
    transition: transform 240ms ease-in, opacity 240ms ease-in;
  }

  .key[aria-checked='true']::before {
    opacity: 1;
    transform: none;
    transition: transform 520ms var(--pop) 110ms, opacity 160ms ease 110ms;
  }

  /* One ring that leaves the key. */
  .key::after {
    border: 2px solid var(--color);
    opacity: 0;
    pointer-events: none;
  }

  .key[aria-checked='true']::after {
    animation: leave 700ms var(--ease-out) 160ms;
  }

  @keyframes leave {
    from {
      opacity: 0.8;
    }
    to {
      opacity: 0;
      transform: scale(1.9);
    }
  }

  .glow {
    box-shadow: 0 0 14px 1px var(--color);
    opacity: 0;
    transition: opacity 260ms ease;
  }

  [aria-checked='true'] .glow {
    opacity: 0.75;
    transition-delay: 160ms;
  }

  .on [aria-checked='true'] .glow {
    animation: breathe 2.4s ease-in-out 700ms infinite;
  }

  @keyframes breathe {
    50% {
      opacity: 0.3;
    }
  }

  .cap {
    --top: light-dark(#ffffff, #8a8a95);
    --mid: light-dark(#ececf0, #5a5a64);
    --low: light-dark(#b9b9c4, #2c2c33);
    position: relative;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: conic-gradient(from 20deg, var(--mid), var(--top) 12%, var(--mid) 25%, var(--low) 38%, var(--mid) 50%, var(--top) 62%, var(--mid) 75%, var(--low) 88%, var(--mid));
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.35), inset 0 1px 2px var(--hi), 0 3px 4px var(--dusk);
    transition: transform 380ms var(--pop);
  }

  .key:active .cap {
    transform: scale(0.86);
    transition: transform 80ms ease-out;
  }

  .eye {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: inset 0 1px 1px var(--dusk);
  }

  .eye::after {
    content: '';
    display: block;
    height: 100%;
    border-radius: 50%;
    background: color-mix(in oklab, var(--color) 88%, #fff);
    box-shadow: 0 0 7px var(--color);
    transform: scale(0);
    transition: transform 160ms ease-in;
  }

  [aria-checked='true'] .eye::after {
    transform: none;
    transition: transform 420ms var(--pop) 30ms;
  }

  .arm {
    position: absolute;
    top: 20px;
    left: 234px;
    z-index: 2;
    overflow: visible;
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
    pointer-events: none;
    filter: drop-shadow(0 4px 3px var(--dusk));
  }

  .base {
    fill: var(--well);
    stroke: var(--rim);
  }

  .swing {
    transform-origin: 22px 24px;
    transform: rotate(13deg); /* off the record, clear of the volume */
    transition: transform 280ms var(--ease-out);
  }

  /* From the first groove to the last. */
  .down .swing {
    transform: rotate(calc(27.5deg + var(--at) * 13.5deg));
  }

  .tube {
    stroke: light-dark(#8d8d98, #d9d9e0);
    stroke-width: 4.5;
  }

  .weight,
  .head {
    stroke: light-dark(#2a2a30, #f4f4f7);
    stroke-width: 11;
  }

  .weight {
    stroke-width: 13;
  }

  .pin {
    fill: var(--tile);
    stroke: var(--rim);
    stroke-width: 1.5;
  }

  @media (prefers-reduced-motion: reduce) {
    .swing,
    .key::before,
    .cap,
    .eye::after {
      transition: none;
    }

    .key::after,
    .key .glow {
      animation: none !important;
    }
  }
</style>
