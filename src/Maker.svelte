<script lang="ts">
  import type { Snippet } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import Letter from './Letter.svelte'
  import Sticker from './Sticker.svelte'

  /** A screen with one tag as it will be, up close, and a number beside it. */
  let { turn, fresh = false, name, color, lit, count, of, children }: { /** With another one of these, another tag comes up. */ turn?: unknown; /** It is a new one: its bulb flickers when it comes on. */ fresh?: boolean; name: string; color?: string; lit: boolean; count: number; /** What that many are of. */ of: string; children?: Snippet } = $props()

  const rise = (_: HTMLElement) => ({ duration: prefersReducedMotion.current ? 0 : 260, easing: cubicOut, css: (t: number) => `opacity: ${t}; transform: scale(${0.86 + t * 0.14})` })
</script>

<div class="maker screen" aria-hidden="true">
  {#key turn}<span class={['lamp', { fresh }]} inert in:rise><Sticker {name} {color} {lit} /></span>{/key}
  <span class="side">
    <span class="digits">{#each `${count}` as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={28} />{/each}</span>
    <span class="of">{of}</span>
  </span>
  {@render children?.()}
</div>

<style>
  .maker {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 14px 22px;
    align-content: center;
    align-items: center;
    height: 124px;
    padding: 0 22px 0 0;
    overflow: hidden;
    border-radius: 14px;
  }

  .lamp {
    display: flex;
    min-width: 0;
    padding: 0 0 0 16px;
    transform-origin: 20% 50%;
    zoom: 1.6;
  }

  .fresh :global(.lit::after) {
    animation: warm 420ms linear;
  }

  @keyframes warm {
    from {
      opacity: 0;
    }

    18% {
      opacity: 0.9;
    }

    34% {
      opacity: 0.35;
    }

    52% {
      opacity: 0.95;
    }

    66% {
      opacity: 0.7;
    }
  }

  .side {
    display: grid;
    gap: 5px;
    justify-items: end;
  }

  .digits {
    display: flex;
    gap: 3px;
  }

  .of {
    color: var(--quiet);
    font-size: 13px;
    line-height: 18px;
  }

  @media (prefers-reduced-motion: reduce) {
    .fresh :global(.lit::after) {
      animation: none;
    }
  }
</style>
