<script lang="ts" generics="T extends string | null">
  import { follow } from './follow'
  import { play } from './sound.svelte'

  /** A few choices side by side, with a marker that slides to the chosen one. */
  let {
    options,
    value,
    label,
    onpick,
  }: { options: { name: string; value: T; icon?: string }[]; value: T; label: string; onpick: (value: T, from: Element) => void } = $props()

  const name = $props.id()
</script>

<div class="group" role="radiogroup" tabindex="-1" aria-label={label} {@attach follow(options.findIndex((o) => o.value === value))}>
  <span class="marker"></span>
  {#each options as option (option.value)}
    <label class={{ on: option.value === value }} title={option.icon && option.name}>
      <input type="radio" {name} checked={option.value === value} onchange={(e) => (onpick(option.value, e.currentTarget), play.slide())} />
      {#if option.icon}
        <svg viewBox="0 0 16 16" width="16" height="20" role="img" aria-label={option.name}><path d={option.icon} /></svg>
      {:else}
        <span>{option.name}</span>
      {/if}
    </label>
  {/each}
</div>

<style>
  .group {
    position: relative;
    display: flex;
    padding: 3px;
    border-radius: 999px;
    outline: 0;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .marker {
    position: absolute;
    top: 0;
    left: 0;
    border-radius: 999px;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    transition: transform 340ms var(--ease-out), width 340ms var(--ease-out), height 340ms var(--ease-out);
  }

  label {
    position: relative;
    flex-shrink: 0;
    padding: 5px 14px;
    border-radius: 999px;
    color: var(--quiet);
    font-weight: 500;
    text-align: center;
    white-space: nowrap;
    transition: color 200ms ease;
  }

  label:hover {
    color: var(--ink);
  }

  svg {
    display: block;
    margin: auto;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }

  .on,
  .on:hover {
    color: var(--on-ink);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--ink);
    outline-offset: 4px;
  }

  /* Covers its label, so the colors spread from the middle of it. */
  input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
  }

  @media (max-width: 520px) {
    label {
      flex-grow: 1;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .marker {
      transition: none;
    }
  }
</style>
