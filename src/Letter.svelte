<script lang="ts">
  import { glyphs, lit } from './glyphs'

  let { label, color, size = 56 }: { label: string; color: string; size?: number } = $props()

  const first = $derived([...label.trim()][0]?.toUpperCase() ?? '')
  const glyph = $derived(glyphs[first])
  const isLit = (i: number) => glyph && lit(glyph, Math.floor(i / 5), i % 5)
  const other = $derived(first && !glyph) // Thai and other scripts use the normal font
</script>

<svg viewBox="0 0 50 70" height={size} width={(size * 5) / 7} aria-hidden="true">
  {#if other}
    <text x="25" y="54" text-anchor="middle" font-size="58" font-weight="600" fill={color}>{first}</text>
  {:else}
    {#each { length: 35 }, i}
      <circle cx={5 + (i % 5) * 10} cy={5 + Math.floor(i / 5) * 10} r="4.1" fill={isLit(i) ? color : 'var(--unlit)'} />
    {/each}
  {/if}
</svg>

<style>
  svg {
    flex-shrink: 0;
  }

  circle {
    transition: fill 200ms ease;
  }
</style>
