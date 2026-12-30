<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { SvelteSet } from 'svelte/reactivity'
  import { api, type Account, type Entry, type Place } from './api'
  import { foil } from './foil'
  import Foil from './Foil.svelte'
  import Folder, { shades } from './Folder.svelte'
  import { behind, hostName } from './hosts'
  import { answer, repoCount, t } from './i18n.svelte'
  import { bar, leave, show } from './leave'
  import Letter from './Letter.svelte'
  import { logoOf } from './logos'
  import { play } from './sound.svelte'

  /** Looks into folders, one level at a time, to choose repos or a project that has no git yet. */
  let { place, accounts, onadd, onstart, onclose }: { place: Place; accounts: Account[]; onadd: (paths: string[]) => void; onstart: (path: string) => void; onclose: () => void } = $props()

  let trail = $state.raw(untrack(() => [place])) // from the first folder to the one on screen
  const now = $derived(trail.at(-1)!)
  let deeper = $state(true) // which way the last step went
  let error = $state('')
  let tall = $state(0)
  let view = $state<HTMLElement>()
  let coming = false

  const inside = (entries: Entry[]) => entries.flatMap((e) => e.repos.map((r) => r.path))
  const picked = new SvelteSet(untrack(() => inside(place.entries)))
  const total = $derived(inside(now.entries).length)
  const listed = $derived(now.entries.some((e) => e.listed))
  const bare = $derived(!total && !listed)
  /** The chosen ones in the folder on screen. Those elsewhere stay chosen for when you go back. */
  const here = $derived.by(() => {
    const root = now.path.replace(/[\\/]$/, '')
    return trail.length > 1 ? [...picked].filter((p) => p.startsWith(root) && /^([\\/]|$)/.test(p.slice(root.length))) : [...picked]
  })

  const logo = (host: string | null) => (host ? logoOf(host, accounts)?.path : undefined)

  const count = (entry: Entry) => entry.repos.filter((r) => picked.has(r.path)).length

  /** All of them, or none when all of them were. */
  function toggle(entry: Entry) {
    const on = count(entry) < entry.repos.length
    for (const { path } of entry.repos) on ? picked.add(path) : picked.delete(path)
    play.flip(on)
  }

  async function enter(entry: Entry) {
    if (coming) return
    coming = true
    error = ''
    play.folder(true)
    try {
      const next = await api.browse([entry.path])
      deeper = true
      trail = [...trail, next]
      await tick()
      view?.scrollTo(0, 0)
      view?.querySelector<HTMLElement>('.grid:last-child button')?.focus({ preventScroll: true })
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
    coming = false
  }

  /** To the folder at this place in the trail. */
  async function back(to: number) {
    if (to < 0 || to >= trail.length - 1) return
    const from = trail[to + 1].path
    error = ''
    play.folder(false)
    deeper = false
    trail = trail.slice(0, to + 1)
    await tick()
    view?.querySelector<HTMLElement>(`.grid:last-child [data-path="${CSS.escape(from)}"]`)?.focus()
  }

  /** The level you leave goes past you, or away from you. */
  function pass(_: HTMLElement) {
    const by = prefersReducedMotion.current ? 0 : deeper ? 0.12 : -0.08
    return { duration: 200, easing: cubicOut, css: (t: number, u: number) => `opacity: ${t}; transform: scale(${1 + by * u})` }
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== 'Backspace' && !(event.altKey && event.key === 'ArrowLeft')) return
    event.preventDefault()
    back(trail.length - 2)
  }
</script>

<dialog
  {@attach show}
  out:leave|global
  {onclose}
  {onkeydown}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="folders-title">
  <h2 id="folders-title">{t('Choose what to add')}</h2>
  <div class="where">
    {#if trail.length > 1}
      <button class="round" aria-label={t('Back')} title={t('Back')} onclick={() => back(trail.length - 2)}>
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M7.750 2.500L4.250 6l3.500 3.500" /></svg>
      </button>
      <nav aria-label={t('Folders')}>
        {#each trail as step, i (step.path)}
          {#if i}<svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true"><path d="M4.500 2.500L8 6 4.500 9.500" /></svg>{/if}
          <button aria-current={i === trail.length - 1} title={step.path} onclick={() => back(i)}>{step.name || t('Dropped here')}</button>
        {/each}
      </nav>
    {:else}
      <p>
        {bare
          ? t('There is no git in {name} yet. Open a folder to look inside, or initialize git in a project.', { name: now.name || t('Dropped here') })
          : total
            ? t('Found {repos}. Press one to leave it out, or open a folder to choose inside.', { repos: repoCount(total) })
            : t('Every repo in here is in the list. Open a folder to look inside.')}
      </p>
    {/if}
  </div>

  <div class="view calm" bind:this={view} {@attach bar} style:height={tall ? `${tall}px` : null}>
    {#key now}
      <div class={['grid', { deeper }]} bind:offsetHeight={tall} out:pass>
        {#each now.entries as entry, n (entry.path)}
          {const on = $derived(count(entry))}
          {const all = $derived(entry.repos.length > 0 && on === entry.repos.length)}
          <div class="card" style:--n={Math.min(n, 11)} {@attach foil}>
            {#if entry.git}
              {const host = $derived(entry.repos[0]?.host)}
              {const mark = $derived(logo(host))}
              {const at = $derived(host ? hostName(behind(host)) : t('No host yet'))}
              <button
                class={['paper', { on, known: !entry.repos.length }]}
                aria-pressed={on > 0}
                disabled={!entry.repos.length}
                onclick={() => toggle(entry)}
              >
                <span class="sheet"><Foil turn={n % 7} logo={mark} pale={!host} /></span>
                <Letter label={entry.name} color={on ? '#3d3765' : 'var(--quiet)'} size={52} />
                <span class="info" title={entry.path}>
                  <strong>{entry.name}</strong>
                  <span>
                    {#if mark}<svg class="logo" viewBox="0 0 24 24" width="14" height="14" role="img" aria-label={at} aria-hidden={entry.repos.length === 1}><path d={mark} /></svg>{/if}
                    {!entry.repos.length ? t('In the list') : entry.repos.length > 1 ? t('With {n} more inside', { n: entry.repos.length - 1 }) : at}
                  </span>
                </span>
                {#if entry.repos.length}<span class={['mark', { on }]}><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d={on ? 'M3.5 8.5l3 3 6-7' : 'M8 3v10M3 8h10'} /></svg></span>{/if}
              </button>
            {:else}
              <button class={['folder', { on: all, plain: !entry.repos.length }]} data-path={entry.path} aria-label={t('Open {name}', { name: entry.name })} title={entry.path} onclick={() => enter(entry)}>
                <Folder
                  papers={entry.repos.length
                    ? entry.repos.slice(0, 3).map(({ name, host }) => ({ name, logo: logo(host) }))
                    : shades([entry.name], '#8b8b95')}
                >
                  <span class="info"><strong>{entry.name}</strong><span>{entry.repos.length ? (on && !all ? t('{done} of {total}', { done: on, total: entry.repos.length }) : repoCount(entry.repos.length)) : entry.listed ? t('All in the list') : t('No git yet')}</span></span>
                </Folder>
              </button>
              {#if entry.repos.length}
                <button class={['mark', { on: all, some: on && !all }]} aria-pressed={all ? true : on ? 'mixed' : false} aria-label={t('All repos in {name}', { name: entry.name })} title={t('All repos in {name}', { name: entry.name })} onclick={() => toggle(entry)}>
                  <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d={all ? 'M3.5 8.5l3 3 6-7' : on ? 'M3.500 8h9' : 'M8 3v10M3 8h10'} /></svg>
                </button>
              {:else if entry.start}
                <button class="button start" aria-label={t('Initialize git in {name}', { name: entry.name })} onclick={() => (play.tap(), onstart(entry.path))}>{t('Initialize')}</button>
              {/if}
            {/if}
          </div>
        {:else}
          <p class="none">{t('There are no folders in here.')}</p>
        {/each}
      </div>
    {/key}
  </div>

  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <footer>
    <button class="button" onclick={onclose}>{t('Cancel')}</button>
    {#if bare && now.start}
      <button class={['button', { main: !here.length }]} onclick={() => (play.tap(), onstart(now.path))}>{t('Initialize git in {name}', { name: now.name })}</button>
    {/if}
    {#if here.length || !(bare && now.start)}
      <button class="button main" disabled={!here.length} onclick={() => onadd(here)}>
        {here.length ? t('Add {repos}', { repos: repoCount(here.length) }) : t('Choose a repo')}
      </button>
    {/if}
  </footer>
</dialog>

<style>
  dialog {
    width: min(716px, calc(100vw - 24px));
    max-height: calc(100vh - 48px);
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  p {
    color: var(--quiet);
  }

  .where {
    display: flex;
    gap: 8px;
    align-items: center;
    min-height: 30px;
    margin-top: 2px;
  }

  .where nav {
    display: flex;
    gap: 2px;
    align-items: center;
    min-width: 0;
    overflow: hidden;
  }

  .where nav button {
    padding: 3px 8px;
    overflow: hidden;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--quiet);
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: background-color 140ms ease, color 140ms ease;
  }

  .where nav button:hover {
    background: var(--hover);
    color: var(--ink);
  }

  .where nav [aria-current='true'] {
    flex-shrink: 0;
    color: var(--ink);
    font-weight: 600;
  }

  .round {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .round:active {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  svg {
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  /* As high as what is in it. Both levels lie on the same place while one goes. */
  .view {
    display: grid;
    min-height: 120px;
    margin: 0 -24px;
    transition: height 320ms var(--ease-out);
  }

  .grid {
    display: grid;
    grid-area: 1 / 1;
    grid-template-columns: repeat(auto-fill, 204px);
    gap: 26px 24px;
    align-self: start;
    justify-content: center;
    padding: 30px 14px 28px 28px; /* three folders fit, and beside the scrollbar they are in the middle */
  }

  /* The level that goes takes no clicks. */
  .grid:not(:last-child) {
    pointer-events: none;
  }

  .none {
    grid-column: 1 / -1;
    padding: 24px 0;
    text-align: center;
  }

  .card {
    position: relative;
    width: 204px;
    height: 160px;
    animation: farther 320ms var(--ease-out) calc(var(--n) * 34ms) both;
  }

  .deeper .card {
    animation-name: closer;
  }

  .folder,
  .paper {
    position: relative;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: 16px;
    background: none;
    color: var(--ink);
    text-align: left;
  }

  .folder.on {
    --glass: color-mix(in srgb, var(--ink) 78%, transparent);
    --shine: rgb(255 255 255 / 0.12);
    --back: color-mix(in srgb, var(--ink) 45%, var(--card));
    color: var(--on-ink);
  }

  .plain {
    color: var(--quiet);
  }

  /* A repo is a sheet with its letter. It is foil when you take it, and turns a little to the light. */
  .paper {
    display: flex;
    align-items: flex-start;
    height: 136px;
    margin-top: 24px;
    padding: 16px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: scale 220ms var(--ease-out), box-shadow 180ms ease, color 180ms ease;
  }

  .paper > .sheet {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.8), 0 10px 20px -8px var(--dusk);
    opacity: 0;
    transition: opacity 180ms ease;
  }

  .paper.on {
    --unlit: rgb(38 34 74 / 0.13);
    color: #26223f;
  }

  .paper.on > .sheet {
    opacity: 1;
  }

  .paper > :global(svg) {
    position: relative;
  }

  @media (prefers-reduced-motion: no-preference) {
    :global(.card[data-shines]) .paper.on {
      transform: perspective(620px) rotateX(calc((0.5 - var(--foil-y)) * 13deg)) rotateY(calc((var(--foil-x) - 0.5) * 13deg));
      will-change: transform;
    }
  }

  .paper:active:not(:disabled) {
    scale: 0.97;
  }

  .known {
    background: none;
    box-shadow: inset 0 0 0 1.5px var(--line);
    color: var(--quiet);
  }

  .card .info,
  .mark {
    position: absolute;
  }

  .info {
    display: grid;
    right: 60px;
    bottom: 12px;
    left: 15px;
  }

  .known .info {
    right: 15px;
  }

  .plain .info {
    right: 104px;
  }

  .info > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .info strong {
    font-size: 15px;
    font-weight: 600;
  }

  .info span {
    font-size: 13px;
    opacity: 0.8;
  }

  .paper .info span {
    opacity: 0.86;
  }

  .logo {
    margin-right: 4px;
    fill: currentColor;
    stroke: none;
    vertical-align: -2px;
  }

  .mark {
    display: grid;
    right: 14px;
    bottom: 14px;
    z-index: 4;
    place-items: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
    transition: background-color 180ms ease, color 180ms ease, box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .mark.on {
    background: var(--card) var(--sheen);
    color: var(--ink);
  }

  .mark.some {
    background: var(--tint) var(--gloss);
    color: #fff;
  }

  .mark:active,
  .paper:active .mark {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .start {
    position: absolute;
    right: 12px;
    bottom: 14px;
    z-index: 4;
  }

  .error {
    margin-bottom: 12px;
    color: var(--alert-text);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 4px;
  }

  footer .button {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  @keyframes closer {
    from {
      opacity: 0;
      transform: scale(0.9);
    }
  }

  @keyframes farther {
    from {
      opacity: 0;
      transform: scale(1.07);
    }
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @media (max-width: 500px) {
    .grid {
      grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
      gap: 18px 12px;
    }

    .card {
      width: auto;
    }

    .plain .info {
      bottom: 46px;
      right: 15px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .card,
    .deeper .card {
      animation-name: appear;
    }

    .view {
      transition: none;
    }
  }
</style>
