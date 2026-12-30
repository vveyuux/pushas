<script lang="ts">
  import { drawIcon, icons } from './icons'
  import { answer, language, setLanguage, t } from './i18n.svelte'
  import IconStage from './IconStage.svelte'
  import { leave, show } from './leave'
  import Segments from './Segments.svelte'
  import Ring from './Ring.svelte'
  import { play } from './sound.svelte'
  import { looks, mac, setBar, setIcon, setLook, setTheme, style } from './theme.svelte'

  /** `corner` when the ring of the opening screen opened this, so pressing it again closes it. */
  let { corner, onclose }: { corner: boolean; onclose: () => void } = $props()

  let icon = $state(style.icon) // shown at once, the system follows
  let picks = $state(0)
  let error = $state('')
  // What the pointer is on, tried out on the stage before it is chosen.
  let tryIcon = $state<string>()
  let tryLook = $state<string>()

  const shown = $derived(icons.find((i) => i.name === (tryIcon ?? icon)) ?? icons[0])
  const look = $derived(tryLook ?? style.look)

  let settled: ReturnType<typeof setTimeout>
  function choose(name: string, step: number) {
    play.tick(step)
    error = ''
    icon = name
    picks++
    // The Dock takes a moment for a new icon and everything waits for it, so it gets only the last one, once the stage is calm.
    clearTimeout(settled)
    settled = setTimeout(() => {
      setIcon(name).catch((e) => {
        error = answer(String(e))
        icon = style.icon
        play.fail()
      })
    }, 500)
  }
</script>

<dialog
  {@attach show}
  {@attach (node) => void node.querySelector<HTMLElement>('[popover]')?.showPopover()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="appearance-title"
>
  <div class="stage" data-look={look}>
    <IconStage icon={shown} {picks} />
    <h2 id="appearance-title">{t('Appearance')}</h2>
  </div>

  <div class="body">
    <section>
      <h3 id="icon-title">{t('App icon')}</h3>
      {#key shown.name}<span class="swap" aria-hidden="true">{shown.name}</span>{/key}
      <div class="group icons" role="radiogroup" tabindex="-1" aria-labelledby="icon-title" onpointerleave={() => (tryIcon = undefined)}>
        {#each icons as option, i (option.name)}
          <label style:--n={i} onpointerenter={() => (tryIcon = option.name)}>
            <input type="radio" name="icon" aria-label={option.name} checked={icon === option.name} onchange={() => choose(option.name, i)} />
            <canvas {@attach (node) => drawIcon(node as HTMLCanvasElement, option, 176)}></canvas>
          </label>
        {/each}
      </div>
    </section>

    <div class="pair">
      <section>
        <h3 id="look-title">{t('Background')}</h3>
        {#key look}<span class="swap" aria-hidden="true">{look}</span>{/key}
        <div class="group looks" role="radiogroup" tabindex="-1" aria-labelledby="look-title" onpointerleave={() => (tryLook = undefined)}>
          {#each looks as option, i (option)}
            <label style:--n={i + 4} data-look={option} onpointerenter={() => (tryLook = option)}>
              <input type="radio" name="look" aria-label={option} checked={style.look === option} onchange={(e) => (play.tick(i * 2), setLook(option, e.currentTarget))} />
            </label>
          {/each}
        </div>
      </section>

      {#if mac}
        <section class="row">
          <div>
            <h3 id="bar-title">{t('Show in the menu bar')}</h3>
            <p>{t("A dot turns orange while a wrong commit isn't pushed yet, also when this window is closed.")}</p>
          </div>
          <button class="toggle" role="switch" aria-checked={style.bar} aria-labelledby="bar-title" onclick={() => (play.flip(!style.bar), setBar(!style.bar))}></button>
        </section>
      {/if}

      <section>
        <h3>{t('Theme')}</h3>
        <div class="wide">
          <Segments
            label={t('Theme')}
            options={[
              { name: t('Match computer'), value: null, icon: 'M3.5 2.5h9a1.5 1.5 0 0 1 1.5 1.5v5.5a1.5 1.5 0 0 1-1.5 1.5h-9a1.5 1.5 0 0 1-1.5-1.5V4a1.5 1.5 0 0 1 1.5-1.5zM8 11v2.5M5.5 13.5h5' },
              { name: t('Light'), value: 'light', icon: 'M8 5.2a2.8 2.8 0 1 1 0 5.6 2.8 2.8 0 0 1 0-5.6zM8 1.2v1.3M8 13.5v1.3M1.2 8h1.3M13.5 8h1.3M3.2 3.2l.9.9M11.9 11.9l.9.9M3.2 12.8l.9-.9M11.9 4.1l.9-.9' },
              { name: t('Dark'), value: 'dark', icon: 'M13.4 9.6A5.8 5.8 0 0 1 6.4 2.6a5.8 5.8 0 1 0 7 7z' },
            ]}
            value={style.theme}
            onpick={(theme, from) => setTheme(theme, from)}
          />
        </div>
      </section>

      <section>
        <h3>{t('Language')}</h3>
        <div class="wide">
          <Segments
            label={t('Language')}
            options={[
              { name: 'English', value: 'en' },
              { name: 'ไทย', value: 'th' },
            ]}
            value={language.now}
            onpick={setLanguage}
          />
        </div>
      </section>
    </div>

    <footer>
      <p class={{ error }} role="status">{error || t(mac ? 'Keep PushAs in the Dock, and the icon stays when you close it.' : 'The icon shows only while PushAs is open.')}</p>
      <button class="button main" onclick={onclose}>{t('Done')}</button>
    </footer>
  </div>

  <!-- Nothing behind a dialog can be pressed, so this lies over the ring. -->
  {#if corner}<button class="corner" popover="manual" title={t('Done')} aria-label={t('Done')} onclick={onclose}><Ring size={30} running open /></button>{/if}
</dialog>

<style>
  dialog {
    width: min(600px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
    padding: 0;
    overflow: hidden auto;
  }

  /* Lighter than other dialogs, the app behind it is the preview. */
  dialog::backdrop {
    background: rgb(20 20 22 / 0.22);
  }

  /* The same place as `.look` in Guide. */
  .corner {
    position: fixed;
    place-items: center;
    inset: 12px 12px auto auto;
    width: 44px;
    height: 44px;
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    overflow: visible;
  }

  /* In a narrow window the dialog covers the ring, so this shows its own. */
  @media (max-width: 724px) {
    .corner {
      background: var(--card);
    }
  }

  @media (min-width: 725px) {
    .corner > :global(*) {
      display: none;
    }
  }

  .corner:popover-open {
    display: grid;
  }

  .stage {
    position: relative;
    height: clamp(140px, 30vh, 240px);
    background:
      radial-gradient(55% 90% at 50% 100%, color-mix(in srgb, var(--tint) 34%, transparent), transparent),
      var(--desk);
    box-shadow: inset 0 3px 8px var(--dusk), inset 0 -1px 0 var(--rim), 0 1px 0 var(--hi);
    transition: --tint 320ms ease, --amount 320ms ease;
  }

  h2 {
    position: absolute;
    top: 20px;
    left: 24px;
    pointer-events: none;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: 24px;
    padding: 20px 24px 22px;
  }

  section {
    display: grid;
    grid-template-columns: 1fr auto;
    row-gap: 12px;
  }

  h3 {
    margin: 0;
    font-size: inherit;
    font-weight: 500;
  }

  .swap {
    color: var(--quiet);
  }

  .group {
    position: relative;
    display: flex;
    grid-column: 1 / -1;
    outline: 0;
  }

  label {
    position: relative;
    flex-shrink: 0;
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

  /* Grows out from behind the one that is chosen, a little too far at first. */
  label::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    box-shadow: 0 0 0 0 var(--card), 0 0 0 0 var(--ink);
    pointer-events: none;
    transition: box-shadow 120ms var(--ease-out);
  }

  label:has(:checked)::after {
    box-shadow: 0 0 0 3px var(--card), 0 0 0 5px var(--ink);
    transition: box-shadow 300ms cubic-bezier(0.34, 2.2, 0.5, 1);
  }

  .icons {
    display: grid;
    grid-template-columns: repeat(9, minmax(0, 1fr));
    gap: 14px;
  }

  .icons label {
    aspect-ratio: 1;
    border-radius: 23%;
  }

  /* An icon has empty space around its face, this cuts it off. */
  canvas {
    position: absolute;
    top: -12.14%;
    left: -12.14%;
    width: 124.28%;
    height: 124.28%;
    pointer-events: none;
  }

  .looks {
    gap: 14px;
  }

  .looks label {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: var(--bead), var(--tint);
    box-shadow: 0 2px 5px var(--dusk);
  }

  .icons label,
  .looks label {
    transition: transform 180ms var(--ease-out);
    animation: pop 360ms var(--ease-out) calc(60ms + var(--n) * 28ms) backwards;
  }

  .wide {
    grid-column: 1 / -1;
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--lamp);
    outline-offset: 7px;
  }

  .pair {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 24px;
  }

  /* A row of its own, so shorter words in another language never pull the next section up. */
  .pair section:first-child,
  .row {
    flex: 1 0 100%;
  }

  .row {
    align-items: center;
    column-gap: 16px;
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  p {
    color: var(--quiet);
  }

  .error {
    color: var(--alert-text);
  }

  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.6);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .icons label:hover,
    .looks label:hover {
      transform: scale(1.06);
    }

    .icons label:active,
    .looks label:active {
      transform: scale(0.92);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .icons label,
    .looks label {
      animation: none;
    }

    .stage,
    label::after {
      transition: none !important;
    }
  }

  @media (max-width: 520px) {
    .icons {
      grid-template-columns: repeat(5, minmax(0, 1fr));
    }

    .pair section {
      width: 100%;
    }
  }
</style>
