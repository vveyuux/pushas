<script lang="ts">
  import { t } from './i18n.svelte'
  import { play, sound, toggleSound } from './sound.svelte'

  let {
    view,
    empty,
    scanning,
    onhome,
    onview,
    onfolder,
    onaccount,
    onstorage,
    onappearance,
    onhelp,
  }: {
    view: string
    empty: boolean
    scanning: boolean
    onhome: () => void
    onview: (view: string) => void
    onfolder: () => void
    onaccount: () => void
    onstorage: () => void
    onappearance: () => void
    onhelp: () => void
  } = $props()

  let nav: HTMLElement
  let marker: HTMLElement

  // The orange mark slides to the view you are in.
  $effect(() => {
    const tile = nav.querySelector<HTMLElement>(`[data-view='${view === 'none' ? 'none' : 'all'}']`)!
    marker.style.transform = `translateX(${tile.offsetLeft + tile.offsetWidth / 2 - 6}px)`
    marker.style.opacity = view === 'all' || view === 'none' ? '1' : '0'
  })
</script>

{#snippet icon(still: string, moves: string)}
  <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
    <path d={still} /><path class="moves" d={moves} />
  </svg>
{/snippet}

<nav bind:this={nav} aria-label={t('Main')}>
  <button class="tile home" aria-label={t('Opening screen')} onclick={onhome}>
    {@render icon('', 'M6 3.4v.01M6 6.7v.01M6 10v.01M6 13.3v.01M6 16.6v.01M10 3.4v.01M10 10v.01M13.8 3.4v.01M13.8 6.7v.01M13.8 10v.01')}<span class="tip">{t('Opening screen')}</span>
  </button>
  <button class="tile all" data-view="all" aria-label={t('All repos')} aria-current={view === 'all'} onclick={() => onview('all')}>
    {@render icon('', 'M4 4h4v4H4zM12 4h4v4h-4zM4 12h4v4H4zM12 12h4v4h-4z')}<span class="tip">{t('All repos')}</span>
  </button>
  <button class="tile none" data-view="none" aria-label={t('Repos without an account')} aria-current={view === 'none'} onclick={() => onview('none')}>
    <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true"><circle class="moves" cx="10" cy="10" r="6.5" /></svg>
    <span class="tip">{t('Without an account')}</span>
  </button>
  <button class={['tile wide plus', { scanning }]} aria-label={t('Add folder')} onclick={onfolder} disabled={scanning}>
    {@render icon('M2.5 15.5v-11h5l2 2.5h8v8.5z', 'M10 9.25v4M8 11.25h4')}<span class="text">{scanning ? t('Looking…') : t('Add folder')}</span>
    <span class="tip short">{t('Add folder')}</span>
  </button>
  <button class="tile wide plus person" aria-label={t('Add account')} onclick={onaccount}>
    {@render icon('M8 9.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2.5 16.5c0-3 2.3-4.5 5.5-4.5s5.500 1.500 5.500 4.500', 'M15.500 6v5M13 8.500h5')}<span class="text">{t('Add account')}</span>
    <span class="tip short">{t('Add account')}</span>
  </button>
  <button class="tile pie" aria-label={t('Storage')} disabled={empty} onclick={onstorage}>
    {@render icon('M3 10a7 7 0 1 0 14 0 7 7 0 0 0-14 0z', 'M10 3v7l5 5')}<span class="tip">{t('Storage per project')}</span>
  </button>
  <button class="tile palette" aria-label={t('Appearance')} onclick={onappearance}>
    {@render icon('M10 3a7 7 0 1 0 0 14c1.200 0 1.800-.8 1.800-1.700 0-1.300-1-1.500-1-2.600 0-.9.700-1.500 1.700-1.500H15a2.500 2.500 0 0 0 2-2.600C16.700 5.500 13.700 3 10 3z', 'M6.500 10v.01M8 6.700v.01M12 6.400v.01')}
    <span class="tip">{t('Appearance')}</span>
  </button>
  <button class={['tile speaker', { mute: !sound.on }]} aria-label={t('Sound')} aria-pressed={sound.on} onclick={toggleSound}>
    {@render icon('M3 8v4h3l4 3.500v-11L6 8z', sound.on ? 'M13 7.500a3.500 3.500 0 0 1 0 5M15 5a7 7 0 0 1 0 10' : 'M13 8l4 4M17 8l-4 4')}
    <span class="tip">{sound.on ? t('Turn sound off') : t('Turn sound on')}</span>
  </button>
  <button class="tile help" aria-label={t('How it works')} onclick={onhelp}>
    {@render icon('M10 15.200v.01', 'M7.300 7.600a2.700 2.700 0 1 1 4.100 2.300c-.9.600-1.400 1-1.400 2.100')}
    <span class="tip">{t('How it works')}</span>
  </button>
  <span class="marker" bind:this={marker}></span>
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
    background: var(--panel);
    box-shadow: 0 0 0 1px var(--edge), 0 8px 24px rgb(28 28 30 / 0.12);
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
    background: var(--tile);
    color: #fff;
    font-weight: 500;
    white-space: nowrap;
    transition: transform 200ms var(--ease-out), background-color 160ms ease, color 160ms ease;
  }

  .wide {
    padding: 0 14px 0 11px;
  }

  .tile:hover:not(:disabled) {
    background: var(--tile-hover);
  }

  .tile[aria-current='true'],
  .tile[aria-current='true']:hover {
    background: var(--ink);
    color: var(--on-ink);
  }

  .tile:disabled {
    opacity: 0.5;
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
  .home path {
    stroke-width: 2.7;
  }

  .none circle {
    stroke-width: 2.4;
    stroke-dasharray: 0.1 3.98;
  }

  .pie .moves {
    transform-box: view-box;
    transform-origin: 10px 10px;
  }

  .scanning .moves {
    animation: spin 900ms linear infinite;
  }

  .marker {
    position: absolute;
    bottom: 2px;
    left: 0;
    width: 12px;
    height: 4px;
    border-radius: 2px;
    background: var(--tint);
    transition: transform 320ms var(--ease-out), opacity 160ms ease;
  }

  .tip {
    position: absolute;
    bottom: calc(100% + 12px);
    padding: 4px 10px;
    border-radius: 8px;
    background: var(--ink);
    color: var(--on-ink);
    font-size: 13px;
    opacity: 0;
    pointer-events: none;
    transform: translateY(5px) scale(0.96);
    transition: opacity 140ms var(--ease-out), transform 140ms var(--ease-out);
  }

  .tile:hover .tip,
  .tile:focus-visible .tip {
    opacity: 1;
    transform: none;
  }

  .short {
    display: none;
  }

  @media (max-width: 640px) {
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

    /* The names at the ends stay inside the window. */
    .home .tip {
      left: 0;
    }

    .help .tip {
      right: 0;
    }
  }

  @media (max-width: 420px) {
    nav {
      gap: 4px;
      padding: 7px;
    }

    .tile {
      min-width: 34px;
    }
  }

  @media (prefers-reduced-motion: no-preference) and (hover: hover) and (pointer: fine) {
    .tile:hover:not(:disabled) {
      transform: scale(1.06);
    }

    .all:hover .moves,
    .plus:hover .moves {
      transform: rotate(90deg);
    }

    .palette:hover .moves,
    .none:hover .moves,
    .pie:hover .moves {
      transform: rotate(180deg);
    }

    .home:hover .moves,
    .help:hover .moves,
    .speaker:hover .moves {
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

    .marker,
    .tip {
      transition: opacity 140ms ease;
    }
  }
</style>
