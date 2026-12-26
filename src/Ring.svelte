<script lang="ts">
  import { looks, style } from './theme.svelte'

  /** One dot for each background, the one in use is bigger. Stands for Appearance. */
  let { size, running = false }: { size: number; running?: boolean } = $props()
</script>

<span class={['ring', { running }]} style:--size="{size}px" aria-hidden="true">
  {#each looks as look, i (look)}<i class={{ chosen: look === style.look }} data-look={look} style:--at="{i * 60}deg"></i>{/each}
</span>

<style>
  .ring {
    position: relative;
    display: block;
    width: var(--size);
    height: var(--size);
    transition: transform 600ms var(--ease-out);
  }

  i {
    position: absolute;
    inset: 40%; /* whole pixels at 20 and 30, or the dots turn oval */
    border-radius: 50%;
    background: var(--tint);
    transform: rotate(var(--at)) translateY(calc(var(--size) * -0.36)) scale(0.95);
    transition: transform 420ms var(--ease-out);
  }

  .chosen {
    transform: rotate(var(--at)) translateY(calc(var(--size) * -0.36)) scale(1.6);
  }

  @media (prefers-reduced-motion: no-preference) {
    .running {
      animation: run 14s linear infinite;
    }
  }

  @keyframes run {
    to {
      rotate: 360deg;
    }
  }

  @media (prefers-reduced-motion: no-preference) and (hover: hover) and (pointer: fine) {
    :global(:is(button, [role='option']):hover) .ring {
      transform: rotate(120deg) scale(1.12);
    }
  }
</style>
