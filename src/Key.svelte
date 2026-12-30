<script lang="ts">
  import { slide } from 'svelte/transition'
  import { smooth } from './leave'
  import Letter from './Letter.svelte'
  import Stroke from './Stroke.svelte'
  import type { Stroke as Name } from './strokes'

  /** A key with an icon. What it does is in its name, which shows when you point at it. */
  let {
    icon,
    label,
    count = 0,
    tone = '',
    small = false,
    on = false,
    lit = false,
    disabled = false,
    onclick,
  }: {
    icon: Name
    label: string
    /** How many are waiting, on a small screen beside the icon. */
    count?: number
    /** `main` is what to do next, `alert` needs a look, and `plain` only becomes a key when you point at it. */
    tone?: '' | 'main' | 'alert' | 'plain'
    small?: boolean
    /** Stays down while it works. */
    on?: boolean
    /** A small light on it: there is something new to see. */
    lit?: boolean
    disabled?: boolean
    onclick: (event: MouseEvent) => void
  } = $props()

  const digits = $derived(count > 99 ? '99+' : `${count}`)
</script>

<button type="button" class={['key', icon, tone, { small, on }]} aria-label={label} title={label} aria-busy={on || undefined} disabled={disabled || on} {onclick}>
  <Stroke name={icon} size={small ? 16 : 20} />
  {#if count}
    <span class="screen" aria-hidden="true" transition:slide={{ ...smooth, axis: 'x' }}>{#each digits as digit, i (i)}<Letter label={digit} color={tone === 'alert' ? 'var(--alert)' : 'var(--lamp)'} size={small ? 10 : 12} />{/each}</span>
  {/if}
  {#if small}<i class={['light', { lit }]} aria-hidden="true"></i>{/if}
</button>

<style>
  .key {
    position: relative;
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    min-width: 36px;
    height: 36px;
    padding: 0 8px;
    border: 0;
    border-radius: 11px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
    transition: background-color 140ms ease, box-shadow 140ms ease, color 180ms ease, transform 140ms var(--ease-out);
  }

  .key:hover:enabled {
    background-color: var(--tile-hover);
  }

  .key:active:enabled,
  .key.on {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .on {
    background: var(--well);
    color: var(--lamp);
  }

  .key:disabled:not(.on) {
    opacity: 0.4;
  }

  .main {
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
  }

  .main:hover:enabled {
    background-color: color-mix(in srgb, var(--ink) 85%, var(--card));
  }

  .alert {
    color: var(--alert-text);
  }

  .small {
    min-width: 26px;
    height: 26px;
    padding: 0 5px;
    border-radius: 9px;
  }

  .plain:not(.on) {
    background: none;
    box-shadow: none;
    color: var(--quiet);
  }

  .plain:hover:enabled,
  .plain:focus-visible {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
  }

  /* It comes up where it is, so nothing beside it moves. */
  .light {
    position: absolute;
    top: -1px;
    right: -1px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--bead), var(--lamp);
    box-shadow: 0 0 6px var(--lamp);
    opacity: 0;
    transform: scale(0.2);
    transition: opacity 160ms ease, transform 280ms var(--ease-out);
  }

  .light.lit {
    opacity: 1;
    transform: none;
  }

  .screen {
    display: flex;
    flex-shrink: 0;
    gap: 1.5px;
    margin: 0 -3px 0 6px;
    padding: 4px 5px;
    border-radius: 7px;
  }

  .small .screen {
    padding: 3px 4px;
    border-radius: 6px;
  }

  /* Whole pixels, or the icon beside them gets blurred. */
  .screen :global(svg) {
    width: 9px;
  }

  .small .screen :global(svg) {
    width: 7px;
  }

  /* So small that the dots have to touch to be bright. */
  .screen :global(.bulbs) {
    stroke-width: 10px;
  }

  @media (prefers-reduced-motion: reduce) {
    .light {
      transition: none;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .key :global(.moves) {
      transform-origin: 50% 50%;
      transition: transform 320ms var(--ease-out);
    }

    .fetch:hover:enabled :global(.moves) {
      transform: rotate(60deg);
    }

    :is(.push, .publish, .open, .stash):hover:enabled :global(.moves) {
      transform: translateY(-1.5px);
    }

    .pull:hover:enabled :global(.moves) {
      transform: translateY(1.5px);
    }

    :is(.undo, .history):hover:enabled :global(.moves) {
      transform: rotate(-24deg);
    }

    .fix:hover:enabled :global(.moves) {
      transform: rotate(-14deg);
    }

    :is(.add, .close):hover:enabled :global(.moves) {
      transform: rotate(90deg);
    }

    .back:hover:enabled :global(.moves) {
      transform: translateX(-1.5px);
    }

    .tidy:hover:enabled :global(.moves) {
      transform: translateX(-3px);
    }

    :is(.edit, .done, .pick, .tag, .remote, .copy):hover:enabled :global(.moves) {
      transform: scale(1.1);
    }

    .trash:hover:enabled :global(.moves) {
      transform: translateY(-1px) rotate(-5deg);
    }
  }
</style>
