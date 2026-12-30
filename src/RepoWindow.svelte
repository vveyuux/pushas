<script lang="ts">
  import { untrack, type Snippet } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import Above from './Above.svelte'
  import type { Account, Repo } from './api'
  import { t } from './i18n.svelte'
  import { cmd, letter } from './keys'
  import { hold, leave, show, smooth } from './leave'
  import Picker from './Picker.svelte'
  import { sorter } from './sorter.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** The repos you have open, one tab each, over the whole window. The tabs stand where the title of the window would be. */
  let {
    repos,
    rest,
    now,
    accounts,
    page,
    onpick,
    onshut,
    onsort,
    onhome,
    onfind,
  }: {
    repos: Repo[]
    /** Those without a tab. */
    rest: Repo[]
    /** The path of the one in front. */
    now: string
    accounts: Account[]
    page: Snippet<[repo: Repo, front: boolean]>
    onpick: (repo: Repo) => void
    /** Its tab goes. */
    onshut: (repo: Repo) => void
    /** A tab goes to another place. */
    onsort: (from: number, to: number) => void
    /** Back to the list of all repos. */
    onhome: () => void
    onfind: () => void
  } = $props()

  // One you were at stays as you left it, until the window is closed.
  let made = $state.raw(new Set<string>())
  $effect.pre(() => {
    if (!made.has(now)) made = new Set([...made, now])
  })
  const repo = $derived(repos.find((r) => r.path === now))
  const color = (repo: Repo) => accounts.find((a) => a.id === repo.account)?.color ?? 'var(--ring)'

  let pages = $state<HTMLElement>()
  $effect(() => {
    void now
    let over = false
    hold(pages!.querySelector('.front')!, () => over || !prefersReducedMotion.current || (under = ''))
    return () => void (over = true)
  })

  let strip = $state<HTMLElement>()
  const reach = () => strip?.querySelector('.on')?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: prefersReducedMotion.current ? 'auto' : 'smooth' })
  $effect(() => {
    void now
    reach()
  })

  // The page before stays under the next one until that has faded in, so nothing dark shines through.
  const FADE = 200
  let under = $state('')
  let before = ''
  $effect.pre(() => {
    const next = now
    untrack(() => {
      if (before && before !== next) under = before
      before = next
    })
  })
  /** The page of a closed tab waits below for the same reason. */
  const wait = (_: HTMLElement) => ({ duration: FADE * 4, css: () => 'z-index: 0' }) // the next one may take a while to draw

  const order = sorter((from, to) => onsort(from, to))

  /** A tab makes its own room, and gives it back. */
  function widen(node: HTMLElement) {
    const { width, paddingLeft, paddingRight } = getComputedStyle(node)
    const css = (t: number) => `min-width: 0; width: ${parseFloat(width) * t}px; padding-left: ${parseFloat(paddingLeft) * t}px; padding-right: ${parseFloat(paddingRight) * t}px; opacity: ${t}`
    return { ...smooth, css }
  }

  function go(next?: Repo) {
    if (!next || next.path === now) return
    play.folder(true)
    onpick(next)
  }
  function shut(repo: Repo) {
    play.folder(false)
    onshut(repo)
  }

  function onkeydown(event: KeyboardEvent) {
    if (document.querySelectorAll('dialog[open]:not([data-leaving])').length > 1) return
    const at = repos.findIndex((r) => r.path === now)
    if (event.ctrlKey && event.key === 'Tab') go(repos[(at + (event.shiftKey ? repos.length - 1 : 1)) % repos.length])
    else if (!(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return
    else if (/^[1-9]$/.test(event.key)) go(repos[+event.key - 1])
    else if (letter(event) === 'w' && repo) shut(repo)
    else return
    event.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

<dialog {@attach show} class="whole" out:leave|global onclose={onhome} oncancel={(e) => (e.preventDefault(), onhome())} aria-labelledby="graph-title">
  <div class="strip" data-tauri-drag-region>
    <button class="home" title={t('All repos')} aria-label={t('All repos')} onclick={() => (play.folder(false), onhome())}><Stroke name="home" size={18} /><span>{t('Repos')}</span></button>
    <div class={['tabs', { moving: order.moving }]} role="tablist" aria-label={t('Open repos')} data-tauri-drag-region bind:this={strip}>
      {#each repos as repo, i (repo.path)}
        {const on = $derived(repo.path === now)}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class={['tab', 'slot', 'pops', { on }, order.card(i)]} style:--color={color(repo)} style:transform={order.off(i)} onpointerdown={(e) => order.grab(e, strip!, i)} onkeydown={(e) => order.key(e, strip!, i)} transition:widen onintroend={reach} onauxclick={(e) => e.button === 1 && shut(repo)}>
          <button class="name" role="tab" aria-selected={on} title={[repo.name, repo.remote, i < 9 && `${cmd} ${i + 1}`].filter(Boolean).join('\n')} onclick={() => go(repo)}><i></i><span>{repo.name}</span></button>
          <button class="shut" tabindex={on ? 0 : -1} title={t('Close {name}', { name: repo.name })} aria-label={t('Close {name}', { name: repo.name })} onclick={() => shut(repo)}><svg viewBox="0 0 10 10" width="9" height="9" aria-hidden="true"><path d="M2 2l6 6M8 2L2 8" /></svg></button>
        </div>
      {/each}
      {#if rest.length}
        <span class="more">
          <Picker options={rest.map((r) => ({ value: r.path, label: r.name }))} value="" label={t('Open another repo')} wide={230} rows={11.5} onpick={(path) => go(rest.find((r) => r.path === path))}>
            {#snippet mark(option)}<i class="bead" style:--color={color(rest.find((r) => r.path === option.value)!)}></i>{/snippet}
            <span class="plus" title={t('Open another repo')}><Stroke name="add" size={16} /></span>
          </Picker>
        </span>
      {/if}
    </div>
    <button class="find" title={t('Find a command')} aria-label={t('Find a command')} onclick={onfind}><Stroke name="find" size={16} /><span>{t('Find a command')}</span><i class="cap">{cmd}</i><i class="cap">K</i></button>
  </div>
  <h2 id="graph-title">{repo?.name}</h2>
  <div class="pages" bind:this={pages}>
    <!-- Not in the order of the tabs: a page that moves would lose where it was scrolled to, and come in again. -->
    {#each [...new Set([...made, now])].flatMap((path) => repos.find((r) => r.path === path) ?? []) as repo (repo.path)}
      <div class={['page', { front: repo.path === now }]} role="tabpanel" aria-label={repo.name} hidden={repo.path !== now && repo.path !== under} inert={repo.path !== now} onanimationend={(e) => e.target === e.currentTarget && repo.path === now && (under = '')} out:wait>{@render page(repo, repo.path === now)}</div>
    {/each}
  </div>
  <Above />
</dialog>

<style>
  .whole {
    --front: light-dark(color-mix(in srgb, #fff 75%, var(--card)), color-mix(in srgb, #fff 5%, var(--card))); /* the top of the page, and so its tab */
    width: 100vw;
    max-width: none;
    height: 100vh;
    max-height: none;
    margin: 0;
    padding: 0;
    overflow: hidden;
    border-radius: 0;
    background: var(--desk);
    box-shadow: none;
    will-change: opacity; /* a layer of its own from the start, or making one takes the first part of the way out */
  }

  .whole[open] {
    display: flex;
    flex-direction: column;
  }

  /* Its name stands on the tab. */
  h2 {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The slot the tabs stand in. Over the page, so its edge doesn't run through the tab that belongs to it. */
  .strip {
    position: relative;
    z-index: 2;
    display: flex;
    flex-shrink: 0;
    gap: 6px;
    align-items: flex-end;
    height: 44px;
    padding: 0 12px;
    background: linear-gradient(transparent 40%, light-dark(rgb(34 34 56 / 0.13), rgb(0 0 0 / 0.36)));
  }

  /* The three buttons of the window are there. */
  :global(.mac) .strip {
    padding-left: 84px;
  }

  .home,
  .find {
    display: flex;
    flex-shrink: 0;
    gap: 7px;
    align-items: center;
    align-self: center;
    height: 30px;
    padding: 0 12px 0 9px;
    border: 0;
    border-radius: 10px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    font-size: 13px;
    font-weight: 500;
    transition: background-color 140ms ease, box-shadow 140ms ease, color 140ms ease;
  }

  .home:hover {
    background-color: var(--tile-hover);
  }

  .home:active {
    box-shadow: var(--pressed);
  }

  .tabs {
    display: flex;
    flex: 1;
    align-items: flex-end;
    min-width: 0;
    margin-bottom: -1px;
    padding: 0 12px;
    overflow: auto hidden;
    scrollbar-width: none;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tab {
    position: relative;
    display: flex;
    flex: 0 1 auto;
    width: 210px;
    align-items: center;
    min-width: 104px;
    height: 37px;
    padding: 0 7px 1px 4px;
    border-radius: 11px 11px 0 0;
  }

  /* The one in front comes up out of the slot, where it is. */
  .tab::after {
    background: var(--front);
    box-shadow: inset 0 1px 0 var(--hi), 0 0 0 1px var(--rim), 0 -3px 9px -3px var(--dusk);
    clip-path: inset(-10px -10px 0);
    transform: translateY(14px);
  }

  .tab.on::after {
    transform: none;
  }

  /* It flows into the page on both sides. */
  .tab::before {
    content: '';
    position: absolute;
    inset: auto -9px 0;
    z-index: 1;
    height: 9px;
    background:
      radial-gradient(circle at 0 0, transparent 8.5px, var(--front) 9px) 0 0 / 9px 9px no-repeat,
      radial-gradient(circle at 100% 0, transparent 8.5px, var(--front) 9px) 100% 0 / 9px 9px no-repeat;
    opacity: 0;
    pointer-events: none;
    transition: opacity 100ms ease;
  }

  .tab.on::before {
    opacity: 1;
    transition-delay: 90ms;
  }

  /* The one in your hand follows it, and the others make room. */
  .moving .tab {
    cursor: grabbing;
    transition: transform 240ms var(--ease-out);
    will-change: transform;
  }

  .moving .tab * {
    cursor: inherit;
  }

  .tab.up {
    z-index: 2;
  }

  .moving .held {
    transition: none;
  }

  /* One from the back is a key of its own as long as you hold it. */
  .up:not(.on)::after {
    inset: 3px 1px 5px;
    border-radius: 10px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    clip-path: none;
    transform: none;
  }

  .held:not(.on)::after {
    opacity: 1;
  }

  .name {
    display: flex;
    flex: 1;
    gap: 9px;
    align-items: center;
    min-width: 0;
    height: 28px;
    padding: 0 6px 0 9px;
    border: 0;
    border-radius: 9px;
    background: none;
    color: var(--quiet);
    font-weight: 500;
    outline-offset: -2px;
    transition: background-color 140ms ease, color 160ms ease;
  }

  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab:not(.on):hover .name {
    color: var(--ink);
  }

  .tabs:not(.moving) .tab:not(.on):hover .name {
    background: var(--hover);
  }

  .on .name {
    color: var(--ink);
  }

  .name i,
  .bead {
    flex-shrink: 0;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--bead), var(--color);
    opacity: 0.6;
    transition: opacity 160ms ease, box-shadow 160ms ease, transform 220ms var(--ease-out);
  }

  .on .name i,
  .bead {
    opacity: 1;
  }

  .on .name i,
  .held .name i {
    box-shadow: 0 0 7px color-mix(in srgb, var(--color) 70%, transparent);
  }

  .held .name i {
    opacity: 1;
    transform: scale(1.35);
  }

  .shut {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 21px;
    height: 21px;
    padding: 0;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--quiet);
    opacity: 0;
    transition: opacity 120ms ease, background-color 140ms ease;
  }

  .tab:is(.on, :hover, :focus-within) .shut {
    opacity: 1;
  }

  .shut:hover {
    background: var(--well);
    color: var(--ink);
  }

  .shut path {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-width: 1.7;
  }

  .more {
    flex-shrink: 0;
    align-self: center;
    margin-left: 8px;
  }

  .plus {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 9px;
    color: var(--quiet);
    transition: background-color 140ms ease, box-shadow 140ms ease, color 140ms ease;
  }

  .plus:hover,
  .more :global([aria-expanded='true'] > .plus) {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
  }

  .more :global([aria-expanded='true'] > .plus) {
    box-shadow: var(--pressed);
  }

  /* A field to click on. Typing happens in the window that opens. */
  .find {
    gap: 5px;
    padding: 0 5px 0 10px;
    background: var(--well);
    box-shadow: var(--well-shadow), 0 0 0 1px transparent; /* as wide as on hover, or its sides don't come up together */
    color: var(--quiet);
    font-weight: 400;
  }

  .find span {
    margin: 0 12px 0 3px;
  }

  .find:hover {
    color: var(--ink);
    box-shadow: var(--well-shadow), 0 0 0 1px var(--lamp);
  }

  .pages {
    display: grid;
    flex: 1;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    min-height: 0;
  }

  .page {
    grid-area: 1 / 1;
  }

  .pages,
  .page {
    background: var(--card) var(--sheet);
    box-shadow: inset 0 1px 0 var(--hi), 0 0 0 1px var(--rim);
  }

  .front {
    z-index: 1;
    animation: front 200ms ease;
  }

  /* Not before it has something to show. */
  .front:has(> :global(.waiting)) {
    opacity: 0;
    animation: none;
  }

  @keyframes front {
    from {
      opacity: 0.01;
    }
  }

  @media (max-width: 860px) {
    .find :is(span, .cap) {
      display: none;
    }

    .find {
      padding: 0 8px;
    }
  }

  @media (max-width: 620px) {
    .strip {
      padding-right: 8px;
    }

    .home {
      padding: 0 7px;
    }

    .home span {
      display: none;
    }

    .tabs {
      padding: 0 9px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .tab::after,
    .tab::before {
      transition: none;
    }

    .front {
      animation: none;
    }

    .moving .tab {
      transition: none;
    }
  }
</style>
