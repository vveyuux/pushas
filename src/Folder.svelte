<script lang="ts" module>
  /** Without a fill it is foil. `logo` is that of its host. */
  export type Paper = { name: string; fill?: string; logo?: string }

  /** Papers in shades of one color, dark enough for white text. */
  export const shades = (names: string[], color: string): Paper[] =>
    names.slice(0, 3).map((name, i) => ({
      name,
      fill: `linear-gradient(150deg, color-mix(in oklab, ${color} ${84 - i * 13}%, #000), color-mix(in oklab, ${color} ${58 - i * 9}%, #000))`,
    }))
</script>

<script lang="ts">
  import type { Snippet } from 'svelte'
  import Foil from './Foil.svelte'
  import Letter from './Letter.svelte'

  // The content sits on the front and sets the height, unless the parent has one.
  let { papers, open = false, children }: { papers: Paper[]; open?: boolean; children: Snippet } = $props()

  let width = $state(0)
  let height = $state(0)
  // A rounded sheet with a tab on the left.
  const shape = $derived(
    `M0 16 Q0 0 16 0 H82 C98 0 100 20 118 20 H${width - 16} Q${width} 20 ${width} 36 V${height - 16} Q${width} ${height} ${width - 16} ${height} H16 Q0 ${height} 0 ${height - 16} Z`,
  )
</script>

<span class={['holder', { open }]}>
  <span class="back"></span>
  {#each papers.slice(0, 3) as paper, depth (depth)}
    <span class={['paper', `d${depth}`, { shiny: !paper.fill }]} style:background={paper.fill}>
      {#if !paper.fill}<Foil turn={depth * 2} />{/if}
      <Letter label={paper.name} color={paper.fill ? '#fff' : '#3d3765'} size={30} />
      <span class="name">{paper.name}</span>
      {#if paper.logo}<svg class="logo" viewBox="0 0 24 24" aria-hidden="true"><path d={paper.logo} /></svg>{/if}
    </span>
  {/each}
  <svg class="shade" aria-hidden="true"><path d={shape} /></svg>
  <span class="front" bind:clientWidth={width} bind:clientHeight={height} style:clip-path="path('{shape}')">
    <svg aria-hidden="true"><path d={shape} /></svg>
  </span>
  <span class="content">{@render children()}</span>
</span>

<style>
  .holder {
    --rise: var(--lift, 20px);
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    padding-top: 38px;
    isolation: isolate;
  }

  .back,
  .paper,
  .shade,
  .front {
    position: absolute;
  }

  .back {
    inset: 20px 0 0;
    border-radius: 16px;
    background: var(--back, light-dark(#e4e4e8, #3a3a40)) var(--sheen);
    box-shadow: var(--key), 0 16px 26px -10px var(--dusk);
    transition: box-shadow 200ms ease;
  }

  .shiny {
    --unlit: rgb(38 34 74 / 0.13) !important;
    color: #26223f !important;
  }

  .paper > :global(svg),
  .name {
    position: relative;
  }

  .paper {
    --unlit: rgb(255 255 255 / 0.2);
    color: #fff;
    display: flex;
    gap: 9px;
    inset: 6px 15px auto;
    height: var(--paper, 116px);
    padding: 9px 10px;
    overflow: hidden;
    border-radius: 11px;
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.32);
    /* No outline: the shades tell the papers apart, and they fade out behind the front. */
    -webkit-mask-image: linear-gradient(#000 45%, transparent 92%);
    mask-image: linear-gradient(#000 45%, transparent 92%);
    transition: transform 280ms var(--ease-out);
  }

  .d0 {
    z-index: 2;
  }

  .d1 {
    z-index: 1;
    transform: translateY(5px) rotate(-1.5deg);
  }

  .d2 {
    transform: translateY(9px) rotate(1.5deg);
  }

  .name {
    overflow: hidden;
    font-size: 13px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .front {
    z-index: 3;
    inset: 38px 0 0;
    background: var(--glass, color-mix(in srgb, var(--card) 58%, transparent)) linear-gradient(var(--shine, light-dark(rgb(255 255 255 / 0.5), rgb(255 255 255 / 0.1))), transparent 62%);
    -webkit-backdrop-filter: var(--frost, blur(9px));
    backdrop-filter: var(--frost, blur(9px));
    transform-origin: 50% 100%;
    transition: transform 280ms var(--ease-out), background-color 180ms ease;
  }

  svg {
    width: 100%;
    height: 100%;
    overflow: visible;
    fill: none;
  }

  .logo {
    flex-shrink: 0;
    width: 15px;
    height: 15px;
    margin: 1px 1px 0 auto;
    fill: currentColor;
    opacity: 0.8;
  }

  /* The light on the edge of the plastic, half of it is cut off. */
  .front path {
    stroke: light-dark(rgb(255 255 255 / 0.95), rgb(255 255 255 / 0.34));
    stroke-width: 2;
  }

  .front svg {
    display: block;
    -webkit-mask-image: linear-gradient(#000, rgb(0 0 0 / 0.25) 60%);
    mask-image: linear-gradient(#000, rgb(0 0 0 / 0.25) 60%);
  }

  /* What the front throws on the papers. */
  .shade {
    inset: 38px 0 0;
    z-index: 3;
    height: calc(100% - 38px);
    stroke: rgb(0 0 0 / 0.34);
    stroke-width: 5;
    filter: blur(3px);
    clip-path: inset(-12px 15px 40% 15px);
    transform-origin: 50% 100%;
    transition: transform 280ms var(--ease-out);
  }

  .content {
    position: relative;
    z-index: 3;
    display: block;
    flex: 1;
  }

  .open .d0 {
    transform: translateY(calc(var(--rise) * -1)) rotate(var(--turn, 2deg));
  }

  .open .d1 {
    transform: translate(-8px, calc(var(--rise) * -0.65)) rotate(calc(var(--turn, 2deg) * -3));
  }

  .open .d2 {
    transform: translate(9px, calc(var(--rise) * -0.4)) rotate(calc(var(--turn, 2deg) * 4));
  }

  @media (prefers-reduced-motion: no-preference) {
    :global(:focus-visible) > .holder {
      .d0 {
        transform: translateY(calc(var(--rise) * -1)) rotate(var(--turn, 2deg));
      }

      .d1 {
        transform: translate(-8px, calc(var(--rise) * -0.65)) rotate(calc(var(--turn, 2deg) * -3));
      }

      .d2 {
        transform: translate(9px, calc(var(--rise) * -0.4)) rotate(calc(var(--turn, 2deg) * 4));
      }

      :is(.front, .shade) {
        transform: perspective(520px) rotateX(var(--tilt, -16deg));
      }
    }
  }

  @media (prefers-reduced-motion: no-preference) and (hover: hover) and (pointer: fine) {
    .holder:hover {
      .d0 {
        transform: translateY(calc(var(--rise) * -1)) rotate(var(--turn, 2deg));
      }

      .d1 {
        transform: translate(-8px, calc(var(--rise) * -0.65)) rotate(calc(var(--turn, 2deg) * -3));
      }

      .d2 {
        transform: translate(9px, calc(var(--rise) * -0.4)) rotate(calc(var(--turn, 2deg) * 4));
      }

      :is(.front, .shade) {
        transform: perspective(520px) rotateX(var(--tilt, -16deg));
      }
    }
  }
</style>
