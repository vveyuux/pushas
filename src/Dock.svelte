<script lang="ts">
  import { tick } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { changes } from './changes'
  import { t } from './i18n.svelte'
  import { cmd } from './keys'
  import Picker, { type Option } from './Picker.svelte'
  import { records } from './records'
  import Ring from './Ring.svelte'
  import { music, setVolume, sound } from './sound.svelte'
  import { strokes } from './strokes'
  import Vinyl from './Vinyl.svelte'
  import Wheel from './Wheel.svelte'

  let {
    view,
    empty,
    alone,
    missing,
    scanning,
    onhome,
    onview,
    onfolder,
    onclone,
    onaccount,
    onmusic,
    onauto,
    oneditor,
    onstorage,
    onappearance,
    onhelp,
    onchanges,
    onfind,
    onkeys,
    onreport,
    onmove,
    onshim,
  }: {
    view: string
    empty: boolean
    /** There are no accounts yet. */
    alone: boolean
    /** Some repos have no account. */
    missing: boolean
    scanning: boolean
    onhome: () => void
    onview: (view: string) => void
    onfolder: () => void
    onclone: () => void
    onaccount: () => void
    onmusic: () => void
    onauto: () => void
    oneditor: () => void
    onstorage: () => void
    onappearance: () => void
    onhelp: () => void
    onchanges: () => void
    onfind: () => void
    onkeys: () => void
    onreport: () => void
    onmove: () => void
    onshim: () => void
  } = $props()

  const settings = $derived<Option[]>([
    ...(alone ? [] : [{ value: 'auto', label: t('Automatic accounts') }]),
    { value: 'appearance', label: t('Appearance') },
    ...(empty ? [] : [{ value: 'storage', label: t('Storage per project') }]),
    ...(empty ? [] : [{ value: 'editor', label: t('Editor') }]),
    { value: 'shim', label: t('PushAs in the terminal') },
    { value: 'move', label: t('Accounts on another computer') },
    { value: 'sound', label: t('Sound'), note: sound.volume ? `${sound.volume}` : t('Off') },
    { value: 'keys', label: t('Keyboard shortcuts'), note: `${cmd} /` },
    { value: 'help', label: t('How it works') },
    { value: 'changes', label: t("What's new"), note: changes[0].version },
    { value: 'report', label: t('Report a problem') },
    { value: 'home', label: t('Opening screen') },
  ])
  const open: Record<string, () => void> = $derived({ auto: onauto, editor: oneditor, appearance: onappearance, storage: onstorage, sound: tune, help: onhelp, changes: onchanges, home: onhome, keys: onkeys, report: onreport, move: onmove, shim: onshim })

  let wheel: HTMLElement
  let tuning = $state(false) // the volume

  async function tune() {
    tuning = true
    await tick()
    wheel.querySelector<HTMLElement>('[role=slider]')!.focus()
  }

  function onkeydown(event: KeyboardEvent) {
    if (!tuning || event.key !== 'Escape') return
    tuning = false
    nav.querySelector<HTMLElement>('.trigger')!.focus()
  }

  /** Its place in the row opens and closes with it, so the dock never jumps. */
  function squeeze(node: HTMLElement) {
    const width = node.offsetWidth
    const gap = parseFloat(getComputedStyle(nav).columnGap)
    return {
      duration: prefersReducedMotion.current ? 0 : 320,
      easing: cubicOut,
      css: (t: number, u: number) => `min-width: 0; width: ${width * t}px; margin-right: ${-gap * u}px; opacity: ${t}; transform: scale(${0.5 + t / 2})`,
    }
  }

  let nav: HTMLElement
</script>

<svelte:window {onkeydown} onpointerdown={(e) => !wheel.contains(e.target as Node) && (tuning = false)} />

{#snippet icon(still: string, moves: string)}
  <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
    <path d={still} /><path class="moves" d={moves} />
  </svg>
{/snippet}

<nav bind:this={nav} aria-label={t('Main')}>
  <button class="tile all" data-view="all" aria-label={t('All repos')} aria-current={view === 'all'} onclick={() => onview('all')}>
    {@render icon('', 'M4 4h4v4H4zM12 4h4v4h-4zM4 12h4v4H4zM12 12h4v4h-4z')}<span class="tip">{t('All repos')}</span>
  </button>
  {#if missing}
    <button class="tile none" data-view="none" aria-label={t('Repos without an account')} aria-current={view === 'none'} onclick={() => onview('none')} transition:squeeze>
      <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true"><circle class="moves" cx="10" cy="10" r="6.5" /></svg>
      <span class="tip">{t('Without an account')}</span>
    </button>
  {/if}
  <Picker
    options={[
      { value: 'folder', label: t('Folder on this computer') },
      { value: 'host', label: t('Clone a repo') },
    ]}
    value=""
    label={t('Add repos')}
    disabled={scanning}
    onpick={(from) => (from === 'host' ? onclone() : onfolder())}
  >
    {#snippet mark({ value })}
      <span class="item">
        {#if value === 'folder'}{@render icon('M2.5 15.5v-11h5l2 2.5h8v8.5z', '')}
        {:else}{@render icon('M4 12.500v3h12v-3', 'M10 3.500v8.500M6.500 9l3.500 3.500 3.500-3.500')}{/if}
      </span>
    {/snippet}
    <span class={['tile wide plus', { scanning }]}>
      {@render icon('M2.5 15.5v-11h5l2 2.5h8v8.5z', 'M10 9.25v4M8 11.25h4')}<span class="text">{scanning ? t('Looking…') : t('Add repos')}</span>
      <span class="tip short">{t('Add repos')}</span>
    </span>
  </Picker>
  <button class="tile wide plus person" aria-label={t('Add account')} onclick={onaccount}>
    {@render icon(strokes.person[0], strokes.person[1])}<span class="text">{t('Add account')}</span>
    <span class="tip short">{t('Add account')}</span>
  </button>
  <button class={['tile deck', { on: music.on }]} aria-label={t('Music')} onclick={onmusic}>
    <Vinyl size={30} record={records.find((r) => r.id === music.track)!} on arm />
    <span class="tip">{t('Music')}</span>
  </button>
  <button class="tile find" aria-label={t('Find a command')} onclick={onfind}>
    {@render icon('', strokes.find[1])}<span class="tip">{t('Find a command')} <i class="cap">{cmd}</i><i class="cap">K</i></span>
  </button>
  <Picker options={settings} value="" label={t('Settings')} rows={13} onpick={(name) => open[name]()}>
    {#snippet mark({ value })}
      <span class={['item', value]}>
        {#if value === 'auto'}{@render icon(strokes.auto[0], strokes.auto[1])}
        {:else if value === 'appearance'}<Ring size={20} />
        {:else if value === 'storage'}{@render icon(strokes.storage[0], strokes.storage[1])}
        {:else if value === 'editor'}{@render icon('', strokes.edit[1])}
        {:else if value === 'shim'}{@render icon(strokes.terminal[0], strokes.terminal[1])}
        {:else if value === 'move' || value === 'keys' || value === 'report'}{@render icon(strokes[value][0], strokes[value][1])}
        {:else if value === 'sound'}{@render icon('M3 8v4h3l4 3.500v-11L6 8z', sound.volume ? 'M13 7.500a3.500 3.500 0 0 1 0 5M15 5a7 7 0 0 1 0 10' : 'M13 8l4 4M17 8l-4 4')}
        {:else if value === 'help'}{@render icon(strokes.help[0], strokes.help[1])}
        {:else if value === 'changes'}{@render icon(strokes.news[0], strokes.news[1])}
        {:else}{@render icon('', 'M6 3.4v.01M6 6.7v.01M6 10v.01M6 13.3v.01M6 16.6v.01M10 3.4v.01M10 10v.01M13.8 3.4v.01M13.8 6.7v.01M13.8 10v.01')}{/if}
      </span>
    {/snippet}
    <span class="tile sliders">
      <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
        <g class="moves">
          <path class="rail" d="M3.5 6.5h13" /><path class="rail low" d="M3.5 13.5h13" />
          <circle class="knob" cx="12" cy="6.5" r="2" /><circle class="knob" cx="8" cy="13.5" r="2" />
        </g>
      </svg>
      <span class="tip">{t('Settings')}</span>
    </span>
  </Picker>
  <div class="wheel-spot" bind:this={wheel}><Wheel open={tuning} value={sound.volume} label={t('Volume')} onchange={setVolume} /></div>
</nav>

<style>
  nav {
    position: relative;
    display: flex;
    gap: 8px;
    justify-self: center;
    margin: 14px 0 18px;
    padding: 8px;
    border-radius: 20px;
    background: var(--panel) var(--sheen);
    box-shadow: var(--plate);
    animation: rise 420ms var(--ease-out) backwards;
  }

  .tile {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-width: 40px;
    height: 40px;
    padding: 0;
    border: 0;
    border-radius: 12px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
    font-weight: 500;
    white-space: nowrap;
    transition: transform 200ms var(--ease-out), background-color 160ms ease, box-shadow 160ms ease, color 160ms ease;
  }

  .wide {
    padding: 0 14px 0 11px;
  }

  .tile:hover:not(:disabled) {
    background-color: var(--tile-hover);
  }

  .tile:active:not(:disabled) {
    box-shadow: var(--pressed);
  }

  /* The view you are in is a key that stays down, with a light behind its icon. */
  .tile[aria-current='true'],
  .tile[aria-current='true']:hover:not(:disabled) {
    background: var(--well);
    box-shadow: var(--pressed);
    color: var(--lamp);
  }

  .tile[aria-current='true'] svg {
    filter: drop-shadow(0 0 5px color-mix(in srgb, var(--tint) 70%, transparent));
  }

  .tile:disabled {
    opacity: 0.5;
  }

  .item {
    display: grid;
  }

  .item svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }

  .sliders {
    width: 40px;
  }

  /* Its menu opens where the name would be. */
  :global([aria-expanded='true']) .tile .tip {
    opacity: 0;
  }

  :global([aria-expanded='true']) .tile {
    background: var(--well);
    box-shadow: var(--pressed);
  }

  /* While the menu is open the knobs are gone and the two rails cross each other. */
  .rail {
    stroke-dasharray: 6.5 4 6.5; /* the gap is where the knob sits */
    transform-box: view-box;
    transform-origin: 10px 6.5px;
    transition: transform 380ms var(--ease-out), stroke-dasharray 380ms var(--ease-out);
  }

  .low {
    stroke-dasharray: 2.5 4 6.5;
    transform-origin: 10px 13.5px;
  }

  .knob {
    transform-box: fill-box;
    transform-origin: center;
    transition: transform 380ms var(--ease-out), opacity 160ms ease;
  }

  :global([aria-expanded='true']) .rail {
    stroke-dasharray: 6.5 0 6.5;
    transform: translateY(3.5px) rotate(45deg);
  }

  :global([aria-expanded='true']) .low {
    transform: translateY(-3.5px) rotate(-45deg);
  }

  :global([aria-expanded='true']) .knob {
    opacity: 0;
    transform: scale(0.2);
  }

  nav :global(.trigger.trigger) {
    border-radius: 14px;
  }

  /* The open menu shows where you are. */
  nav :global(.trigger[aria-expanded='true']) {
    outline: 0;
  }

  .tile svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
    transition: transform 140ms var(--ease-out);
  }

  .tile:active:not(:disabled) svg {
    transform: scale(0.8);
  }

  .moves {
    transform-box: fill-box;
    transform-origin: center;
    transition: transform 380ms var(--ease-out);
  }

  /* A P made of dots. */
  .item.home path {
    stroke-width: 2.7;
  }

  .none circle {
    stroke-width: 2.4;
    stroke-dasharray: 0.1 3.98;
  }

  .storage .moves {
    transform-box: view-box;
    transform-origin: 10px 10px;
  }

  .scanning .moves {
    animation: spin 900ms linear infinite;
  }

  .deck {
    justify-content: flex-start;
    width: 54px;
    padding-left: 5px;
  }

  .deck.on {
    box-shadow: var(--pressed);
  }

  /* No place of its own in the row, the wheel floats over the settings button. */
  .wheel-spot {
    display: contents;
  }

  /* The light under the view you are in. It comes up under the key, and goes out under the one before. */
  [data-view]::after {
    content: '';
    position: absolute;
    bottom: -6px;
    left: calc(50% - 6px);
    width: 12px;
    height: 4px;
    border-radius: 2px;
    background: var(--tint);
    box-shadow: var(--led), 0 0 8px var(--tint);
    opacity: 0;
    transform: scale(0.3, 0.6);
    transition: transform 160ms var(--ease-out), opacity 120ms ease;
  }

  [data-view][aria-current='true']::after {
    opacity: 1;
    transform: none;
    transition: transform 320ms cubic-bezier(0.34, 1.8, 0.5, 1), opacity 120ms ease;
  }

  .tip {
    position: absolute;
    bottom: calc(100% + 12px);
    padding: 4px 10px;
    border-radius: 8px;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
    font-size: 13px;
    opacity: 0;
    pointer-events: none;
    transform: translateY(5px) scale(0.96);
    transition: opacity 140ms var(--ease-out), transform 140ms var(--ease-out);
  }

  .tile:hover .tip,
  .tile:focus-visible .tip,
  :global(:focus-visible) > .tile .tip {
    opacity: 1;
    transform: none;
  }

  .short {
    display: none;
  }

  @media (max-width: 500px) {
    nav {
      gap: 7px;
      margin: 10px 0 12px;
    }

    .text {
      display: none;
    }

    .short {
      display: block;
    }

    .wide {
      padding: 0;
    }
  }

  @media (max-width: 420px) {
    nav {
      gap: 5px;
      padding: 7px;
    }

    .tile {
      min-width: 36px;
    }
  }

  @media (prefers-reduced-motion: no-preference) and (hover: hover) and (pointer: fine) {
    .tile:active:not(:disabled, [aria-current='true']) {
      transform: translateY(1px);
    }

    .all:hover .moves,
    .plus:hover .moves {
      transform: rotate(90deg);
    }

    /* Open, it stays turned, so the cross doesn't spin when the pointer leaves. */
    .none:hover .moves,
    .sliders:hover .moves,
    :global([aria-expanded='true']) .sliders .moves {
      transform: rotate(180deg);
    }

    /* All the way round, so the slice ends where it was. */
    :global([role='option']:hover) .storage .moves {
      transform: rotate(360deg);
    }

    :global([role='option']:hover) :is(.auto, .sound, .help, .changes, .home, .editor, .shim, .move, .keys, .report) .moves {
      transform: scale(1.18);
    }
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(36px);
    }
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    nav {
      animation: none;
    }

    .tile:active:not(:disabled) svg {
      transform: none;
    }

    [data-view]::after,
    .tip,
    .knob {
      transition: opacity 140ms ease !important;
    }

    .rail {
      transition: none;
    }
  }
</style>
