<script lang="ts">
  import { fade } from 'svelte/transition'
  import { glyphs, lit } from './glyphs'

  let { label, color, size = 56 }: { label: string; color: string; size?: number } = $props()

  const first = $derived([...label.trim()][0]?.toUpperCase() ?? '')
  const glyph = $derived(glyphs[first])
  const other = $derived(first && !glyph) // Thai and other scripts use the normal font
  /** The dots that are on, or those that are off, as one shape: a circle for each made a long list slow. */
  const dots = (on: boolean) => Array.from({ length: 35 }, (_, i) => (!!glyph && lit(glyph, Math.floor(i / 5), i % 5)) === on && `M${5 + (i % 5) * 10} ${5 + Math.floor(i / 5) * 10}h.01`).filter(Boolean).join('')
</script>

<svg viewBox="0 0 50 70" height={size} width={(size * 5) / 7} aria-hidden="true">
  {#if other}
    <text x="25" y="54" text-anchor="middle" font-size="58" font-weight="600" fill={color}>{first}</text>
  {:else}
    <path class="bulbs" d={dots(false)} stroke="var(--unlit)" />
    <!-- With another letter the new dots are on at once, and the old ones go out. -->
    {#key first}<path class="bulbs" d={dots(true)} stroke={color} out:fade={{ duration: 200 }} />{/key}
  {/if}
</svg>

<style>
  svg {
    flex-shrink: 0;
  }

  .bulbs {
    stroke-linecap: round;
    stroke-width: 8.2px;
    transition: stroke 200ms ease;
  }
</style>
