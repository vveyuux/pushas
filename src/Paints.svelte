<script lang="ts">
  import { untrack } from 'svelte'
  import { hues, paint, read, turned } from './color'
  import { t } from './i18n.svelte'
  import Knob from './Knob.svelte'
  import { play } from './sound.svelte'

  /** A color, and with the knob how light or deep it is. */
  let { color = $bindable(), of = hues }: { color: string; /** Which there are to choose from. */ of?: number[] } = $props()

  const id = $props.id()
  let { hue, tone } = $state(untrack(() => read(color)))
  let tuning = $state(false)
  const choices = untrack(() => (of.includes(hue) ? of : [hue, ...of.slice(1)]))
  let box: HTMLElement

  /** Escape closes the knob first, then the window it is in. */
  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape' || !tuning) return
    event.preventDefault()
    event.stopPropagation()
    tuning = false
  }
</script>

<svelte:window onkeydowncapture={escape} onpointerdown={(e) => box.contains(e.target as Node) || (tuning = false)} />

<fieldset bind:this={box}>
  <legend>{t('Color')}</legend>
  {#each choices as choice, i (choice)}
    <!-- Clicking the chosen color again opens the knob. -->
    <label class="swatch" style:--color={choice === hue ? color : paint(choice, 6)}>
      <input
        type="radio"
        name={id}
        checked={choice === hue}
        aria-label={t('Color {n}', { n: i + 1 })}
        onclick={() => {
          if (choice === hue) {
            tuning = !tuning
            play.tap()
            return
          }
          hue = choice
          color = paint(hue, tone)
          play.tick(i + 1)
        }}
      />
      <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="M3 13l.7-2.8L11 2.900l2.100 2.100-7.300 7.300z" /></svg>
    </label>
  {/each}
  <button type="button" class={['button', 'tune', { tuning }]} aria-expanded={tuning} onclick={() => ((tuning = !tuning), play.tap())}>
    <span class="mini" style:--color={color} style:transform="rotate({turned(tone)}deg)"></span>
    {t('Shade')}
  </button>
  <Knob
    open={tuning}
    {hue}
    {tone}
    onchange={(next) => {
      tone = next
      color = paint(hue, tone)
    }}
  />
</fieldset>

<style>
  fieldset {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0 0 8px;
    font-weight: 500;
  }

  .swatch {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
  }

  .swatch > * {
    grid-area: 1 / 1;
  }

  input[type='radio'] {
    appearance: none;
    width: 28px;
    height: 28px;
    margin: 0;
    border-radius: 50%;
    background: var(--bead), var(--color);
    box-shadow: 0 2px 4px var(--dusk);
    transition: box-shadow 160ms ease, transform 160ms var(--ease-out);
  }

  input[type='radio']:checked {
    box-shadow: 0 0 0 3px var(--card), 0 0 0 5px var(--color), 0 0 12px 3px var(--color);
  }

  input[type='radio']:active {
    transform: scale(0.94);
  }

  input[type='radio']:focus-visible {
    outline-offset: 5px;
  }

  .swatch svg {
    position: relative; /* above the swatch, which is scaled */
    fill: none;
    stroke: #fff;
    stroke-linejoin: round;
    stroke-width: 1.5;
    opacity: 0;
    pointer-events: none;
    transition: opacity 160ms ease;
  }

  input:checked + svg {
    opacity: 1;
  }

  .tune {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
    padding-left: 8px;
  }

  .tuning,
  .tuning:hover {
    background: var(--well);
    box-shadow: var(--pressed);
  }

  /* A small copy of the knob, turned to the same place. */
  .mini {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 50% 24%, var(--color) 2.3px, transparent 2.8px),
      conic-gradient(from 20deg, #dcdce2, #ffffff 12%, #dcdce2 25%, #aeaeb8 38%, #dcdce2 50%, #ffffff 62%, #dcdce2 75%, #aeaeb8 88%, #dcdce2);
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.24), 0 2px 3px var(--dusk);
  }
</style>
