<script lang="ts">
  import { t } from './i18n.svelte'
  import { aside, music, play, setMusicVolume } from './sound.svelte'

  /** The volume of the music, a knob on the player. Turn it, or press it for silence and back. */

  const MOST = 10
  const STEP = 27 // degrees

  let held = $state(false)
  let running = $state(false) // it turns by itself, the sound with it
  let before = 5
  let from = { x: 0, y: 0 }
  let turned = false
  let last = 0 // the angle of the hand

  function set(volume: number) {
    running = false
    volume = Math.min(MOST, Math.max(0, volume))
    const step = Math.round(volume) // a click for every light
    if (step !== Math.round(music.volume)) aside(() => play.tick(step))
    setMusicVolume(volume)
  }

  function press() {
    running = true
    aside(() => play.flip(!music.volume))
    if (music.volume) before = music.volume
    setMusicVolume(music.volume ? 0 : before, 0.1)
  }

  /** Where the pointer is around the middle. Too close to it there is no telling. */
  function angle(e: PointerEvent) {
    const { left, top, width, height } = (e.currentTarget as Element).getBoundingClientRect()
    const x = e.clientX - left - width / 2
    const y = e.clientY - top - height / 2
    return Math.hypot(x, y) < 5 ? undefined : (Math.atan2(y, x) * 180) / Math.PI
  }

  function grab(e: PointerEvent) {
    if (e.button || !e.isPrimary) return
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    held = true
    turned = false
    from = { x: e.clientX, y: e.clientY }
    last = angle(e) ?? 0
  }

  function turn(e: PointerEvent) {
    if (!held) return
    const now = angle(e)
    if (now === undefined) return
    turned ||= Math.hypot(e.clientX - from.x, e.clientY - from.y) > 3
    if (!turned) return
    set(music.volume + (((now - last + 540) % 360) - 180) / STEP)
    last = now
  }

  function drop(e: PointerEvent) {
    if (held && !turned && e.type === 'pointerup') press()
    held = false
  }

  function wheel(e: WheelEvent) {
    e.preventDefault()
    set(music.volume - e.deltaY / 60)
  }

  function key(e: KeyboardEvent) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      return press()
    }
    const now = Math.round(music.volume)
    const next = { ArrowUp: now + 1, ArrowRight: now + 1, ArrowDown: now - 1, ArrowLeft: now - 1, Home: 0, End: MOST }[e.key]
    if (next === undefined) return
    e.preventDefault()
    set(next)
  }
</script>

<div class={['volume', { running }]}>
  {#each { length: MOST + 1 }, i}
    <i class={{ on: music.volume && music.volume > i - 0.5 }} style:--at="{i * STEP - 135}deg"></i>
  {/each}
  <div
    class={['dial', { held }]}
    role="slider"
    tabindex="0"
    aria-label={t('Music volume')}
    aria-valuemin={0}
    aria-valuemax={MOST}
    aria-valuenow={Math.round(music.volume)}
    title={t('Turn for the volume, press for silence')}
    onpointerdown={grab}
    onpointermove={turn}
    onpointerup={drop}
    onpointercancel={drop}
    onwheel={wheel}
    onkeydown={key}
  >
    <span class="metal"></span>
    <span class={['hand', { on: music.volume }]} style:transform="rotate({music.volume * STEP - 135}deg)"></span>
  </div>
</div>

<style>
  .volume {
    position: absolute;
    right: 5px;
    bottom: 7px;
    width: 70px;
    height: 70px;
  }

  /* A light for every step, all the way round but for a gap at the bottom. */
  i {
    position: absolute;
    inset: 32px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: inset 0 1px 1px var(--dusk);
    transform: rotate(var(--at)) translateY(-31px);
    transition: background-color 120ms ease, box-shadow 120ms ease;
  }

  i.on {
    background: color-mix(in oklab, var(--color) 88%, #fff);
    box-shadow: 0 0 6px var(--color);
  }

  /* Turned aluminum, like the big one in Knob. */
  .dial {
    --top: light-dark(#ffffff, #6c6c76);
    --mid: light-dark(#ececf0, #4a4a53);
    --low: light-dark(#c6c6cf, #2a2a30);
    position: absolute;
    inset: 12px;
    border-radius: 50%;
    background: linear-gradient(var(--top), var(--low));
    box-shadow: inset 0 1px 1px var(--hi), 0 0 0 1px var(--rim), 0 2px 2px var(--dusk), 0 9px 12px -3px light-dark(rgb(34 34 56 / 0.45), rgb(0 0 0 / 0.75));
    cursor: grab;
    touch-action: none;
    transition: transform 140ms var(--ease-out);
  }

  .dial:active {
    transform: scale(0.96);
  }

  .held {
    cursor: grabbing;
  }

  .metal {
    position: absolute;
    inset: 4px;
    border-radius: 50%;
    background: conic-gradient(from 20deg, var(--mid), var(--top) 12%, var(--mid) 25%, var(--low) 38%, var(--mid) 50%, var(--top) 62%, var(--mid) 75%, var(--low) 88%, var(--mid));
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.16), inset 0 1px 2px var(--hi);
  }

  .hand {
    position: absolute;
    inset: 0;
  }

  .running .hand {
    transition: transform 460ms var(--ease-out);
  }

  .hand::after {
    content: '';
    position: absolute;
    top: 7px;
    left: 50%;
    width: 4px;
    height: 12px;
    margin-left: -2px;
    border-radius: 2px;
    background: var(--ring);
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .hand.on::after {
    background: var(--color);
    box-shadow: var(--led), 0 0 6px var(--color);
  }

  @media (prefers-reduced-motion: reduce) {
    .dial,
    .running .hand {
      transition: none;
    }
  }
</style>
