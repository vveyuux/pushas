<script lang="ts" module>
  import type { Stroke as Name } from './strokes'
  export type Choice = { icon: Name; label: string; run: () => void }
</script>

<script lang="ts">
  import Picker from './Picker.svelte'
  import Stroke from './Stroke.svelte'

  /** Three dots with everything there is to do about one thing. */
  let { choices, label, key = false }: { choices: Choice[]; label: string; key?: boolean } = $props()
</script>

<Picker options={choices.map((c, i) => ({ value: `${i}`, label: c.label }))} value="" {label} wide={290} rows={13.5} onpick={(i) => choices[+i].run()}>
  {#snippet mark(option)}<Stroke name={choices[+option.value].icon} size={18} />{/snippet}
  <span class={['menu', { key }]} title={label}><Stroke name="more" size={key ? 20 : 16} /></span>
</Picker>

<style>
  .menu {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 9px;
    color: var(--quiet);
    transition: background-color 140ms ease, box-shadow 140ms ease, color 180ms ease;
  }

  .menu.key {
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
  }

  .menu:hover,
  :global([aria-expanded='true']) > .menu {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
  }

  .menu:active,
  :global([aria-expanded='true']) > .menu {
    box-shadow: var(--pressed);
  }

  .menu :global(path) {
    stroke-width: 2.4;
  }
</style>
