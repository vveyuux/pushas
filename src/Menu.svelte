<script lang="ts" module>
  import type { Stroke as Name } from './strokes'
  export type Choice = { icon: Name; label: string; run: () => void; /** Beside it, as another way to do it. */ note?: string; gap?: boolean; bad?: boolean }

  /** One menu of a few groups, with a line between them. The empty ones aren't there. */
  export const groups = (...all: Choice[][]) => all.filter((group) => group.length).flatMap((group, n) => group.map((choice, i) => (n && !i ? { ...choice, gap: true } : choice)))

  /** Opens the menu in `box` where somebody right-clicked. */
  export const openAt = ({ clientX, clientY }: MouseEvent, box?: HTMLElement) =>
    box?.querySelector('.trigger')?.dispatchEvent(new MouseEvent('click', { bubbles: true, button: 2, clientX, clientY }))
</script>

<script lang="ts">
  import Picker from './Picker.svelte'
  import Stroke from './Stroke.svelte'

  /** Three dots with everything there is to do about one thing. */
  let { choices, label, key = false, unseen = false }: { choices: Choice[]; label: string; key?: boolean; /** Without the dots. Only `openAt` opens it. */ unseen?: boolean } = $props()
</script>

<Picker options={choices.map((c, i) => ({ value: `${i}`, label: c.label, note: c.note, gap: c.gap, bad: c.bad }))} value="" {label} wide={290} rows={13.5} {unseen} onpick={(i) => choices[+i].run()}>
  {#snippet mark(option)}<Stroke name={choices[+option.value].icon} size={18} />{/snippet}
  {#if !unseen}<span class={['menu', { key }]} title={label}><Stroke name="more" size={key ? 20 : 16} /></span>{/if}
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
