<script lang="ts" generics="T extends string">
  import { play } from './sound.svelte'

  /** A few ways to do something, one above the other, each with what it means. For a `Sheet`. */
  let { ways, value, onpick }: { ways: { value: T; title: string; text: string; off?: boolean; /** Its light warns. */ bad?: boolean }[]; value: T; onpick: (value: T) => void } = $props()

  const name = $props.id()
</script>

<div class="ways" role="radiogroup" aria-labelledby="sheet-title">
  {#each ways as way (way.value)}
    <label class={{ on: value === way.value, off: way.off, bad: way.bad }}>
      <input type="radio" {name} checked={value === way.value} disabled={way.off} onchange={() => (onpick(way.value), play.slide())} />
      <span class="text"><strong>{way.title}</strong><span>{way.text}</span></span>
    </label>
  {/each}
</div>

<style>
  .ways {
    display: grid;
    gap: 8px;
    margin-top: 16px;
  }

  label {
    --light: var(--lamp);
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 11px 16px 12px;
    border-radius: 14px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 180ms ease, box-shadow 180ms ease;
  }

  .bad {
    --light: var(--alert);
  }

  /* The chosen one comes up as a key, with its light on. */
  .on {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  .off {
    opacity: 0.55;
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--lamp);
    outline-offset: 2px;
  }

  input {
    appearance: none;
    flex-shrink: 0;
    width: 12px;
    height: 12px;
    margin: 0;
    border-radius: 50%;
    outline: 0;
    background: var(--ring);
    opacity: 0.5;
    transition: background-color 180ms ease, box-shadow 180ms ease, opacity 180ms ease;
  }

  input:checked {
    background: var(--bead), var(--light);
    box-shadow: 0 0 9px var(--light);
    opacity: 1;
  }
</style>
