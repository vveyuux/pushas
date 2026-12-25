<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { keyOf, tone } from './activity'
  import { api, type Account, type Commit, type Repo } from './api'
  import { hues, paint, read } from './color'
  import { cut, history, lay, readRefs, type Edge } from './graph'
  import { answer, language, t } from './i18n.svelte'
  import { leave } from './leave'
  import Letter from './Letter.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'

  /** Every branch of a repo, one color each. Opened from a day, it starts at that day's commits. */
  let {
    repo,
    day,
    accounts,
    email,
    onclose,
  }: { repo: Repo; day?: string; accounts: Account[]; email: string; onclose: () => void } = $props()

  const ROW = 36
  const PAD = 14

  let all = $state.raw<Commit[]>()
  let scope = $state<'all' | 'head'>('all')
  let error = $state('')
  let list = $state<HTMLElement>()
  let field = $state<HTMLInputElement>()
  let width = $state(0)
  let height = $state(0)
  let top = $state(0)
  let picked = $state(0)
  let hot = $state(-1) // the branch under the pointer
  let fresh = $state(false) // while the lines draw themselves
  let copied = $state(false)
  let query = $state('')

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const mine = $derived(new Set([email, ...accounts.map((a) => a.email)].map((e) => e.toLowerCase())))
  const head = $derived(all?.find((c) => c.refs.startsWith('HEAD'))?.id)
  const own = $derived(all && head ? history(all, head) : [])
  const commits = $derived(scope === 'head' ? own : (all ?? []))
  const plan = $derived(lay(commits, head))
  const keys = $derived(commits.map((c) => (mine.has(c.email) ? keyOf(c.email, account) : 'other')))
  const chosen = $derived(commits[picked])

  // The current branch has the account's color, the others take turns. None is orange, that means a wrong account.
  const colors = $derived.by(() => {
    const first = account ? read(account.color).hue : hues[0]
    const rest = [160, 300, 215, 92, 350, 264, 125].filter((hue) => hue !== first)
    const shade = (hue: number) => `light-dark(${paint(hue, 7)}, ${paint(hue, 4)})`
    return (branch: number) => shade(branch ? rest[(branch - 1) % rest.length] : first)
  })

  // Rows are commits (by number) and the days between them (by date).
  // Rebased commits can carry an older day than their neighbors, so a new day only starts going back in time.
  const sheet = $derived.by(() => {
    const items: (number | string)[] = []
    const days: string[] = []
    const slot: number[] = []
    let now = ''
    commits.forEach((c, i) => {
      if (!now || c.day < now) {
        now = c.day
        items.push(now)
        days.push(now)
      }
      slot.push(items.length)
      items.push(i)
      days.push(now)
    })
    slot.push(items.length) // where lines to older commits run off
    return { items, days, slot }
  })

  const first = $derived(Math.max(0, Math.floor(top / ROW) - 3))
  const last = $derived(Math.min(sheet.items.length, Math.ceil((top + height) / ROW) + 3))
  const seen = $derived(sheet.items.slice(first, last).map((item, i) => ({ item, slot: first + i })))
  const rows = $derived(
    seen.flatMap(({ item: i, slot }) => (typeof i === 'number' ? [{ i, slot, commit: commits[i], refs: readRefs(commits[i].refs) }] : [])),
  )
  const edges = $derived(plan.edges.filter((e) => sheet.slot[e.from] < last && sheet.slot[e.to] >= first))
  const today = $derived(sheet.days[Math.floor((top + 6) / ROW)])

  // Only as wide as the lanes on screen need, so the messages stay close to their dots.
  const lanes = $derived(Math.ceil(Math.max(2, ...edges.map((e) => Math.max(e.a, e.via, e.b) + 1)) / 2) * 2)
  const pitch = $derived(Math.min(18, (width < 620 ? 120 : 250) / lanes))
  const gutter = $derived(PAD * 2 + lanes * pitch)
  const px = (lane: number) => PAD + (lane + 0.5) * pitch
  const py = (slot: number) => (slot + 0.5) * ROW

  /** Sideways on the row of a commit, straight down in between, with round corners. */
  function path({ from, to, a, via, b }: Edge) {
    const [x, end] = [px(via), py(sheet.slot[to])]
    const start = py(sheet.slot[from])
    const round = Math.min(11, pitch * 0.7)
    const out = via === a ? '' : `H${x - Math.sign(via - a) * round}Q${x} ${start} ${x} ${start + round}`
    const back = via === b ? `V${end}` : `V${end - round}Q${x} ${end} ${x + Math.sign(b - via) * round} ${end}H${px(b)}`
    return `M${px(a)} ${start}${out}${back}`
  }

  const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean))
  const texts = $derived(
    commits.map((c) => `${c.subject}\n${c.name}\n${c.email}\n${c.day}\n${readRefs(c.refs).map((r) => r.name).join('\n')}`.toLowerCase()),
  )
  const found = $derived(
    words.length
      ? commits.flatMap((c, i) => (words.every((w) => texts[i].includes(w) || (w.length > 3 && c.id.startsWith(w))) ? [i] : []))
      : [],
  )
  const hits = $derived(new Set(found))
  const ticks = $derived(new Set(found.map((i) => Math.round((sheet.slot[i] / sheet.items.length) * 200) / 2)))

  const short = (day: string) => date(day, { day: 'numeric', month: 'short' })
  const long = (day: string) => {
    const back = Math.round((new Date().setHours(12, 0, 0, 0) - +new Date(`${day}T12:00`)) / 864e5)
    return back === 0 ? t('Today') : back === 1 ? t('Yesterday') : date(day, { weekday: 'long', day: 'numeric', month: 'long' })
  }
  function date(day: string, style: Intl.DateTimeFormatOptions) {
    const year = day.startsWith(`${new Date().getFullYear()}`) ? undefined : 'numeric'
    return new Date(`${day}T12:00`).toLocaleDateString(language.now, { ...style, year })
  }

  /** `Merge commit '40 letters'` hides the rest of the message. */
  const brief = (subject: string) => subject.replace(/\b([0-9a-f]{7})[0-9a-f]{33}\b/g, '$1')

  const who = (c: Commit) =>
    mine.has(c.email) ? (accounts.find((a) => a.email.toLowerCase() === c.email)?.label ?? t('You')) : c.name

  let calm: ReturnType<typeof setTimeout>
  function unroll() {
    fresh = true
    clearTimeout(calm)
    calm = setTimeout(() => (fresh = false), 1300)
  }

  onMount(async () => {
    try {
      all = await api.graph(repo.path)
    } catch (e) {
      error = answer(String(e))
      return
    }
    const start = day ? commits.findIndex((c, i) => c.day === day && keys[i] !== 'other') : commits.findIndex((c) => c.id === head)
    picked = Math.max(0, start)
    unroll()
    await tick()
    list?.focus()
    // The heading of the day stays in view.
    if (list && picked) list.scrollTop = top = Math.max(0, (sheet.slot[picked] - 2) * ROW)
  })

  function pick(row: number) {
    if (row === picked) return
    play.tick(row % 11)
    picked = row
    copied = false
  }

  function reveal() {
    if (!list) return
    const at = sheet.slot[picked] * ROW
    if (at > list.scrollTop + ROW && at < list.scrollTop + height - ROW * 2) return
    const to = at - height / 2 + ROW
    const near = Math.abs(to - list.scrollTop) < height * 3 && !prefersReducedMotion.current
    list.scrollTo({ top: to, behavior: near ? 'smooth' : 'instant' })
  }

  let start = 0 // where the search began, so typing more never skips a match
  function search(text: string) {
    if (!words.length) start = picked
    query = text
    if (!found.length) return
    pick(found.find((i) => i >= start) ?? found[0])
    reveal()
  }

  function seek(by: 1 | -1) {
    if (!found.length) return
    const at = found.indexOf(picked)
    pick(found[at < 0 ? 0 : (at + by + found.length) % found.length])
    reveal()
  }

  async function show(next: 'all' | 'head') {
    const id = chosen?.id
    scope = next
    hot = -1
    fresh = false
    picked = Math.max(0, commits.findIndex((c) => c.id === id))
    await tick()
    if (list) list.scrollTop = top = Math.max(0, sheet.slot[picked] * ROW - height / 3)
    unroll()
  }

  function onlist(event: KeyboardEvent) {
    const page = Math.floor(height / ROW) - 2
    const by = { ArrowDown: 1, ArrowUp: -1, PageDown: page, PageUp: -page, Home: -Infinity, End: Infinity }[event.key]
    if (!by || !commits.length || !list) return
    event.preventDefault()
    pick(Math.min(commits.length - 1, Math.max(0, picked + by)))
    const at = sheet.slot[picked] * ROW
    if (at < list.scrollTop + ROW * 2) list.scrollTop = at - ROW * 2
    else if (at > list.scrollTop + height - ROW * 2) list.scrollTop = at - height + ROW * 2
  }

  function onfield(event: KeyboardEvent) {
    if (event.key === 'Escape' && query) {
      event.preventDefault() // clears the search, the next one closes the dialog
      query = ''
    } else if (event.key === 'Enter' || (words.length && /^Arrow(Up|Down)$/.test(event.key))) {
      event.preventDefault()
      seek(event.shiftKey || event.key === 'ArrowUp' ? -1 : 1)
    } else if (/^(Arrow(Up|Down)|Page(Up|Down))$/.test(event.key)) onlist(event)
  }

  function onkeydown(event: KeyboardEvent) {
    if ((event.metaKey || event.ctrlKey) && event.key === 'f') {
      event.preventDefault()
      field?.select()
    }
  }

  async function copy(id: string) {
    await navigator.clipboard.writeText(id)
    play.success()
    copied = true
  }
</script>

{#snippet marked(text: string)}
  {#each cut(text, words) as part, i (i)}{#if part.hit}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}
{/snippet}

<svelte:window {onkeydown} />

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="graph-title">
  <header>
    <Letter label={repo.name} color={tone(account?.id ?? 'none', accounts)} size={44} />
    <div class="title">
      <h2 id="graph-title">{repo.name}</h2>
      <p>{repo.remote ?? repo.path}</p>
    </div>
    {#if commits.length}
      <div class={['find', { on: words.length }]}>
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><circle cx="7" cy="7" r="4.3" /><path d="M10.3 10.3l3.2 3.2" /></svg>
        <input
          bind:this={field}
          class="field"
          type="search"
          placeholder={t('Search commits')}
          aria-label={t('Search commits')}
          bind:value={() => query, search}
          onkeydown={onfield}
        />
        {#if words.length}
          <span class="count" role="status">
            {found.length ? t('{done} of {total}', { done: found.indexOf(picked) + 1, total: found.length }) : t('No matches')}
          </span>
          <button class="round" aria-label={t('Previous match')} title={t('Previous match')} disabled={!found.length} onclick={() => seek(-1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 7.5L6 4l3.5 3.5" /></svg>
          </button>
          <button class="round" aria-label={t('Next match')} title={t('Next match')} disabled={!found.length} onclick={() => seek(1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 4.5L6 8l3.5-3.5" /></svg>
          </button>
        {/if}
      </div>
      {#if own.length && own.length < all!.length}
        <Segments
          label={t('Branches shown')}
          options={[
            { name: t('All branches'), value: 'all' },
            { name: t('This branch'), value: 'head' },
          ]}
          value={scope}
          onpick={(next, _, i) => (play.tick(i * 4), show(next))}
        />
      {/if}
    {/if}
  </header>

  {#if error}
    <p class="empty bad">{error}</p>
  {:else if !all}
    <p class="empty wait">{t('Reading the history…')}</p>
  {:else if !commits.length}
    <p class="empty">{t('No commits in this repo yet')}</p>
  {:else}
    <div class={['view', { fresh, seeking: words.length, dim: hot >= 0 && !words.length }]} style:--gutter="{gutter}px" style:--row="{ROW}px">
      <!-- The list keeps the focus and handles the keys. -->
      <div
        bind:this={list}
        bind:clientHeight={height}
        bind:clientWidth={width}
        class="list"
        role="listbox"
        tabindex="0"
        aria-label={t('Git graph of {name}', { name: repo.name })}
        aria-activedescendant="commit-{picked}"
        onscroll={() => (top = list!.scrollTop)}
        onpointerleave={() => (hot = -1)}
        onkeydown={onlist}
      >
        <div class="all" style:height="{sheet.items.length * ROW}px">
          <span class="glow" style:transform="translateY({sheet.slot[picked] * ROW}px)" style:--color={colors(plan.branches[picked])}></span>

          <svg style:top="{first * ROW}px" width={gutter} height={(last - first) * ROW} viewBox="0 {first * ROW} {gutter} {(last - first) * ROW}" aria-hidden="true">
            {#each edges as edge (`${edge.from} ${edge.to} ${edge.via}`)}
              <path
                class={{ lit: edge.branch === hot, passing: sheet.slot[edge.from] < first && sheet.slot[edge.to] >= last }}
                d={path(edge)}
                pathLength="1"
                style:--color={colors(edge.branch)}
                style:--n={Math.max(0, sheet.slot[edge.from] - first)}
              />
            {/each}
            {#each rows as { commit, i, slot } (commit.id)}
              <g
                class={{ lit: plan.branches[i] === hot, hit: hits.has(i), other: keys[i] === 'other', merge: commit.parents.length > 1 }}
                style:--color={keys[i] === 'wrong' ? 'var(--alert)' : colors(plan.branches[i])}
                style:--n={slot - first}
              >
                {#if i === picked}<circle class="ping" cx={px(plan.lanes[i])} cy={py(slot)} r="9" /><circle class="halo" cx={px(plan.lanes[i])} cy={py(slot)} r="9" />{/if}
                <circle class="dot" cx={px(plan.lanes[i])} cy={py(slot)} r={commit.parents.length > 1 ? 4 : Math.min(5.5, 3 + pitch * 0.15)} />
              </g>
            {/each}
          </svg>

          {#each seen as { item, slot } (item)}
            {#if typeof item === 'string'}
              <h3 class={{ asked: item === day }} style:top="{slot * ROW}px" style:--n={slot - first}><span>{long(item)}</span></h3>
            {/if}
          {/each}
          {#each rows as { commit, i, slot, refs } (commit.id)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div
              id="commit-{i}"
              class={['row', { hit: hits.has(i), wrong: keys[i] === 'wrong', merge: commit.parents.length > 1 }]}
              role="option"
              tabindex="-1"
              aria-selected={i === picked}
              style:top="{slot * ROW}px"
              style:--n={slot - first}
              style:--color={colors(plan.branches[i])}
              onpointermove={() => (hot = plan.branches[i])}
              onclick={() => pick(i)}
            >
              {#each refs.slice(0, 2) as ref (ref.kind + ref.name)}
                <b class={[ref.kind, { current: ref.kind === 'branch' && commit.id === head }]} title={ref.name}>{ref.name}</b>
              {/each}
              {#if refs.length > 2}<b title={refs.map((r) => r.name).join('\n')}>+{refs.length - 2}</b>{/if}
              <span class="subject">{@render marked(brief(commit.subject))}</span>
              <span class={['who', { me: keys[i] !== 'other' }]} style:--dot={tone(keys[i], accounts)}>{@render marked(who(commit))}</span>
              <time>{commit.day === sheet.days[slot] ? commit.time : short(commit.day)}</time>
            </div>
          {/each}
        </div>
        {#if all.length === 3000}<p class="end">{t('Showing the latest {n} commits', { n: '3,000' })}</p>{/if}
      </div>

      {#if today}
        <div class={['now', { asked: today === day }]} aria-hidden="true">{#key today}<span class="swap">{long(today)}</span>{/key}</div>
      {/if}
      {#each ticks as at (at)}<i class="tick" style:top="{at}%"></i>{/each}
    </div>
  {/if}

  <footer>
    {#if chosen}
      {#key chosen.id}
        <div class="chosen">
          <strong>{brief(chosen.subject)}</strong>
          <span>{chosen.name} &lt;{chosen.email}&gt; · {short(chosen.day)} {chosen.time}</span>
          {#if keys[picked] === 'wrong' && account}
            <span class="bad">{t('Made as {email}, but this repo uses {label}.', { email: chosen.email, label: account.label })}</span>
          {/if}
        </div>
      {/key}
      <button class="button id" title={t('Copy the commit ID')} aria-label={t('Copy the commit ID')} onclick={() => copy(chosen.id)}>
        {#key copied}<span class="swap">{copied ? t('Copied') : chosen.id.slice(0, 7)}</span>{/key}
      </button>
    {/if}
    <button class="button main" onclick={onclose}>{t('Done')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(1040px, calc(100vw - 24px));
    max-width: none;
    height: min(820px, calc(100vh - 48px));
    max-height: none;
    padding: 20px 0 0;
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 14px;
    align-items: center;
    padding: 0 22px 16px 24px;
  }

  .title {
    flex: 1;
    min-width: 170px;
  }

  h2,
  .title p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    color: var(--quiet);
  }

  /* The search grows when it has something to say. */
  .find {
    display: flex;
    align-items: center;
    width: 210px;
    padding-right: 4px;
    border-radius: 999px;
    background: var(--well);
    transition: width 320ms var(--ease-out);
  }

  .find.on {
    width: 330px;
  }

  .find:has(input:focus-visible) {
    outline: 2px solid var(--ink);
  }

  .find > svg {
    flex-shrink: 0;
    margin: 0 -4px 0 12px;
    color: var(--quiet);
  }

  .field {
    flex: 1;
    min-width: 0;
    padding-block: 6px;
    outline: 0;
    background: none;
  }

  .field::-webkit-search-cancel-button {
    display: none;
  }

  .count {
    padding: 0 6px;
    color: var(--quiet);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .round {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    transition: background-color 140ms ease, transform 140ms var(--ease-out);
  }

  .round:hover:not(:disabled) {
    background: var(--line);
  }

  .round:active:not(:disabled) {
    transform: scale(0.9);
  }

  .round:disabled {
    opacity: 0.35;
  }

  header svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.6;
  }

  .view,
  .empty {
    position: relative;
    flex: 1;
    min-height: 0;
    background: var(--panel);
  }

  .list {
    height: 100%;
    overflow: hidden auto;
    outline: 0; /* the chosen commit shows the focus */
  }

  .empty {
    display: grid;
    place-items: center;
    padding: 24px;
  }

  /* Most repos answer before anyone could read this. */
  .wait {
    animation: show 300ms ease 350ms backwards;
  }

  .bad {
    color: var(--alert-text);
  }

  .all {
    position: relative;
  }

  .glow,
  .row,
  h3 {
    position: absolute;
    right: 6px;
    left: 6px;
    height: var(--row);
    margin: 0;
    border-radius: 11px;
  }

  /* The chosen commit is lit from its dot, in the color of its branch. */
  .glow {
    background: linear-gradient(90deg, color-mix(in oklab, var(--color) 30%, transparent), color-mix(in oklab, var(--color) 9%, transparent) 75%);
    transition: transform 240ms var(--ease-out);
  }

  .list:focus-visible .glow {
    background: linear-gradient(90deg, color-mix(in oklab, var(--color) 42%, transparent), color-mix(in oklab, var(--color) 15%, transparent) 75%);
  }

  .row,
  h3 {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 0 12px 0 calc(var(--gutter) - 2px);
    transition: padding-left 320ms var(--ease-out), opacity 200ms ease;
  }

  .row:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  h3,
  .now {
    align-items: flex-end;
    font-size: 12.5px;
    font-weight: 600;
  }

  h3 {
    padding-bottom: 4px;
    color: var(--quiet);
  }

  /* The day it was opened from. */
  .asked > span {
    padding: 0 9px;
    margin-left: -9px;
    border-radius: 999px;
    background: var(--ink);
    color: var(--on-ink);
  }

  /* The day at the top stays while its commits scroll by. */
  .now {
    position: absolute;
    inset: 0 12px auto 0;
    display: flex;
    height: 34px;
    padding: 0 0 5px calc(var(--gutter) + 4px);
    background: linear-gradient(var(--panel) 90%, transparent);
    color: var(--ink);
    pointer-events: none;
    transition: padding-left 320ms var(--ease-out);
  }

  .subject {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Merges only tie the branches together, so they step back. */
  .merge .subject {
    color: var(--quiet);
  }

  .wrong .subject,
  .wrong .who {
    color: var(--alert-text);
  }

  .who,
  time {
    flex-shrink: 0;
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .who {
    width: 132px;
    padding-left: 15px;
  }

  .me {
    color: var(--ink);
    background: radial-gradient(circle, var(--dot) 3.5px, transparent 4px) 0 50% / 9px 9px no-repeat;
  }

  time {
    min-width: 46px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  mark {
    border-radius: 4px;
    background: light-dark(#ffe27a, #ffd84d);
    box-shadow: 0 0 0 1.5px light-dark(#ffe27a, #ffd84d);
    color: #1c1c1e;
  }

  /* Names wear the color of their branch. */
  b {
    flex-shrink: 0;
    max-width: 170px;
    padding: 1px 9px;
    overflow: hidden;
    border-radius: 999px;
    background: color-mix(in oklab, var(--color) 36%, var(--panel));
    font-size: 12px;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .current,
  .head {
    background: var(--color);
    color: light-dark(#ffffff, #161618);
  }

  .tag {
    border-radius: 5px;
    background: var(--line);
  }

  .all svg {
    position: absolute;
    left: 0;
    overflow: visible;
    pointer-events: none;
  }

  path {
    fill: none;
    stroke: var(--color);
    stroke-linecap: round;
    stroke-width: 2.5;
  }

  /* Lines with no commit in sight step back. */
  .passing {
    opacity: 0.3;
  }

  path,
  g {
    transition: opacity 180ms ease;
  }

  g {
    transform-box: fill-box;
    transform-origin: center;
  }

  .dot {
    fill: var(--color);
    stroke: var(--panel);
    stroke-width: 2;
  }

  /* Teammates are rings. */
  .other .dot {
    fill: var(--panel);
    stroke: var(--color);
    stroke-width: 2.5;
  }

  .other.merge .dot {
    fill: var(--color);
    stroke: var(--panel);
    stroke-width: 2;
  }

  .halo,
  .ping {
    fill: color-mix(in oklab, var(--color) 30%, transparent);
    transform-box: fill-box;
    transform-origin: center;
  }

  .ping {
    opacity: 0;
    animation: ping 560ms var(--ease-out);
  }

  .halo {
    animation: pop 320ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }

  /* Pointing at a commit lights up its branch. */
  .dim path:not(.lit) {
    opacity: 0.25;
  }

  .dim g:not(.lit) {
    opacity: 0.4;
  }

  /* While searching, everything else steps back. */
  .seeking :is(.row, g):not(.hit) {
    opacity: 0.3;
  }

  .seeking path {
    opacity: 0.35;
  }

  /* Where the matches are in the whole history. */
  .tick {
    position: absolute;
    right: 3px;
    width: 6px;
    height: 3px;
    border-radius: 2px;
    background: light-dark(#d9a400, #ffd84d);
    pointer-events: none;
    animation: show 240ms ease;
  }

  .end {
    padding: 14px;
    font-size: 13px;
    text-align: center;
  }

  footer {
    display: flex;
    gap: 10px;
    align-items: center;
    min-height: 78px;
    padding: 12px 20px 12px 24px;
  }

  .chosen {
    display: grid;
    flex: 1;
    min-width: 0;
    animation: rise 240ms var(--ease-out);
  }

  .chosen > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
    -webkit-user-select: text;
  }

  .chosen strong {
    font-weight: 500;
  }

  .chosen span {
    color: var(--quiet);
    font-size: 13px;
  }

  .chosen .bad {
    color: var(--alert-text);
  }

  .button.main {
    margin-left: auto;
  }

  .id {
    min-width: 92px;
    font-variant-numeric: tabular-nums;
  }

  .id .swap {
    justify-content: center;
  }

  /* The lines run down from the top, and each commit pops up when its line gets there. */
  @media (prefers-reduced-motion: no-preference) {
    .fresh path {
      stroke-dasharray: 1;
      animation: run 560ms var(--ease-out) calc(var(--n) * 24ms) backwards;
    }

    .fresh g {
      animation: pop 380ms cubic-bezier(0.34, 1.56, 0.64, 1) calc(var(--n) * 24ms) backwards;
    }

    .fresh :is(.row, h3) > * {
      animation: slide 340ms var(--ease-out) calc(var(--n) * 24ms + 60ms) backwards;
    }
  }

  @keyframes run {
    from {
      stroke-dashoffset: 1;
    }
  }

  @keyframes pop {
    from {
      transform: scale(0);
    }
  }

  @keyframes ping {
    from {
      opacity: 1;
      transform: scale(0.6);
    }

    to {
      opacity: 0;
      transform: scale(2.4);
    }
  }

  @keyframes slide {
    from {
      opacity: 0;
      transform: translateX(-10px);
    }
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }

  @keyframes show {
    from {
      opacity: 0;
    }
  }

  @media (max-width: 700px) {
    .who {
      display: none;
    }

    b {
      max-width: 84px;
    }

    header,
    footer {
      padding-inline: 16px;
    }

    .find,
    .find.on {
      flex: 1 1 100%;
      order: 1;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .glow,
    .row,
    h3,
    .now,
    .find {
      transition: none;
    }

    .chosen,
    .ping,
    .halo {
      animation: none;
    }
  }
</style>
