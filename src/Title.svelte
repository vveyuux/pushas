<script lang="ts">
  import { writes } from './glyphs'
  import Letter from './Letter.svelte'

  /** A name in dots. A long one gets smaller dots, and then a second line. */
  let { text, color }: { text: string; color: string } = $props()

  const ROOM = 200
  // A letter is 5/7 as wide as it is high, and the gap after it 1/5.
  const size = $derived(Math.round(Math.min(20, Math.max(13, ROOM / ([...text].length * 0.914)))))
</script>

{#if writes(text)}
  <span class="hidden">{text}</span><span class="words" style:--size="{size}px" aria-hidden="true">
    {#each text.split(' ').filter(Boolean) as word, i (i)}
      <span>{#each word as sign, n (n)}<Letter label={sign} {color} {size} />{/each}</span>
    {/each}
  </span>
{:else}{text}{/if}

<style>
  .words {
    --unlit: transparent;
    display: flex;
    flex-wrap: wrap;
    gap: 5px calc(var(--size) * 0.72);
    max-width: 250px;
  }

  .words span {
    display: flex;
    gap: calc(var(--size) * 0.2);
  }

  .hidden {
    position: absolute;
    opacity: 0;
  }

  /* So small that the dots have to touch to be bright. */
  .words :global(.bulbs) {
    stroke-width: 10px;
  }
</style>
