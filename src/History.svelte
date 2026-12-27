<script lang="ts">
  import { onMount, tick, untrack } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { ask } from './ask.svelte'
  import { keyOf, tone } from './activity'
  import { api, type Account, type Act, type Change, type Commit, type Fixable, type Repo, type Text } from './api'
  import DiffView from './DiffView.svelte'
  import { hues, paint, read } from './color'
  import { cut, excerpt, history, lay, readRefs, type Edge } from './graph'
  import { answer, commitCount, kindOf, language, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import Menu, { type Choice } from './Menu.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'

  /** Every branch of a repo, one color each. Opened from a day, it starts at that day's commits. With `wrong`, the number of commits from the wrong account, it starts at those. */
  let {
    repo,
    day,
    wrong = 0,
    goal,
    stamp,
    accounts,
    mine,
    choices,
    onsay,
    onfail,
    onedit,
    onfixed,
  }: {
    repo: Repo
    day?: string
    wrong?: number
    /** What to go to: a commit, or every commit that changed a file. A new object goes there again. */
    goal?: { id?: string; file?: string }
    stamp: string
    accounts: Account[]
    mine: Set<string>
    /** What there is to do with a commit. `inside` says it is in the branch you are on. */
    choices: (commit: Commit, inside: boolean) => Choice[]
    onsay: (text: string, act?: Act) => void
    onfail: (error: unknown, again: () => void) => void
    onedit: (file: string) => void
    onfixed: () => void
  } = $props()

  type Only = 'mine' | 'wrong' | 'plain'
  const ROW = 36
  const STEP = 3000 // how many commits git hands over at a time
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
  let only = $state<Record<Only, boolean>>({ mine: false, wrong: false, plain: false })
  let texts = $state.raw<Record<string, Text>>({}) // arrives after the graph
  let more = $state(false) // git has older commits
  let coming = $state.raw<Promise<void>>() // the next ones are on their way
  let ready = $state(false)
  let hunting = $state(false) // looking for a match in older commits
  let fixable = $state.raw<Fixable>()
  let fixing = $state(false)
  let open = $state(false) // the description and files of the chosen commit
  let settled = $state(false) // the drawer is all the way up, and the list ends above it
  let covers = $state(0) // the height of the drawer
  let detail = $state.raw<{ id: string; body: string; files: Change[] }>()
  let peek = $state.raw<{ file: string; from: string | null; commit: string }>() // the change of a file, over the graph
  let peeking = $state(false)

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const head = $derived(all?.find((c) => c.refs.startsWith('HEAD'))?.id)
  const own = $derived(all && head ? history(all, head) : [])
  const commits = $derived(scope === 'head' ? own : (all ?? []))
  const plan = $derived(lay(commits, head))
  // This branch is complete once every line in it has met its parent.
  const older = $derived(more && (scope === 'all' || plan.edges.some((e) => e.to === commits.length)))
  const keys = $derived(commits.map((c) => (mine.has(c.email) ? keyOf(c.email, account) : 'other')))
  const chosen = $derived(commits[picked])
  // A filter that would keep everything, or nothing, isn't there.
  const filters = $derived(
    [
      { key: 'mine' as const, label: t('Mine'), count: keys.filter((k) => k !== 'other').length },
      { key: 'wrong' as const, label: t('Wrong account'), count: keys.filter((k) => k === 'wrong').length },
      { key: 'plain' as const, label: t('Without merges'), count: commits.filter((c) => c.parents.length < 2).length },
    ].filter((f) => only[f.key] || (f.count && f.count < commits.length)),
  )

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

  // Quotes keep a file name with spaces together.
  const words = $derived((query.toLowerCase().match(/"[^"]+"|\S+/g) ?? []).map((w) => w.replaceAll('"', '')).filter(Boolean))
  const names = $derived(
    commits.map((c) => `${c.subject}\n${c.name}\n${c.email}\n${c.day}\n${readRefs(c.refs).map((r) => r.name).join('\n')}`.toLowerCase()),
  )
  const bodies = $derived(commits.map((c) => texts[c.id]?.body.toLowerCase() ?? ''))
  // Only a word that looks like a file is searched in file names. Any other word would be in some folder of every commit.
  const isFile = (word: string) => /[./\\]/.test(word)
  const inFile = (c: Commit, word: string) => texts[c.id]?.files.find((f) => `/${f}`.toLowerCase().includes(word.replaceAll('\\', '/')))
  const seeking = $derived(words.length > 0 || only.mine || only.wrong || only.plain)
  const passes = (c: Commit, i: number) =>
    (!only.mine || keys[i] !== 'other') &&
    (!only.wrong || keys[i] === 'wrong') &&
    (!only.plain || c.parents.length < 2) &&
    words.every((w) => names[i].includes(w) || bodies[i].includes(w) || (w.length > 3 && c.id.startsWith(w)) || (isFile(w) && inFile(c, w)))
  const found = $derived(seeking ? commits.flatMap((c, i) => (passes(c, i) ? [i] : [])) : [])

  /** Where a match is when the row itself doesn't show it. */
  function why(c: Commit, i: number) {
    const word = hits.has(i) && words.find((w) => !names[i].includes(w) && !c.id.startsWith(w))
    return word && ((isFile(word) && inFile(c, word)) || excerpt(texts[c.id]?.body ?? '', word))
  }
  const hits = $derived(new Set(found))
  // Next to the scroll bar, one bar per 14px of it. The more of its commits match, the brighter it is.
  const BAR = 14
  const strip = $derived.by(() => {
    const counts: number[] = Array(Math.max(1, Math.floor((height - 20) / BAR))).fill(0)
    for (const i of found) counts[Math.floor((i / commits.length) * counts.length)]++
    const most = Math.max(...counts)
    return counts.map((n) => n / most)
  })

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
    calm = setTimeout(() => (fresh = false), 800)
  }

  let asked = 0 // how many commits git handed over so far
  let reading: Promise<unknown> = Promise.resolve() // their texts

  const load = () =>
    (coming ??= (async () => {
      const page = await api.graph(repo.path, asked)
      const before = asked ? all! : []
      const known = new Set(before.map((c) => c.id)) // a commit made meanwhile moves the others along
      const next = api.texts(repo.path, asked).then((found) => (texts = { ...texts, ...found }), () => {}) // without it, search still covers the rows
      reading = Promise.all([reading, next])
      all = [...before, ...page.filter((c) => !known.has(c.id))]
      asked += page.length
      more = page.length === STEP
    })().finally(() => (coming = undefined)))

  /** Puts what was committed or pushed meanwhile on top. The chosen commit and what you look at stay in place. */
  async function renew() {
    while (coming) await coming.catch(() => {})
    const page = await api.graph(repo.path, 0)
    if (closed || fixing || coming || page.every((c, i) => c.id === all![i]?.id && c.refs === all![i].refs)) return
    const now = new Set(page.map((c) => c.id))
    if (page.some((c) => !texts[c.id])) api.texts(repo.path, 0).then((found) => (texts = { ...texts, ...found }), () => {})
    const [id, before] = [commits[picked]?.id, sheet.slot[picked]]
    all = [...page, ...(page.length === STEP ? all!.slice(STEP).filter((c) => !now.has(c.id)) : [])]
    asked = all.length
    const at = commits.findIndex((c) => c.id === id)
    picked = at < 0 ? Math.max(0, Math.min(picked, commits.length - 1)) : at
    await tick()
    if (list && top && at >= 0) list.scrollTop = top += (sheet.slot[picked] - before) * ROW
    fixable = await api.fixable(repo.path).catch(() => fixable)
  }
  let known = '' // the stamp of what the list shows
  $effect(() => {
    if (!ready || stamp === known) return
    known = stamp
    untrack(() => renew().catch(() => {}))
  })

  async function loadOlder() {
    try {
      await load()
      return true
    } catch (e) {
      more = false
      onfail(e, loadOlder)
      return false
    }
  }

  // The next ones come before you reach the end.
  $effect(() => {
    if (ready && older && !coming && top + height * 3 > sheet.items.length * ROW) loadOlder()
  })

  /** Goes back until something matches. Pressing again, or another search, stops it. */
  async function hunt() {
    play.tap()
    if (hunting) return void (hunting = false)
    hunting = true
    const [from, text] = [commits.length, query]
    const hit = () => found.find((i) => i >= from)
    while (hunting && query === text && older && hit() === undefined && (await loadOlder())) {
      await reading
      await tick()
    }
    if (hunting && query === text && hit() !== undefined) {
      pick(hit()!)
      reveal()
      field?.focus()
    }
    hunting = false
  }
  let closed = false
  $effect(() => () => ((closed = true), (hunting = false)))

  onMount(async () => {
    const find = () => (wrong ? keys.indexOf('wrong') : day ? commits.findIndex((c, i) => c.day === day && keys[i] !== 'other') : commits.findIndex((c) => c.id === head))
    only.wrong = wrong > 0
    known = stamp
    try {
      await load()
      while (more && find() < 0 && (wrong || (day && commits.at(-1)!.day >= day))) await load()
    } catch (e) {
      error = answer(String(e))
      return
    }
    picked = Math.max(0, find())
    ready = true
    unroll()
    await tick()
    list?.focus()
    // The heading of the day stays in view.
    if (list && picked) list.scrollTop = top = Math.max(0, (sheet.slot[picked] - 2) * ROW)
    api.fixable(repo.path).then((found) => (fixable = found), () => {})
    await reading
    if (words.length) seekFrom(start)
    // The rest of them, so the count is right.
    while (!closed && more && keys.filter((k) => k === 'wrong').length < wrong && (await loadOlder())) await reading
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
    const room = list.clientHeight - (open && !settled ? covers : 0)
    if (at > list.scrollTop + ROW && at < list.scrollTop + room - ROW * 2) return
    const to = at - room / 2 + ROW
    const near = Math.abs(to - list.scrollTop) < height * 3 && !prefersReducedMotion.current
    list.scrollTo({ top: to, behavior: near ? 'smooth' : 'instant' })
  }

  let start = 0 // where the search began, so typing more never skips a match
  function seekFrom(row: number) {
    if (!found.length) return
    pick(found.find((i) => i >= row) ?? found[0])
    reveal()
  }

  function search(text: string) {
    if (!seeking) start = picked
    query = text
    seekFrom(start)
  }

  // Something was chosen beside the graph. A commit that isn't here yet can be further back.
  $effect(() => {
    if (!goal || !ready) return
    const { id, file } = goal
    untrack(async () => {
      if (file) return track(file)
      peeking = false
      if (scope === 'head' && !commits.some((c) => c.id === id)) await show('all')
      if (seeking) [query, only.mine, only.wrong, only.plain] = ['', false, false, false]
      while (!closed && !commits.some((c) => c.id === id) && more && (await loadOlder()));
      const at = commits.findIndex((c) => c.id === id)
      if (at < 0) return
      await tick()
      pick(at)
      reveal()
    })
  })

  function look({ path, from }: Change) {
    play.folder(true)
    peek = { file: path, from, commit: chosen.id }
    peeking = true
  }

  /** Finds the commits that changed a file. The slash tells the search that `Makefile` is one. */
  function track(path: string) {
    peeking = false
    const name = isFile(path) ? path : `/${path}`
    search(/\s/.test(name) ? `"${name}"` : name)
  }

  function toggle(which: Only) {
    if (!seeking) start = picked
    only[which] = !only[which]
    play.flip(only[which])
    seekFrom(start)
  }

  // Waits a moment, so running through the list with a key held down doesn't start git for every row.
  $effect(() => {
    if (!open || !chosen) return
    const { id } = chosen
    const timer = setTimeout(async () => {
      const found = await api.detail(repo.path, id).catch((e) => ({ body: answer(String(e)), files: [] }))
      if (chosen?.id === id) detail = { id, ...found }
    }, 40)
    return () => clearTimeout(timer)
  })

  function onscroll() {
    const was = today
    top = list!.scrollTop
    if (today !== was) play.roll()
  }

  function press(row: number) {
    const next = row !== picked || !open
    pick(row)
    if (next !== open) slide(next)
  }

  /** The drawer slides over the list, which changes its height only once: resizing it all the way draws the graph again every frame. */
  async function slide(next: boolean) {
    const was = list?.scrollTop ?? 0
    open = next
    settled = next && prefersReducedMotion.current
    await tick()
    if (next) return reveal()
    if (!list) return
    // At the end of the list the rows come down with the drawer.
    ;[top, height] = [list.scrollTop, list.clientHeight]
    if (was > top && !prefersReducedMotion.current)
      list.firstElementChild!.animate({ transform: [`translateY(${top - was}px)`, 'none'] }, { duration: 240, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' })
  }

  async function settle(event: TransitionEvent) {
    if (!open || event.target !== event.currentTarget || event.propertyName !== 'transform') return
    settled = true
    await tick()
    reveal() // the last rows couldn't scroll up before
  }

  function seek(by: 1 | -1) {
    if (!found.length) return
    const at = found.indexOf(picked)
    pick(found[at < 0 ? 0 : (at + by + found.length) % found.length])
    reveal()
  }

  async function show(next: 'all' | 'head') {
    const id = chosen?.id
    hunting = false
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
    } else if (event.key === 'Enter' || (seeking && /^Arrow(Up|Down)$/.test(event.key))) {
      event.preventDefault()
      seek(event.shiftKey || event.key === 'ArrowUp' ? -1 : 1)
    } else if (/^(Arrow(Up|Down)|Page(Up|Down))$/.test(event.key)) onlist(event)
  }

  function onkeydown(event: KeyboardEvent) {
    if (list && !list.offsetParent) return // another tab is in front
    if ((event.metaKey || event.ctrlKey) && event.key === 'f') {
      event.preventDefault()
      field?.select()
    }
  }

  async function fix() {
    if (!fixable || !account) return
    play.tap()
    const question = [
      t("Put {label} on {commits}? Only commits you haven't pushed change. They get new IDs, and your files stay as they are.", {
        label: account.label,
        commits: commitCount(fixable.ids.length),
      }),
      fixable.signed && t('{commits} will lose the signature.', { commits: commitCount(fixable.signed) }),
      fixable.submodule && t('This is a submodule, so commit its new version in the main repo afterwards.'),
    ]
    if (!(await ask(question.filter(Boolean).join('\n\n'), { title: t('Fix the account'), okLabel: t('Fix') }))) return
    fixing = true
    try {
      onsay(t('Fixed {commits}', { commits: commitCount(await api.fix(repo.path)) }))
      play.success()
      only.wrong = false
      while (coming) await coming.catch(() => {})
      asked = 0
      await load()
      picked = Math.min(picked, commits.length - 1)
      onfixed()
      fixable = await api.fixable(repo.path)
    } catch (e) {
      onfail(e, fix)
    }
    fixing = false
  }

  const SHOWN = 200
  /** Five dots: how much of a change was added and how much was removed. */
  function meter(added: number, removed: number) {
    const all = added + removed
    const lit = Math.min(5, all)
    const more = all ? Math.min(lit - +(removed > 0), Math.max(+(added > 0), Math.round((added / all) * lit))) : 0
    return Array.from({ length: 5 }, (_, i) => (i < more ? 'more' : i < lit ? 'less' : ''))
  }

  async function copy(id: string) {
    await navigator.clipboard.writeText(id)
    play.success()
    copied = true
  }

  /** The menu of a commit also opens where people expect it. */
  async function menu(event: MouseEvent, row: number) {
    event.preventDefault()
    pick(row)
    await tick()
    foot?.querySelector<HTMLElement>('.trigger')?.click()
  }
  let foot = $state<HTMLElement>()
</script>

{#snippet marked(text: string)}
  {#each cut(text, words) as part, i (i)}{#if part.hit}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}
{/snippet}

{#snippet change(file: Change, n: number)}
  {const { path, added, removed } = $derived(file)}
  <li style:--n={Math.min(n, 12)}>
    <button title={path} onclick={() => look(file)}>
      <span class="path"><span>{path.slice(0, path.lastIndexOf('/') + 1)}</span><strong>{path.slice(path.lastIndexOf('/') + 1)}</strong></span>
      {#if added !== null && removed !== null}
        <span class="lines"><b class="more">+{added}</b><b class="less">−{removed}</b></span>
        <span class="meter" aria-hidden="true">{#each meter(added, removed) as kind, i (i)}<i class={kind}></i>{/each}</span>
      {/if}
    </button>
  </li>
{/snippet}

<svelte:window {onkeydown} />

<div class="history">
  <header>
    {#if commits.length}
      <div class="find">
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
        {#if seeking}
          <span class="count" role="status">
            {hunting
              ? t('{commits} searched', { commits: commitCount(commits.length) })
              : found.length
                ? t('{done} of {total}', { done: found.indexOf(picked) + 1, total: found.length })
                : t('No matches')}
          </span>
          <button class="round" aria-label={t('Previous match')} title={t('Previous match')} disabled={!found.length} onclick={() => seek(-1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 7.75L6 4.25l3.5 3.5" /></svg>
          </button>
          <button class="round" aria-label={t('Next match')} title={t('Next match')} disabled={!found.length} onclick={() => seek(1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 4.25L6 7.75l3.5-3.5" /></svg>
          </button>
        {/if}
      </div>
      <div class="options">
        {#if own.length && own.length < all!.length}
          <Segments
            label={t('Branches shown')}
            options={[
              { name: t('All branches'), value: 'all' },
              { name: t('This branch'), value: 'head' },
            ]}
            value={scope}
            onpick={show}
          />
        {/if}
        {#each filters as { key, label, count } (key)}
          <button class={['button chip', key]} aria-pressed={only[key]} onclick={() => toggle(key)}>{label}{#if key === 'wrong'}<span>{count}</span>{/if}</button>
        {/each}
        {#if seeking && (older || hunting)}
          <button class="button chip hunt" onclick={hunt}>{hunting ? t('Stop') : t('Search older commits')}</button>
        {/if}
      </div>
      {#if fixable?.ids.length}
        <button class="button main" disabled={fixing} onclick={fix}>
          {fixing ? t('Fixing…') : t('Fix {commits}', { commits: commitCount(fixable.ids.length) })}
        </button>
      {/if}
    {/if}
  </header>

  {#if error}
    <p class="empty bad">{error}</p>
  {:else if !ready}
    <p class="empty wait">{t('Reading the history…')}</p>
  {:else if !commits.length}
    <p class="empty">{t('No commits in this repo yet')}</p>
  {:else}
    <div class={['view', { fresh, seeking, dim: hot >= 0 && !seeking }]} style:--gutter="{gutter}px" style:--row="{ROW}px">
      <!-- The list keeps the focus and handles the keys. -->
      <div
        bind:this={list}
        bind:clientHeight={height}
        bind:clientWidth={width}
        class="list"
        role="listbox"
        tabindex="0"
        aria-label={t('History of {name}', { name: repo.name })}
        aria-activedescendant="commit-{picked}"
        {onscroll}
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
              <h3 class={{ asked: item === day, under: item === today }} style:top="{slot * ROW}px" style:--n={slot - first}><span>{long(item)}</span></h3>
            {/if}
          {/each}
          {#each rows as { commit, i, slot, refs } (commit.id)}
            <!-- No tabindex, so a click leaves the focus on the list. A row that has it takes it along when it scrolls away. -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
            <div
              id="commit-{i}"
              class={['row', { hit: hits.has(i), wrong: keys[i] === 'wrong', merge: commit.parents.length > 1 }]}
              role="option"
              aria-selected={i === picked}
              style:top="{slot * ROW}px"
              style:--n={slot - first}
              style:--color={colors(plan.branches[i])}
              onpointermove={() => (hot = plan.branches[i])}
              onclick={() => press(i)}
              oncontextmenu={(e) => menu(e, i)}
            >
              {#each refs.slice(0, 2) as ref (ref.kind + ref.name)}
                <b class={[ref.kind, { current: ref.kind === 'branch' && commit.id === head }]} title={ref.name}>{ref.name}</b>
              {/each}
              {#if refs.length > 2}<b title={refs.map((r) => r.name).join('\n')}>+{refs.length - 2}</b>{/if}
              <span class="subject">{@render marked(brief(commit.subject))}{#if words.length && why(commit, i)}<span class="reason">{@render marked(why(commit, i) || '')}</span>{/if}</span>
              <span class={['who', { me: keys[i] !== 'other' }]} style:--dot={tone(keys[i], accounts)}>{@render marked(who(commit))}</span>
              <time>{commit.day === sheet.days[slot] ? commit.time : short(commit.day)}</time>
            </div>
          {/each}
        </div>
        {#if older}<p class="end">{t('Reading older commits…')}</p>{/if}
      </div>

      {#if today}
        <div class={['now', { asked: today === day }]} aria-hidden="true">{#key today}<span class="swap">{long(today)}</span>{/key}</div>
      {/if}
      {#if found.length}
        {#each strip as share, i (i)}{#if share}<i class="tick" style:top="{10 + i * BAR}px" style:opacity={0.2 + 0.8 * share}></i>{/if}{/each}
      {/if}
    </div>
  {/if}

  {#if chosen}
    <div class={['drawer', { open, settled }]} inert={!open}>
      <div class="sheet" bind:clientHeight={covers} ontransitionend={settle}>
        {#if detail}
          {#key detail.id}
            <div class={['inside', { bare: !detail.body }]}>
              <div class={['body', { none: !detail.body }]}>{#if detail.body}{@render marked(detail.body)}{:else}{t('No description')}{/if}</div>
              {#if detail.files.length}
                <ul>
                  {#each detail.files.slice(0, SHOWN) as file, n (file.path)}
                    {@render change(file, n)}
                  {/each}
                  {#if detail.files.length > SHOWN}<li class="rest">{t('{n} more', { n: detail.files.length - SHOWN })}</li>{/if}
                </ul>
              {/if}
            </div>
          {/key}
        {/if}
      </div>
    </div>
  {/if}

  <footer bind:this={foot}>
    {#if chosen}
      <button class={['round', { open }]} aria-expanded={open} aria-label={t('Description and files')} title={t('Description and files')} onclick={() => (play.tap(), slide(!open))}>
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 7.75L6 4.25l3.5 3.5" /></svg>
      </button>
      {#key chosen.id}
        <div class="chosen">
          <strong>{brief(chosen.subject)}</strong>
          <span>{chosen.name} &lt;{chosen.email}&gt; · {short(chosen.day)} {chosen.time}</span>
          {#if keys[picked] === 'wrong' && account}
            <span class="bad">{t('Made as {email}, but this repo uses {label}.', { email: chosen.email, label: account.label })}
              {#if fixable && !fixable.ids.includes(chosen.id)}{t("It's already pushed, so it stays.")}{/if}</span>
          {/if}
        </div>
      {/key}
      <button class="button id" title={t('Copy the commit ID')} aria-label={t('Copy the commit ID')} onclick={() => copy(chosen.id)}>
        {#key copied}<span class="swap">{copied ? t('Copied') : chosen.id.slice(0, 7)}</span>{/key}
      </button>
      <Menu choices={choices(chosen, own.some((c) => c.id === chosen.id))} label={t('What to do with this commit')} key />
    {/if}
  </footer>

  <div class={['peek', { peeking }]} inert={!peeking}>
    {#if peek}
      <DiffView path={repo.path} of={peek} stamp={peek.commit} empty="">
        {#snippet keys(of)}
          <Key icon="history" label={t('Find every commit that changed {file}', { file: of.file })} tone="plain" onclick={() => track(of.file)} />
          <Key icon="edit" label={t('Open in your editor')} tone="plain" onclick={() => onedit(of.file)} />
          <Key icon="close" label={t('Back to the history')} onclick={() => (play.folder(false), (peeking = false))} />
        {/snippet}
      </DiffView>
    {/if}
  </div>
</div>

<style>
  .history {
    position: relative;
    display: flex;
    flex-direction: column;
    height: calc(100% + 8px);
    min-height: 0;
    margin: -4px; /* room for the ring of what has the focus */
    padding: 4px;
    overflow: hidden;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    padding: 0 1px 12px;
  }

  /* The change of a file lies over the graph. */
  .peek {
    position: absolute;
    inset: 0;
    z-index: 2;
    padding: 4px 5px;
    visibility: hidden;
    background: var(--card);
    transform: translateX(102%);
    transition: transform 320ms var(--ease-out), visibility 0s 320ms;
  }

  .peeking {
    visibility: visible;
    transform: none;
    transition: transform 320ms var(--ease-out);
  }

  p {
    color: var(--quiet);
  }

  /* Under the search, so nothing moves when the search says something. */
  .options {
    display: flex;
    flex: 1 0 100%;
    flex-wrap: wrap;
    order: 1;
    gap: 8px;
    align-items: center;
  }

  .options > :global(.group) {
    margin-right: 6px;
  }

  .options:empty {
    display: none;
  }

  .chip {
    display: flex;
    gap: 7px;
    align-items: center;
    transition: transform 140ms var(--ease-out), background-color 180ms ease, box-shadow 140ms ease, color 180ms ease;
  }

  .chip.wrong::before {
    content: '';
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--alert);
    box-shadow: var(--led), 0 0 7px var(--alert);
  }

  .hunt {
    animation: show 240ms ease;
  }

  .chip span {
    color: var(--quiet);
    font-size: 13px;
  }

  /* A key that stays down, like the view you are in on the dock. */
  .chip[aria-pressed='true'],
  .chip[aria-pressed='true']:hover {
    background: var(--well);
    box-shadow: var(--pressed);
    color: var(--lamp);
  }

  .chip[aria-pressed='true'] span {
    color: inherit;
  }

  .find {
    display: flex;
    flex: 1;
    align-items: center;
    min-width: 0;
    padding-right: 4px;
    border-radius: 999px;
    background: var(--well);
    box-shadow: var(--well-shadow);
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
    box-shadow: none;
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
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .round + .round {
    margin-left: 5px;
  }

  .round:hover:not(:disabled) {
    background-color: var(--tile-hover);
  }

  .round:active:not(:disabled) {
    box-shadow: var(--pressed);
  }

  .round:disabled {
    opacity: 0.35;
  }

  header svg,
  footer svg {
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
    overflow: hidden;
    border-radius: 16px;
    background: var(--well);
    box-shadow: var(--well-shadow);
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
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
  }

  /* The one that stays at the top covers it, but not to the pixel. Screen readers still get this one. */
  .under > span {
    opacity: 0;
  }

  /* The day at the top stays while its commits scroll by. */
  .now {
    position: absolute;
    inset: 0 12px auto 0;
    display: flex;
    height: 34px;
    padding: 0 0 5px calc(var(--gutter) + 4px);
    background: linear-gradient(var(--well) 90%, transparent);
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
    background: color-mix(in oklab, var(--color) 36%, var(--well));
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
    stroke: var(--well);
    stroke-width: 2;
  }

  /* Teammates are rings. */
  .other .dot {
    fill: var(--well);
    stroke: var(--color);
    stroke-width: 2.5;
  }

  .other.merge .dot {
    fill: var(--color);
    stroke: var(--well);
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
    right: 15px;
    width: 4px;
    height: 11px;
    border-radius: 2px;
    transition: opacity 200ms ease;
    background: light-dark(#d9a400, #ffd84d);
    pointer-events: none;
    animation: show 240ms ease;
  }

  .end {
    padding: 14px;
    font-size: 13px;
    text-align: center;
  }

  .reason {
    margin-left: 10px;
    color: var(--quiet);
    font-size: 13px;
  }

  /* Slides up from behind the footer. */
  .drawer {
    --height: min(208px, 30vh);
    position: relative;
    flex-shrink: 0;
  }

  .settled {
    height: var(--height);
  }

  .sheet {
    position: absolute;
    inset: auto 0 0;
    height: var(--height);
    background: var(--card);
    transform: translateY(100%);
    visibility: hidden;
    transition: transform 240ms var(--ease-out), visibility 0s 240ms;
  }

  .open .sheet {
    transform: none;
    visibility: visible;
    transition: transform 240ms var(--ease-out);
  }

  /* The round corners of the list, on the way up. */
  .sheet::before {
    content: '';
    position: absolute;
    inset: -16px 0 100%;
    background:
      radial-gradient(circle at 100% 0, transparent 15.5px, var(--card) 16px) 0 0 / 16px 16px no-repeat,
      radial-gradient(circle at 0 0, transparent 15.5px, var(--card) 16px) 100% 0 / 16px 16px no-repeat;
    pointer-events: none;
  }

  .inside {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
    padding: 14px 0 0 2px;
    gap: 20px;
  }

  /* Without a description the files get its room. */
  .bare {
    grid-template-columns: auto minmax(0, 1fr);
  }

  .body {
    padding-right: 10px;
    overflow: hidden auto;
    line-height: 1.6;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
    animation: rise 200ms var(--ease-out);
  }

  .none {
    color: var(--quiet);
  }

  .inside ul {
    margin: 0;
    padding: 0 6px 0 0;
    overflow: hidden auto;
    list-style: none;
  }

  .inside li {
    animation: rise 200ms var(--ease-out) calc(var(--n) * 6ms) backwards;
  }

  .inside li button {
    display: flex;
    gap: 10px;
    align-items: center;
    width: 100%;
    padding: 4px 10px;
    border: 0;
    border-radius: 8px;
    background: none;
    text-align: left;
  }

  .inside li button:hover {
    background: var(--hover);
  }

  .rest {
    padding: 4px 10px;
    color: var(--quiet);
    font-size: 13px;
  }

  /* A long folder gives way, the file name stays. */
  .path {
    display: flex;
    flex: 1;
    min-width: 0;
    white-space: nowrap;
  }

  .path > * {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .path span {
    flex: 0 9999 auto;
    color: var(--quiet);
  }

  .path strong {
    flex: 0 1 auto;
    font-weight: 500;
  }

  .inside b {
    max-width: none;
    padding: 0;
    border-radius: 0;
    background: none;
    font-variant-numeric: tabular-nums;
  }

  .lines {
    display: flex;
    gap: 7px;
  }

  .lines .more {
    color: light-dark(#1a7f4b, #5fd39a);
  }

  .lines .less {
    color: light-dark(#b0386f, #f08cb8);
  }

  .meter {
    display: flex;
    gap: 3px;
  }

  .meter i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--unlit);
    box-shadow: var(--led);
  }

  .meter .more {
    background: light-dark(#23a363, #4cc98a);
  }

  .meter .less {
    background: light-dark(#d9508f, #ee7fb0);
  }

  footer .round svg {
    transition: transform 240ms var(--ease-out);
  }

  footer .round.open svg {
    transform: rotate(180deg);
  }

  footer {
    position: relative; /* over the drawer */
    display: flex;
    gap: 10px;
    align-items: center;
    min-height: 73px; /* three lines, so it is as tall for every commit */
    padding: 12px 2px 2px;
    background: var(--card);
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
      animation: run 420ms var(--ease-out) calc(var(--n) * 10ms) backwards;
    }

    .fresh g {
      animation: pop 320ms cubic-bezier(0.34, 1.56, 0.64, 1) calc(var(--n) * 10ms) backwards;
    }

    .fresh :is(.row, h3) > * {
      animation: slide 240ms var(--ease-out) calc(var(--n) * 10ms) backwards;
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

    .row b:nth-of-type(n + 2) {
      display: none;
    }

    .options {
      flex: 1;
      flex-wrap: nowrap;
      order: 0;
      min-width: 0;
      padding: 4px 28px 6px 2px;
      margin-block: -4px -6px;
      overflow-x: auto;
      -webkit-mask-image: linear-gradient(90deg, #000 calc(100% - 34px), transparent);
      mask-image: linear-gradient(90deg, #000 calc(100% - 34px), transparent);
    }

    .options::-webkit-scrollbar {
      display: none;
    }

    .options > :global(*) {
      flex-shrink: 0;
    }

    .find {
      flex: 1 0 100%;
    }

    /* Its ID is in the menu too. */
    .id {
      display: none;
    }

    .chosen .bad {
      white-space: normal;
    }

    footer {
      min-height: 92px;
    }

    /* The files go below the description, in one scroller. */
    .drawer {
      --height: min(230px, 30vh);
    }

    .inside {
      display: block;
      overflow: hidden auto;
    }

    .body {
      margin-bottom: 12px;
      overflow: visible;
    }

    .inside ul {
      margin-left: -10px;
    }
  }

  /* In a low window at least the chosen commit stays in sight over it. */
  @media (max-height: 620px) {
    .drawer {
      --height: 19vh;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .glow,
    .row,
    h3,
    .now,
    .sheet,
    .open .sheet,
    footer .round svg {
      transition: none;
    }

    .body,
    .inside li,
    .chosen,
    .ping,
    .halo {
      animation: none;
    }
  }
</style>
