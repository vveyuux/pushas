<script lang="ts">
  import { fade } from 'svelte/transition'

  /** Light runs around the edge of what takes the tag in your hand, in its color. */
  let { color, round }: { color: string; /** The radius of that edge. */ round: number } = $props()

  // Lines with the same head, each a bit longer, fade into a tail. The wide ones under them are the glow, without a blur in every frame.
  const LONG = 24
  const lines = [
    ...[16, 12, 9, 6.5].map((wide, i) => ({ wide, long: 11 - i * 1.5, soft: 0.05 + i * 0.015, back: 1.6 - i * 0.4 })),
    ...Array.from({ length: 12 }, (_, i) => ({ wide: 2.5, long: LONG * ((i + 1) / 12) ** 1.4, soft: 0.17, back: 0 })),
  ]
</script>

<span class="beam" style:--color={color} style:border-radius="{round}px" aria-hidden="true" transition:fade={{ duration: 160 }}>
  <svg width="100%" height="100%">
    {#each lines as { wide, long, soft, back }, i (i)}
      <rect x="1" y="1" rx={round - 1} pathLength="100" stroke-width={wide} opacity={soft} stroke-dasharray="{long} {50 - long}" stroke-linecap={back ? 'round' : null} style:--at={long - LONG + back} />
    {/each}
  </svg>
</span>

<style>
  .beam {
    position: absolute;
    inset: 0;
    z-index: 3;
    box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--color) 50%, transparent), inset 0 0 26px -4px color-mix(in srgb, var(--color) 55%, transparent);
    pointer-events: none;
  }

  /* On a layer of its own, so what lies under it isn't drawn again. */
  svg {
    display: block;
    overflow: visible;
    will-change: transform;
  }

  rect {
    width: calc(100% - 2px);
    height: calc(100% - 2px);
    fill: none;
    stroke: color-mix(in oklab, var(--color) 55%, #fff);
    stroke-dashoffset: var(--at);
  }

  @media (prefers-reduced-motion: no-preference) {
    rect {
      animation: around 2.6s linear infinite;
    }
  }

  @keyframes around {
    from {
      stroke-dashoffset: calc(var(--at) + 50);
    }

    to {
      stroke-dashoffset: var(--at);
    }
  }
</style>
