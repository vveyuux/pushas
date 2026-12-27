<script lang="ts">
  import { t } from './i18n.svelte'

  /** Looks through every commit again. */
  let { onrecheck }: { onrecheck: () => Promise<void> } = $props()

  let looking = $state(false) // all commits of a big repo take a second

  async function recheck() {
    looking = true
    await onrecheck()
    looking = false
  }

  const label = $derived(looking ? t('Checking…') : t('Check every commit'))
</script>

<button class="recheck" title={label} aria-label={label} disabled={looking} onclick={recheck}>
  <svg viewBox="0 0 20 20" width="17" height="17" aria-hidden="true"><path d="M3.500 9a5.500 5.500 0 1 0 11 0 5.500 5.500 0 0 0-11 0zM13 13l4 4M6.700 9.200l1.700 1.600 3-3.300" /></svg>
  <span>{label}</span>
</button>

<style>
  button {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--quiet);
    font: inherit;
    white-space: nowrap;
  }

  button:hover:not(:disabled) {
    background: var(--hover);
    color: var(--ink);
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }
</style>
