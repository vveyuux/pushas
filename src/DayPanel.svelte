<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { keyOf, tone } from './activity'
  import { api, type Account, type Commit, type Commits, type Repo } from './api'
  import { commitCount, language, repoCount, t } from './i18n.svelte'
  import Letter from './Letter.svelte'

  /** What you did on one day. Grows out of that day's dots. */
  let {
    day,
    x,
    bottom,
    commits,
    repos,
    accounts,
    before,
    after,
    onstep,
    onclose,
    ongraph,
  }: {
    day: string
    x: number // the middle of the day, from the left of the window
    bottom: number // just above the dots, from the bottom of the window
    commits: Commits
    repos: Repo[]
    accounts: Account[]
    before: boolean
    after: boolean
    onstep: (by: 1 | -1) => void
    onclose: () => void
    ongraph: (repo: Repo) => void
  } = $props()

  const WIDTH = Math.min(400, innerWidth - 16)
  const left = $derived(Math.round(Math.min(innerWidth - WIDTH - 8, Math.max(8, x - WIDTH / 2)))) // on a whole pixel, or the icons sit beside the middle of their buttons
  const caret = $derived(Math.min(WIDTH - 24, Math.max(24, x - left)))

  // The counts are here already, so the panel has its full size before git answers with the messages.
  const groups = $derived(
    repos
      .map((repo) => ({
        repo,
        account: accounts.find((a) => a.id === repo.account),
        count: Object.values(commits[repo.path]?.[day] ?? {}).reduce((sum, n) => sum + n, 0),
      }))
      .filter((g) => g.count)
      .sort((a, b) => b.count - a.count),
  )
  const total = $derived(groups.reduce((n, g) => n + g.count, 0))
  const most = $derived(groups.length > 2 ? 3 : groups.length === 2 ? 5 : 9)

  let found = $state.raw<{ day: string; commits: Record<string, Commit[]> }>()
  $effect(() => {
    const wanted = day
    let here = true // `day` can't be read any more once the panel closes
    const show = (commits: Record<string, Commit[]>) => here && (found = { day: wanted, commits })
    api.commitsOn(wanted).then(show, () => show({}))
    return () => (here = false)
  })

  const shown = $derived(
    groups.map((group) => {
      const size = group.count === most + 1 ? group.count : Math.min(group.count, most) // never "1 more"
      const list = found?.day === day ? (found.commits[group.repo.path] ?? []) : Array<undefined>(group.count).fill(undefined)
      return { ...group, lines: list.slice(0, size), rest: group.count - size }
    }),
  )

  const title = $derived.by(() => {
    const date = new Date(`${day}T12:00`)
    const year = date.getFullYear() === new Date().getFullYear() ? undefined : 'numeric'
    return date.toLocaleDateString(language.now, { weekday: 'long', day: 'numeric', month: 'long', year })
  })

  let panel: HTMLElement
  let body: HTMLElement
  let step = $state(0)

  // Another day has another height, and so has a commit with a warning under it.
  let tall = 0
  let motion: Animation | undefined
  let settling = $state(false) // too low for what is in it, but not for long
  $effect.pre(() => {
    void shown
    tall = body?.offsetHeight ?? 0
  })
  $effect(() => {
    void shown
    motion?.cancel() // or the height would be the one it had halfway
    const goal = body.offsetHeight
    if (!tall || tall === goal || prefersReducedMotion.current) return void (settling = false)
    settling = body.scrollHeight <= body.clientHeight
    motion = body.animate({ height: [`${tall}px`, `${goal}px`] }, { duration: 320, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' })
    motion.onfinish = () => (settling = false)
  })

  function go(by: 1 | -1) {
    step = by
    onstep(by)
  }

  function outside(event: Event) {
    const target = event.target as Element
    // A press on another day moves the panel there. Its graph opens on top of it.
    if (!panel.contains(target) && !target.closest?.('.days, dialog')) onclose()
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && !document.querySelector('dialog[open]')) onclose()
  }

  const grow = (_: Element, { duration }: { duration: number }) => ({
    duration,
    easing: cubicOut,
    css: (now: number, away: number) => `opacity: ${now}; ${prefersReducedMotion.current ? '' : `transform: translateY(${away * 14}px) scale(${1 - away * 0.1})`}`,
  })
</script>

<svelte:window onpointerdowncapture={outside} onresize={onclose} {onkeydown} />

<div
  bind:this={panel}
  class="panel"
  role="dialog"
  aria-label={title}
  popover="manual"
  {@attach (node) => node.showPopover()}
  in:grow={{ duration: 260 }}
  out:grow={{ duration: 150 }}
  style:width="{WIDTH}px"
  style:translate="{left}px"
  style:bottom="{bottom}px"
  style:max-height="{innerHeight - bottom - 44}px"
  style:transform-origin="{caret}px 100%"
  style:--step={step}
>
  <span class="caret" style:transform="translateX({caret}px) rotate(45deg)"></span>
  <header>
    <div>
      {#key day}
        <h2>{title}</h2>
        <p>{t('{commits} in {repos}', { commits: commitCount(total), repos: repoCount(groups.length) })}</p>
      {/key}
    </div>
    <button class="round" aria-label={t('Earlier day')} title={t('Earlier day')} disabled={!before} onclick={() => go(-1)}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M7.75 2.5L4.25 6l3.5 3.5" /></svg>
    </button>
    <button class="round" aria-label={t('Later day')} title={t('Later day')} disabled={!after} onclick={() => go(1)}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M4.25 2.5L7.75 6l-3.5 3.5" /></svg>
    </button>
    <button class="round" aria-label={t('Dismiss')} title={t('Dismiss')} onclick={onclose}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
    </button>
  </header>

  <div class={['body', { settling }]} bind:this={body}>
    {#key day}
      {#each shown as { repo, account, count, lines, rest }, g (repo.path)}
        <section style:--n={Math.min(g, 6)} style:--color={tone(account?.id ?? 'none', accounts)}>
          <button class="repo" onclick={() => ongraph(repo)}>
            <Letter label={repo.name} color="var(--color)" size={30} />
            <span class="name"><strong>{repo.name}</strong><span>{account?.label ?? t('No account')} · {commitCount(count)}</span></span>
            <span class="open">{t('History')}<svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true"><path d="M4.25 2.5L7.75 6l-3.5 3.5" /></svg></span>
          </button>
          <ul>
            {#each lines as commit, i (i)}
              {#if commit}
                <li style:--dot={tone(keyOf(commit.email, account), accounts)}>
                  <span class="subject" title={commit.subject}>{commit.subject}</span>
                  <time>{commit.time}</time>
                  {#if keyOf(commit.email, account) === 'wrong'}<span class="why">{t('Made as {email}', { email: commit.email })}</span>{/if}
                </li>
              {:else}
                <li class="waiting"><span class="subject" style:width="{72 - ((i * 23) % 40)}%"></span></li>
              {/if}
            {/each}
          </ul>
          {#if rest}<button class="more" onclick={() => ongraph(repo)}>{t('{n} more', { n: rest })}</button>{/if}
        </section>
      {/each}
    {/key}
  </div>
</div>

<style>
  .panel {
    position: fixed;
    inset: auto auto auto 0;
    margin: 0;
    padding: 0;
    overflow: visible;
    border: 0;
    border-radius: 20px;
    background: var(--card) var(--sheet);
    color: var(--ink);
    box-shadow: var(--float);
  }

  .panel:popover-open {
    display: flex;
    flex-direction: column;
  }

  /* It slides from day to day, and its corner keeps pointing at the dots. */
  @media (prefers-reduced-motion: no-preference) {
    .panel {
      transition: translate 360ms var(--ease-out);
    }

    .caret {
      transition: transform 360ms var(--ease-out);
    }
  }

  .caret {
    position: absolute;
    bottom: -6px;
    left: -7px;
    width: 14px;
    height: 14px;
    border-radius: 0 0 4px;
    background: var(--card);
    box-shadow: 1px 1px 0 var(--rim);
  }

  header {
    position: relative;
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 16px 14px 12px 20px;
  }

  header div {
    flex: 1;
    min-width: 0;
  }

  h2 {
    font-size: 18px;
    line-height: 1.3;
  }

  p {
    color: var(--quiet);
    font-size: 13px;
  }

  h2,
  p {
    animation: turn 300ms var(--ease-out);
  }

  .round {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--quiet);
    transition: background-color 140ms ease, box-shadow 140ms ease, opacity 140ms ease;
  }

  .round:hover:not(:disabled) {
    background-color: var(--tile-hover);
    color: var(--ink);
  }

  .round:active:not(:disabled) {
    box-shadow: var(--pressed);
  }

  .round:disabled {
    opacity: 0.3;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.6;
  }

  .body {
    position: relative; /* above the corner */
    min-height: 0;
    padding: 0 0 12px 10px;
    overflow: hidden scroll; /* the bar always has its place, or the lines would change their width */
    border-radius: 0 0 20px 20px;
  }

  .body::-webkit-scrollbar-track:disabled,
  .settling::-webkit-scrollbar-track,
  .settling::-webkit-scrollbar-thumb {
    background: none;
  }

  section {
    animation: turn 280ms var(--ease-out) calc(var(--n) * 30ms) backwards;
  }

  section + section {
    margin-top: 6px;
  }

  .repo {
    display: flex;
    gap: 12px;
    align-items: center;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 12px;
    background: none;
    text-align: left;
    transition: background-color 140ms ease;
  }

  .repo:hover {
    background: var(--hover);
  }

  .name {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .name > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name strong {
    font-size: 15px;
    font-weight: 500;
  }

  .name span {
    color: var(--quiet);
    font-size: 13px;
  }

  .open {
    display: flex;
    gap: 5px;
    align-items: center;
    color: var(--quiet);
    font-size: 13px;
    white-space: nowrap;
  }

  .open svg {
    transition: transform 200ms var(--ease-out);
  }

  .repo:hover .open {
    color: var(--ink);
  }

  .repo:hover .open svg {
    transform: translateX(3px);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 12px;
    align-items: baseline;
    min-height: 26px;
    padding: 2px 10px 2px 43px;
  }

  /* The dots of the day, strung on a line under the letter. */
  li::before,
  li::after {
    content: '';
    position: absolute;
    left: 20px;
  }

  li::before {
    top: 9px;
    z-index: 1;
    width: 8px;
    height: 8px;
    margin-left: -3px;
    border-radius: 50%;
    background: var(--dot, var(--line));
    box-shadow: var(--led);
  }

  li::after {
    inset-block: 0;
    width: 2px;
    background: color-mix(in srgb, var(--color) 35%, transparent);
  }

  li:last-child::after {
    bottom: auto;
    height: 13px;
  }

  .subject {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  li:not(.waiting) > * {
    animation: show 220ms ease;
  }

  .waiting .subject {
    height: 8px;
    border-radius: 4px;
    background: var(--well);
    transform: translateY(7px);
  }

  time {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  .why {
    grid-column: 1 / -1;
    padding-bottom: 3px;
    color: var(--alert-text);
    font-size: 12.5px;
    overflow-wrap: anywhere;
  }

  .more {
    margin: 0 0 2px 35px;
    padding: 2px 8px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--quiet);
    font-size: 13px;
  }

  .more:hover {
    background: var(--hover);
    color: var(--ink);
  }

  @keyframes turn {
    from {
      opacity: 0;
      transform: translate(calc(var(--step) * 18px), calc((1 - var(--step) * var(--step)) * 8px));
    }
  }

  @keyframes show {
    from {
      opacity: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    section,
    h2,
    p {
      animation: none;
    }
  }
</style>
