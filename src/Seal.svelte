<script lang="ts" module>
  /** The edge of the wax. Every letter runs out a little differently. */
  export const edge = (label: string) => {
    const s = ((label.charCodeAt(0) || 0) * 7) % 6.28
    return Array.from({ length: 90 }, (_, i) => {
      const a = (i / 90) * Math.PI * 2
      const r = 43.5 + 2.1 * Math.sin(3 * a + s) + 1.7 * Math.sin(5 * a + 2.3 * s) + 1 * Math.sin(9 * a + 4 * s)
      return `${i ? 'L' : 'M'}${(50 + Math.cos(a) * r).toFixed(1)} ${(50 + Math.sin(a) * r).toFixed(1)}`
    }).join('') + 'Z'
  }
</script>

<script lang="ts">
  import { glyphs, lit } from './glyphs'

  /** Wax in the color of an account, with its letter pressed into it. Too small for the letter, it gets a check instead. */
  let { label, color, size = 96, raw = false }: { label: string; color: string; size?: number; raw?: boolean } = $props()
  const id = $props.id()
  const glyph = $derived(glyphs[[...label.trim()][0]?.toUpperCase()])
  const outline = $derived(edge(label))
  const small = $derived(size < 40)
  const check = $derived(small || !glyph) // Thai and other scripts have no dots
</script>

<svg viewBox="0 0 100 100" width={size} height={size} aria-hidden="true" style:--c={color}>
  <defs>
    <linearGradient id="{id}d" x1="0" y1="0" x2="0" y2="1"><stop offset=".35" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".36" /></linearGradient>
    <radialGradient id="{id}l" cx=".34" cy=".2" r=".52"><stop offset="0" stop-color="#fff" stop-opacity=".62" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
    <linearGradient id="{id}r" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".75" /><stop offset=".45" stop-color="#fff" stop-opacity=".08" /><stop offset="1" stop-color="#000" stop-opacity=".3" /></linearGradient>
    <linearGradient id="{id}p" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity=".5" /><stop offset=".5" stop-color="#000" stop-opacity=".06" /><stop offset="1" stop-color="#fff" stop-opacity=".55" /></linearGradient>
  </defs>
  <path d={outline} fill="color-mix(in oklab, var(--c) 90%, #000)" />
  <path d={outline} fill="url(#{id}d)" />
  <path d={outline} fill="url(#{id}l)" />
  <path d={outline} fill="none" stroke="url(#{id}r)" stroke-width={small ? 4 : 2.4} transform="translate(1.6 1.6) scale(.968)" />
  <g class={['print', { raw }]}>
    <circle cx="50" cy="50" r="30.5" fill="color-mix(in oklab, var(--c) 78%, #000)" />
    <circle cx="50" cy="50" r="30.5" fill="none" stroke="url(#{id}p)" stroke-width={small ? 4 : 2.6} />
    {#if check}
      <path d="M36 51l10 10 19-22" fill="none" stroke="#fff" stroke-width="8.5" stroke-linecap="round" stroke-linejoin="round" />
    {:else}
      {#each { length: 35 }, i}
        {const [x, y] = [50 + ((i % 5) - 2) * 6.6, 50 + (Math.floor(i / 5) - 3) * 6.6]}
        {#if lit(glyph, Math.floor(i / 5), i % 5)}
          <circle cx={x} cy={y + 1.1} r="2.9" fill="#000" opacity=".34" />
          <circle cx={x} cy={y} r="2.8" fill="color-mix(in oklab, var(--c) 62%, #fff)" />
          <circle cx={x - 0.7} cy={y - 0.9} r="1.1" fill="#fff" opacity=".75" />
        {/if}
      {/each}
    {/if}
  </g>
</svg>

<style>
  svg {
    display: block;
    flex-shrink: 0;
    overflow: visible;
    filter: drop-shadow(0 1px 0.6px rgb(0 0 0 / 0.36)) drop-shadow(0 3px 3px rgb(0 0 0 / 0.2));
  }

  .print {
    transition: opacity 90ms ease;
  }

  .raw {
    opacity: 0;
  }
</style>
