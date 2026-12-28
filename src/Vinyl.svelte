<script lang="ts">
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import type { Record } from './records'
  import { music, SLOW } from './sound.svelte'

  /** A record, with the arm of its player if it is on one. The light on it stays where it is, only the label turns. */
  let { size, record, on, arm = false, held = false }: { size: number; record: Record; on: boolean; arm?: boolean; held?: boolean } = $props()

  const label = $derived(Math.round((size * 0.47) / 2) * 2)

  // It gets up to speed and slows down, as long as its sound does.
  const speed = new Tween(0, { duration: SLOW * 1000 })
  $effect(() => void speed.set(on && music.on && !held ? 1 : 0, held ? { duration: 0 } : undefined)) // a hand stops it at once
  let motion: Animation
  function turning(node: Element) {
    motion = node.animate({ transform: ['rotate(0deg)', 'rotate(360deg)'] }, { duration: 1800, iterations: Infinity })
    motion.pause()
    $effect(() => {
      if (held || prefersReducedMotion.current || !speed.current) return motion.pause()
      motion.playbackRate = speed.current
      if (motion.playState !== 'running') motion.play()
    })
    return () => motion.cancel()
  }

  /** Turns it by hand. */
  export function turn(degrees: number) {
    motion.currentTime = (((+motion.currentTime! + degrees * 5) % 1800) + 1800) % 1800
  }
</script>

<span class={['vinyl', { arm, on: on && music.on }]} style:--size="{size}px" style:--color={record.color} aria-hidden="true">
  <span class="disc"><svg viewBox="0 0 14 14" width={label} height={label} {@attach turning}><circle cx="7" cy="7" r="7" /><path d={record.label} /></svg></span>
  {#if arm}<svg class="reach" viewBox="0 0 16 32"><path d="M11 6v13l-4 5" /><path class="head" d="M7.6 23.2l-1.8 2.3" /><circle cx="11" cy="6" r="2.6" /></svg>{/if}
</span>

<style>
  .vinyl {
    position: relative;
    display: block;
    flex-shrink: 0;
    width: var(--size);
    height: var(--size);
  }

  .arm {
    width: calc(var(--size) * 46 / 30);
  }

  .disc {
    display: grid;
    place-items: center;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    background:
      conic-gradient(from 25deg, #fff0, #fff5 9%, #fff0 20% 50%, #fff4 59%, #fff0 70%),
      repeating-radial-gradient(circle, #17171a 0 1px, #2b2b30 1px 2px);
    box-shadow: 0 0 0 0.5px #000, 0 1px 3px var(--dusk);
  }

  .disc circle {
    fill: var(--color);
  }

  .disc path {
    fill: #fff;
  }

  .reach {
    position: absolute;
    top: calc(var(--size) / -30);
    left: var(--size);
    width: calc(var(--size) * 16 / 30);
    height: calc(var(--size) * 32 / 30);
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
    transform-origin: 68.75% 18.75%; /* the pin it turns on */
    transform: rotate(-14deg);
    transition: transform 280ms var(--ease-out);
  }

  .on .reach {
    transform: rotate(25deg);
  }

  .reach circle {
    fill: var(--tile);
  }

  .head {
    stroke-width: 3.6;
  }
</style>
