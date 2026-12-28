<script lang="ts">
  import { onMount, tick, untrack } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { ask } from './ask.svelte'
  import { keyOf, tone } from './activity'
  import { api, shares, type Account, type Act, type Change, type Commit, type Deed, type Fixable, type Of, type Refs, type Repo, type Signed, type Text } from './api'
  import DiffView from './DiffView.svelte'
  import { hues, paint, read } from './color'
  import { cut, excerpt, history, lay, readRefs, trunk, type Edge, type Ref } from './graph'
  import { answer, commitCount, fileCount, language, t, whose } from './i18n.svelte'
  import { readLink } from './hosts'
  import Key from './Key.svelte'
  import { letter } from './keys'
  import Letter from './Letter.svelte'
  import { hold } from './leave'
  import { logos } from './logos'
  import Menu, { openAt, type Choice } from './Menu.svelte'
  import Picker from './Picker.svelte'
  import Seal from './Seal.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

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
    several,
    ontidy,
    onolder,
    onswitch,
    remotes,
    onact,
    onsay,
    onfail,
    onedit,
    onblame,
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
    /** What there is to do with more than one, from new to old. `inside` says that some are in the branch you are on. */
    several: (commits: Commit[], inside: boolean) => Choice[]
    onact: (deed: Deed, said: string) => void
    /** The last commits as cards. Not without a branch. */
    ontidy?: () => void
    /** Gets the older commits, for a clone that has only the newest. */
    onolder?: () => void
    /** A double click on a commit, or on one of the names at it. */
    remotes: Refs['remotes']
    /** Gives what to choose from when it can't tell where to go. */
    onswitch: (commit: Commit, ref?: Ref) => Choice[]
    onsay: (text: string, act?: Act) => void
    onfail: (error: unknown, again: () => void) => void
    onedit: (file: string) => void
    /** Who wrote each line of a file, as it was at a commit. */
    onblame: (file: string, commit: string) => void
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
  const roomy = innerWidth >= 760 && innerHeight > 620
  let open = $state(roomy) // what changed in the chosen commit, under the list
  let settled = $state(roomy) // that is all the way up, and the list ends above it
  let whole = $state(0) // the height of all of it
  let share = $state(Number(localStorage.getItem('panel')) || 0.5) // how much of that the lower part gets
  let sizing = $state(false)
  let file = $state('') // the one whose change you see. The next commit shows it too when it changed there
  let unfolded = $state('') // the commit whose long description is all there
  let detail = $state.raw<{ id: string; body: string; files: Change[] }>()
  let signed = $state.raw<{ id: string; by: Signed | null }>()
  let peeking = $state(false) // the change of a file lies over the graph, when there is no room beside the files
  /** Only the commits that changed a file, or brought a piece of code or took it away. `at` says more about each, and isn't there while git looks. */
  let trace = $state.raw<{ kind: 'file' | 'code'; text: string; at?: Map<string, string> }>()
  let marks = $state.raw(new Set<string>()) // IDs, when more than one is chosen
  let anchor = '' // where a range of them begins

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const head = $derived(all?.find((c) => c.refs.startsWith('HEAD'))?.id)
  const own = $derived(all && head ? history(all, head) : [])
  const commits = $derived(scope === 'head' ? own : (all ?? []))
  const plan = $derived(lay(commits, trunk(commits) ?? head))
  // This branch is complete once every line in it has met its parent.
  const older = $derived(more && (scope === 'all' || plan.edges.some((e) => e.to === commits.length)))
  const keys = $derived(commits.map((c) => (mine.has(c.email) ? keyOf(c.email, account) : 'other')))
  const chosen = $derived(commits[picked])
  const beside = $derived(width >= 620)
  const rest = $derived(beside ? 250 : 340) // what the search, the bar and a few commits need
  const tall = $derived(Math.round(Math.max(130, Math.min(whole - rest, whole * share)))) // of the lower part, without its bar
  const files = $derived(detail?.files ?? [])
  const peek = $derived.by((): Of | undefined => {
    const one = files.find((f) => f.path === file) ?? files[0]
    return one && { file: one.path, from: one.from, commit: detail!.id }
  })
  // A filter that would keep everything, or nothing, isn't there.
  const filters = $derived(
    [
      { key: 'mine' as const, label: t('Mine'), count: keys.filter((k) => k !== 'other').length },
      { key: 'wrong' as const, label: t('Wrong account'), count: keys.filter((k) => k === 'wrong').length },
      { key: 'plain' as const, label: t('Without merges'), count: commits.filter((c) => c.parents.length < 2).length },
    ].filter((f) => only[f.key] || (f.count && f.count < commits.length)),
  )

  // The main branch has the account's color, the others take turns. None is orange, that means a wrong account.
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
    commits.map((c) => `${c.subject}\n${c.name}\n${c.email}\n${c.day}\n${readRefs(c.refs).flatMap((r) => [r.name, ...(r.on ?? []).map((far) => `${far}/${r.name}`)]).join('\n')}`.toLowerCase()),
  )
  const bodies = $derived(commits.map((c) => texts[c.id]?.body.toLowerCase() ?? ''))
  // Only a word that looks like a file is searched in file names. Any other word would be in some folder of every commit.
  const isFile = (word: string) => /[./\\]/.test(word)
  const inFile = (c: Commit, word: string) => texts[c.id]?.files.find((f) => `/${f}`.toLowerCase().includes(word.replaceAll('\\', '/')))
  const seeking = $derived(words.length > 0 || !!trace || only.mine || only.wrong || only.plain)
  const passes = (c: Commit, i: number) =>
    (!trace || !!trace.at?.has(c.id)) &&
    (!only.mine || keys[i] !== 'other') &&
    (!only.wrong || keys[i] === 'wrong') &&
    (!only.plain || c.parents.length < 2) &&
    words.every((w) => names[i].includes(w) || bodies[i].includes(w) || (w.length > 3 && c.id.startsWith(w)) || (isFile(w) && inFile(c, w)))
  const found = $derived(seeking ? commits.flatMap((c, i) => (passes(c, i) ? [i] : [])) : [])

  /** Where a match is when the row itself doesn't show it. */
  function why(c: Commit, i: number) {
    const word = hits.has(i) && words.find((w) => !names[i].includes(w) && !c.id.startsWith(w))
    return (word && ((isFile(word) && inFile(c, word)) || excerpt(texts[c.id]?.body ?? '', word))) || trace?.at?.get(c.id)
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

  let calm: ReturnType<typeof setTimeout>
  function unroll() {
    fresh = true
    clearTimeout(calm)
    void tick().then(() => (list ? hold(list, () => (calm = setTimeout(() => (fresh = false), 800))) : (fresh = false)))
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
    const room = list.clientHeight - (open && !settled ? tall : 0)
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
    ;[query, marks] = [text, new Set()]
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
      if (seeking) [query, trace, only.mine, only.wrong, only.plain] = ['', undefined, false, false, false]
      while (!closed && !commits.some((c) => c.id === id) && more && (await loadOlder()));
      const at = commits.findIndex((c) => c.id === id)
      if (at < 0) return
      await tick()
      pick(at)
      reveal()
    })
  })

  function look({ path }: Change) {
    if (path === file && beside) return
    if (beside) play.tick(files.findIndex((f) => f.path === path) % 11)
    else play.folder(true)
    file = path
    peeking = !beside
  }
  function onfiles(event: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    const next = by && files[files.findIndex((f) => f.path === peek?.file) + by]
    if (!next) return
    event.preventDefault()
    if (beside) look(next)
    ;(event.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-file="${CSS.escape(next.path)}"]`)?.focus()
  }

  /** The line between the two parts goes along with the pointer. */
  function size(event: PointerEvent) {
    if (event.button) return
    const grip = event.currentTarget as HTMLElement
    const [from, was] = [event.clientY, tall]
    grip.setPointerCapture(event.pointerId)
    sizing = true
    const move = (e: PointerEvent) => (share = Math.max(130, Math.min(whole - rest, was + from - e.clientY)) / whole)
    const stop = () => {
      sizing = false
      localStorage.setItem('panel', `${share}`)
      grip.removeEventListener('pointermove', move)
      grip.removeEventListener('lostpointercapture', stop)
    }
    grip.addEventListener('pointermove', move)
    grip.addEventListener('lostpointercapture', stop)
  }
  function step(event: KeyboardEvent) {
    const by = { ArrowUp: 24, ArrowDown: -24 }[event.key]
    if (!by) return
    event.preventDefault()
    share = Math.max(130, Math.min(whole - rest, tall + by)) / whole
    localStorage.setItem('panel', `${share}`)
  }

  /** Shows only what git finds. */
  async function hound(next: NonNullable<typeof trace>, look: () => Promise<[id: string, more: string][]>) {
    peeking = false
    ;[query, marks] = ['', new Set()]
    trace = next
    try {
      const at = new Map(await look())
      if (trace !== next) return
      trace = { ...next, at }
      await tick()
      seekFrom((start = 0))
    } catch (e) {
      if (trace === next) (trace = undefined), onfail(e, () => hound(next, look))
    }
  }
  /** Finds the commits that changed a file, also under the names it had before. */
  const track = (file: string, commit?: string) =>
    hound({ kind: 'file', text: file }, () => api.trail(repo.path, file, commit).then((all) => all.map(([id, name]) => [id, name === file ? '' : t('as {name}', { name })])))
  /** Finds when a piece of code came, and when it went. */
  function dig() {
    const text = query.trim()
    play.tap()
    hound({ kind: 'code', text }, () => api.code(repo.path, text).then((all) => all.map(({ id, file, added, removed }) => [id, [added && `+${added}`, removed && `−${removed}`, file].filter(Boolean).join(' ')])))
  }
  function quit() {
    if (trace?.kind === 'code') api.code(repo.path, '').catch(() => {}) // git can stop
    trace = undefined
    field?.focus()
  }

  const chips = $derived(filters.filter((f) => only[f.key]))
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

  // The footer says who signed it. A signature takes a few programs to check, so only of this one and after the same moment.
  $effect(() => {
    if (!chosen || signed?.id === chosen.id) return
    const { id } = chosen
    const timer = setTimeout(async () => {
      const by = await api.signed(repo.path, id).catch(() => null)
      if (chosen?.id === id) signed = { id, by }
    }, 40)
    return () => clearTimeout(timer)
  })

  const seal = $derived.by(() => {
    if (!chosen || signed?.id !== chosen.id) return
    const { by } = signed
    if (!by) return { text: t('Not signed') }
    const gray = { label: '', color: '#85858f' } // no letter, so it gets a check
    if (by.state === 'bad') return { text: t("The signature doesn't belong to this commit"), bad: true, wax: gray }
    if (by.state === 'unknown') return { text: t("Signed with a key this computer can't check"), wax: gray }
    const signer = accounts.find((a) => a.id === by.account)
    if (!signer) return { text: t('Signed with a key that is not in PushAs'), wax: gray }
    if (account && !shares(signer, account)) return { text: t("Signed with {other}'s key, but this repo uses {label}.", { other: signer.label, label: account.label }), bad: true, wax: signer }
    return { text: t("Signed with {label}'s key", { label: (account ?? signer).label }), wax: account ?? signer }
  })

  function onscroll() {
    const was = today
    top = list!.scrollTop
    if (today !== was) play.roll()
  }

  const bunch = $derived(marks.size > 1 ? commits.filter((c) => marks.has(c.id)) : [])
  const many = $derived(bunch.length > 1)
  // The tray keeps what it says while it goes away.
  let kept = $state.raw<{ count: number; choices: Choice[] }>({ count: 0, choices: [] })
  $effect(() => {
    if (many) kept = { count: bunch.length, choices: offers() }
  })
  const offers = () => several(bunch, bunch.some((c) => own.includes(c)))
  /** All from where it began to this one. */
  function range(row: number) {
    if (!marks.size || !commits.some((c) => c.id === anchor)) anchor = chosen.id
    const begin = commits.findIndex((c) => c.id === anchor)
    pick(row)
    marks = new Set(commits.slice(Math.min(begin, row), Math.max(begin, row) + 1).map((c) => c.id))
  }

  function press(event: MouseEvent, row: number) {
    const { id } = commits[row]
    if (event.shiftKey) return range(row)
    if (event.metaKey || event.ctrlKey) {
      const next = new Set(marks.size ? marks : [chosen.id])
      const on = !next.has(id)
      if (on) next.add(id)
      else next.delete(id)
      play.flip(on)
      marks = next
      anchor = id
      if (on) picked = row
      return
    }
    marks = new Set()
    anchor = id
    pick(row)
    if (!open) slide(true)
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
    if (event.key === 'Escape' && many) return void ((marks = new Set()), event.preventDefault(), event.stopPropagation())
    const by = { ArrowDown: 1, ArrowUp: -1, PageDown: page, PageUp: -page, Home: -Infinity, End: Infinity }[event.key]
    if (!by || !commits.length || !list) return
    event.preventDefault()
    const to = Math.min(commits.length - 1, Math.max(0, picked + by))
    if (event.shiftKey) range(to)
    else (marks = new Set()), (anchor = commits[to].id), pick(to)
    const at = sheet.slot[picked] * ROW
    if (at < list.scrollTop + ROW * 2) list.scrollTop = at - ROW * 2
    else if (at > list.scrollTop + height - ROW * 2) list.scrollTop = at - height + ROW * 2
  }

  function onfield(event: KeyboardEvent) {
    if (event.key === 'Escape' && query) {
      event.preventDefault() // clears the search, the next one closes the dialog
      query = ''
    } else if (trace && !query && /^(Escape|Backspace)$/.test(event.key)) {
      event.preventDefault()
      quit()
    } else if (event.key === 'Enter' || (seeking && /^Arrow(Up|Down)$/.test(event.key))) {
      event.preventDefault()
      seek(event.shiftKey || event.key === 'ArrowUp' ? -1 : 1)
    } else if (/^(Arrow(Up|Down)|Page(Up|Down))$/.test(event.key)) onlist(event)
  }

  function onkeydown(event: KeyboardEvent) {
    if (list && !list.offsetParent) return // another tab is in front
    if ((event.metaKey || event.ctrlKey) && letter(event) === 'f') {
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
  const total = (what: 'added' | 'removed') => files.reduce((n, f) => n + (f[what] ?? 0), 0)

  const ways = ({ file, commit }: Of): Choice[] => {
    const back = (before: boolean) => () => onact({ act: 'restore', file, id: commit!, before }, t('{file} is as it was then. You find it under Changes.', { file }))
    return [
      { icon: 'blame', label: t('Who wrote each line'), run: () => onblame(file, commit!) },
      { icon: 'undo', label: t('Get this version back'), run: back(false) },
      { icon: 'undo', label: t('Get the version before it back'), run: back(true) },
    ]
  }

  async function copy(id: string) {
    await navigator.clipboard.writeText(id)
    play.success()
    copied = true
  }

  /** The menu of a commit also opens where people expect it. */
  async function menu(event: MouseEvent, row: number) {
    event.preventDefault()
    const all = many && marks.has(commits[row].id)
    if (!all) (marks = new Set()), pick(row)
    await tick()
    openAt(event, all ? bin : foot)
  }
  /** The logo of the host a remote is on. A server of your own shows what runs there. */
  function logoOf(remote: string) {
    const host = readLink(remotes.find((r) => r.name === remote)?.url ?? '', '')?.host ?? ''
    return logos[host] ?? logos[`${accounts.find((a) => a.host === host)?.runs}.com`]
  }

  async function twice(event: MouseEvent, commit: Commit, ref?: Ref) {
    places = onswitch(commit, ref)
    await tick()
    if (places.length) openAt(event, there)
  }
  let places = $state.raw<Choice[]>([])
  let there = $state<HTMLElement>()
  let foot = $state<HTMLElement>()
  let bin = $state<HTMLElement>()
</script>

{#snippet marked(text: string)}
  {#each cut(text, words) as part, i (i)}{#if part.hit}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}
{/snippet}

{#snippet change(one: Change, n: number)}
  {const { path, added, removed } = $derived(one)}
  <li style:--n={Math.min(n, 12)}>
    <button class={{ on: beside && path === peek?.file }} data-file={path} aria-current={(beside && path === peek?.file) || undefined} title={one.from ? `${one.from} → ${path}` : path} onclick={() => look(one)}>
      <span class="path"><strong>{path.slice(path.lastIndexOf('/') + 1)}</strong><span>{path.slice(0, path.lastIndexOf('/') + 1)}</span></span>
      {#if added !== null && removed !== null}
        <span class="lines"><b class="more">+{added}</b><b class="less">−{removed}</b></span>
      {/if}
    </button>
  </li>
{/snippet}

{#snippet diff()}
  <DiffView path={repo.path} of={peek} stamp={peek?.commit} empty="" more={ways}>
    {#snippet keys(of)}
      <Key icon="history" label={t('Find every commit that changed {file}', { file: of.file })} tone="plain" onclick={() => track(of.file, of.commit)} />
      <Key icon="edit" label={t('Open in your editor')} tone="plain" onclick={() => onedit(of.file)} />
      {#if !beside}<Key icon="close" label={t('Back to the history')} onclick={() => (play.folder(false), (peeking = false))} />{/if}
    {/snippet}
  </DiffView>
{/snippet}

<svelte:window {onkeydown} />

<div class={['history', { sizing }]} bind:clientHeight={whole} style:--tall="{tall}px">
  <header>
    {#if commits.length}
      <div class="find">
        <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><circle cx="7" cy="7" r="4.3" /><path d="M10.3 10.3l3.2 3.2" /></svg>
        {#if trace}
          <span class="pill" title={trace.text}><Stroke name={trace.kind === 'code' ? 'edit' : 'history'} size={15} /><span>{trace.kind === 'file' ? trace.text.slice(trace.text.lastIndexOf('/') + 1) : trace.text}</span><button aria-label={t('Show everything again')} title={t('Show everything again')} onclick={quit}><svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg></button></span>
        {/if}
        {#each chips as { key, label } (key)}
          <span class={['pill', key]}><i></i><span>{label}</span><button aria-label={t('Without {name}', { name: label })} title={t('Without {name}', { name: label })} onclick={() => toggle(key)}><svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg></button></span>
        {/each}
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
          <span class="count appears" role="status">
            {trace && !trace.at
              ? t('Looking…')
              : hunting
              ? t('{commits} searched', { commits: commitCount(commits.length) })
              : found.length
                ? t('{done} of {total}', { done: found.indexOf(picked) + 1, total: found.length })
                : t('No matches')}
          </span>
          {#if query.trim()}
            <button class="round appears" aria-label={t('Find when this came into the code, or went')} title={t('Find when this came into the code, or went')} onclick={dig}><Stroke name="edit" size={14} /></button>
          {/if}
          <button class="round appears" aria-label={t('Previous match')} title={t('Previous match')} disabled={!found.length} onclick={() => seek(-1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 7.75L6 4.25l3.5 3.5" /></svg>
          </button>
          <button class="round appears" aria-label={t('Next match')} title={t('Next match')} disabled={!found.length} onclick={() => seek(1)}>
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 4.25L6 7.75l3.5-3.5" /></svg>
          </button>
          {#if older || hunting}
            {const label = $derived(hunting ? t('Stop') : t('Search older commits'))}
            <button class="round hunt" aria-label={label} title={label} onclick={hunt}><Stroke name={hunting ? 'close' : 'history'} size={14} /></button>
          {/if}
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
          onpick={show}
        />
      {/if}
      {#if filters.length}
        <Picker options={filters.map((f) => ({ value: f.key, label: f.label, note: f.key === 'wrong' ? `${f.count}` : '' }))} value="" label={t('Show only some commits')} wide={230} onpick={(key) => toggle(key as Only)}>
          {#snippet mark(option)}<i class={['lamp', { on: only[option.value as Only] }]}></i>{/snippet}
          <span class={['how filter', { lit: chips.length }]} title={t('Show only some commits')}><Stroke name="filter" size={19} /></span>
        </Picker>
      {/if}
      <Key icon="tidy" label={t('Tidy up commits')} disabled={!ontidy} onclick={() => (play.tap(), ontidy?.())} />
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
        aria-multiselectable="true"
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
              class={['row', { hit: hits.has(i), wrong: keys[i] === 'wrong', merge: commit.parents.length > 1, marked: many && marks.has(commit.id) }]}
              role="option"
              aria-selected={i === picked || (many && marks.has(commit.id))}
              style:top="{slot * ROW}px"
              style:--n={slot - first}
              style:--color={colors(plan.branches[i])}
              onpointermove={() => (hot = plan.branches[i])}
              onclick={(e) => press(e, i)}
              oncontextmenu={(e) => menu(e, i)}
              ondblclick={(e) => e.metaKey || e.ctrlKey || e.shiftKey || twice(e, commit)}
            >
              {#each refs.slice(0, 2) as ref (ref.kind + ref.name)}
                {const goes = $derived(ref.kind === 'branch' || ref.kind === 'remote')}
                <!-- The menu has it too. -->
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <b class={[ref.kind, { current: ref.kind === 'branch' && commit.id === head }]} title={[ref.name, ref.on && t('{names} is at the same commit', { names: ref.on.map((far) => `${far}/${ref.name}`).join(', ') }), goes && t('Double click to switch to it')].filter(Boolean).join('\n')} ondblclick={(e) => goes && (e.stopPropagation(), twice(e, commit, ref))}>{#if ref.on}<span>{ref.name}</span><i>{#each ref.on as far (far)}{const logo = $derived(logoOf(far))}{#if logo}<svg viewBox="0 0 24 24" width="12" height="12" aria-hidden="true"><path d={logo.path} /></svg>{:else}<Stroke name="remote" size={12} />{/if}{/each}</i>{:else}{ref.name}{/if}</b>
              {/each}
              {#if refs.length > 2}<b title={refs.map((r) => r.name).join('\n')}>+{refs.length - 2}</b>{/if}
              <span class="subject">{@render marked(brief(commit.subject))}{#if (words.length || trace) && why(commit, i)}<span class="reason">{@render marked(why(commit, i) || '')}</span>{/if}</span>
              <span class={['who', { me: keys[i] !== 'other' }]} style:--dot={tone(keys[i], accounts)}>{@render marked(whose(commit, mine, accounts))}</span>
              <time>{commit.day === sheet.days[slot] ? commit.time : short(commit.day)}</time>
            </div>
          {/each}
        </div>
        {#if older}<p class="end">{t('Reading older commits…')}</p>{:else if onolder && !seeking}<p class="end short">{t('This clone has only the newest commits.')} <button class="button" onclick={onolder}>{t('Get the older ones')}</button></p>{/if}
      </div>

      {#if today}
        <div class={['now', { asked: today === day }]} aria-hidden="true">{#key today}<span class="swap">{long(today)}</span>{/key}</div>
      {/if}
      {#if found.length}
        {#each strip as share, i (i)}{#if share}<i class="tick" style:top="{10 + i * BAR}px" style:opacity={0.2 + 0.8 * share}></i>{/if}{/each}
      {/if}
    </div>
  {/if}

  <div class={['deck', { open, settled }]}>
    <div class="slab" ontransitionend={settle}>
  <span bind:this={there}><Menu choices={places} label={t('No branch ends at this commit.')} unseen /></span>
  <footer bind:this={foot}>
    {#if chosen}
      {#if open}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div class="grip" role="separator" aria-orientation="horizontal" aria-label={t('More room above or below')} aria-valuenow={Math.round((tall / (whole || 1)) * 100)} tabindex="0" title={t('Drag for more room')} onpointerdown={size} onkeydown={step} ondblclick={() => ((share = 0.5), localStorage.removeItem('panel'))}><i></i></div>
      {/if}
      <button class={['round', { open }]} aria-expanded={open} aria-label={t('What changed in it')} title={open ? t('Close') : t('What changed in it')} onclick={() => (play.tap(), slide(!open))}>
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2.5 7.75L6 4.25l3.5 3.5" /></svg>
      </button>
      {#key chosen.id}
        <div class="chosen">
          <strong>{brief(chosen.subject)}</strong>
          <span class="about">
            <span>{chosen.name} &lt;{chosen.email}&gt; · {short(chosen.day)} {chosen.time}</span>
            {#if keys[picked] === 'wrong' && account}
              <span class="bad">{t('Made as {email}, but this repo uses {label}.', { email: chosen.email, label: account.label })}
                {#if fixable && !fixable.ids.includes(chosen.id)}{t("It's already pushed, so it stays.")}{/if}</span>
            {:else if seal}
              <span class={['by', { bad: seal.bad }]} title={seal.text}>{seal.text}</span>
            {:else}
              <span>&nbsp;</span>
            {/if}
          </span>
        </div>
      {/key}
      {#if seal?.wax}{#key chosen.id}<span class="wax" title={seal.text}><Seal {...seal.wax} size={34} /></span>{/key}{/if}
      <button class="button id" title={t('Copy the commit ID')} aria-label={t('Copy the commit ID')} onclick={() => copy(chosen.id)}>
        {#key copied}<span class="swap">{copied ? t('Copied') : chosen.id.slice(0, 7)}</span>{/key}
      </button>
      <Menu choices={choices(chosen, own.some((c) => c.id === chosen.id))} label={t('What to do with this commit')} key />
    {/if}
    <!-- What you do with all that are chosen. It comes up over the one below. -->
    <div class={['tray', { up: many }]} inert={!many} bind:this={bin}>
      <span class="screen" role="status" aria-label={commitCount(kept.count)}>{#each `${kept.count}` as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={16} />{/each}</span>
      <span class="count">{commitCount(kept.count).replace(/[\d,]+ ?/, '')}</span>
      {#each kept.choices as { icon, label, run } (label)}<button class="button do" title={label} onclick={run}><Stroke name={icon} size={18} /><span>{label}</span></button>{/each}
      <span class="spot"><Menu choices={kept.choices} label={t('What to do with them')} unseen /></span>
      <Key icon="close" label={t('Choose only one')} tone="plain" onclick={() => ((marks = new Set()), list?.focus())} />
    </div>
  </footer>
      <div class={['sheet', { beside }]} inert={!open}>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="info" onkeydown={onfiles}>
          {#if detail}
            {#key detail.id}
              {const long = $derived(detail.body.length > 360 || detail.body.split('\n').length > 7)}
              {#if detail.body}
                <div class={['body', { folded: long && unfolded !== detail.id }]}>{@render marked(detail.body)}</div>
                {#if long && unfolded !== detail.id}<button class="unfold" onclick={() => (play.tap(), (unfolded = detail!.id))}>{t('All of it')}</button>{/if}
              {/if}
              <p class="sum">{#if files.length}<span>{fileCount(files.length)}</span><b class="more">+{total('added')}</b><b class="less">−{total('removed')}</b>{:else}{t('No file changed in it')}{/if}</p>
              <ul>
                {#each files.slice(0, SHOWN) as one, n (one.path)}
                  {@render change(one, n)}
                {/each}
                {#if files.length > SHOWN}<li class="rest">{t('{n} more', { n: files.length - SHOWN })}</li>{/if}
              </ul>
            {/key}
          {/if}
        </div>
        {#if beside && open}<div class="code">{@render diff()}</div>{/if}
      </div>
    </div>
  </div>

  {#if !beside}<div class={['peek', { peeking }]} inert={!peeking}>{#if peek}{@render diff()}{/if}</div>{/if}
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

  .hunt {
    animation: show 240ms ease;
  }

  .filter {
    width: 36px;
    border-radius: 11px;
    color: var(--ink);
  }

  .filter::after {
    top: 5px;
    right: 5px;
  }

  .lamp {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--ring);
    opacity: 0.5;
  }

  .lamp.on {
    background: var(--bead), var(--lamp);
    box-shadow: 0 0 7px var(--lamp);
    opacity: 1;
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
    outline: 2px solid var(--lamp);
  }

  .find > svg {
    flex-shrink: 0;
    margin: 0 -4px 0 12px;
    color: var(--quiet);
  }

  /* What git looks for, as a token in the field. */
  .pill {
    display: flex;
    flex-shrink: 0;
    gap: 6px;
    align-items: center;
    max-width: 55%;
    height: 24px;
    margin-left: 10px;
    padding: 0 3px 0 8px;
    border-radius: 999px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    font-size: 13px;
    font-weight: 500;
    animation: show 180ms ease;
  }

  .pill > i {
    flex-shrink: 0;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--bead), var(--lamp);
  }

  .pill.wrong > i {
    background: var(--bead), var(--alert);
  }

  .pill > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pill button {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--quiet);
  }

  .pill button:hover {
    background: var(--well);
    color: var(--ink);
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

  .marked {
    background: linear-gradient(90deg, transparent var(--gutter), color-mix(in oklab, var(--lamp) 20%, transparent) calc(var(--gutter) + 60px));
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

  /* With the remotes that have it at the same commit. */
  b:has(> i) {
    display: inline-flex;
    max-width: 240px;
    padding-right: 7px;
  }

  b > span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  b > i {
    display: flex;
    flex-shrink: 0;
    gap: 3px;
    align-items: center;
    margin-left: 7px;
    padding-left: 6px;
    border-left: 1px solid color-mix(in srgb, currentColor 34%, transparent);
    font-style: normal;
  }

  .all b svg {
    position: static;
  }

  b > i > svg path {
    fill: currentColor;
    stroke: none;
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
  .dim .all > svg path:not(.lit) {
    opacity: 0.25;
  }

  .dim g:not(.lit) {
    opacity: 0.4;
  }

  /* While searching, everything else steps back. */
  .seeking :is(.row, g):not(.hit) {
    opacity: 0.3;
  }

  .seeking .all > svg path {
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

  .short {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    justify-content: center;
    color: var(--quiet);
  }

  .reason {
    margin-left: 10px;
    color: var(--quiet);
    font-size: 13px;
  }

  /* What changed in the chosen commit. It slides up over the list, with its bar on top. */
  .deck {
    --bar: 62px;
    position: relative;
    flex-shrink: 0;
    height: var(--bar);
  }

  .settled {
    height: calc(var(--bar) + var(--tall));
  }

  .slab {
    position: absolute;
    inset: auto 0 0;
    height: calc(var(--bar) + var(--tall));
    background: var(--card);
    transform: translateY(var(--tall));
    transition: transform 240ms var(--ease-out);
  }

  .open .slab {
    transform: none;
  }

  /* The round corners of the list, on the way up. */
  .slab::before {
    content: '';
    position: absolute;
    inset: -16px 0 100%;
    background:
      radial-gradient(circle at 100% 0, transparent 15.5px, var(--card) 16px) 0 0 / 16px 16px no-repeat,
      radial-gradient(circle at 0 0, transparent 15.5px, var(--card) 16px) 100% 0 / 16px 16px no-repeat;
    pointer-events: none;
  }

  .sheet {
    height: var(--tall);
    visibility: hidden;
    transition: visibility 0s 240ms;
  }

  .open .sheet {
    visibility: visible;
    transition: none;
  }

  .beside {
    display: grid;
    grid-template: minmax(0, 1fr) / clamp(210px, 34%, 340px) minmax(0, 1fr);
    gap: 14px;
  }

  .info {
    height: 100%;
    padding: 4px 4px 6px 0;
    overflow: hidden auto;
  }

  .code {
    min-width: 0;
    min-height: 0;
  }

  .body {
    padding: 0 6px 0 4px;
    line-height: 1.55;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
    animation: rise 200ms var(--ease-out);
  }

  .folded {
    max-height: 131px;
    overflow: hidden;
    -webkit-mask-image: linear-gradient(#000 78%, transparent);
    mask-image: linear-gradient(#000 78%, transparent);
  }

  .unfold {
    padding: 2px 4px;
    border: 0;
    background: none;
    color: var(--quiet);
    font-size: 13px;
    font-weight: 500;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .unfold:hover {
    color: var(--ink);
  }

  .sum {
    display: flex;
    gap: 9px;
    padding: 0 4px 5px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  :is(.body, .unfold) + .sum {
    padding-top: 11px;
  }

  .sum .more,
  .lines .more {
    color: light-dark(#12804f, #4fd69c);
  }

  .sum .less,
  .lines .less {
    color: light-dark(#b3264a, #ff8ba5);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    animation: rise 200ms var(--ease-out) calc(var(--n) * 6ms) backwards;
  }

  li button {
    display: flex;
    gap: 9px;
    align-items: center;
    width: 100%;
    height: 32px;
    padding: 0 9px;
    border: 0;
    border-radius: 9px;
    outline-offset: -2px;
    background: none;
    text-align: left;
  }

  li button:hover {
    background: var(--hover);
  }

  li .on,
  li .on:hover {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 26%, transparent), color-mix(in oklab, var(--lamp) 9%, transparent) 80%);
  }

  .rest {
    padding: 4px 10px;
    color: var(--quiet);
    font-size: 13px;
  }

  /* Between the two parts. Pull it up or down. */
  .grip {
    position: absolute;
    inset: -2px 0 auto;
    z-index: 1;
    display: grid;
    place-items: center;
    height: 13px;
    cursor: row-resize;
    touch-action: none;
  }

  .grip i {
    width: 44px;
    height: 5px;
    border-radius: 999px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 140ms ease;
  }

  .grip:hover i,
  .sizing .grip i {
    background: var(--lamp);
  }

  .sizing {
    cursor: row-resize;
  }

  /* A long folder gives way, the file name stays. */
  .path {
    display: flex;
    flex: 1;
    gap: 7px;
    align-items: baseline;
    min-width: 0;
    white-space: nowrap;
  }

  .path > * {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .path span {
    flex: 1 9 0;
    color: var(--quiet);
    font-size: 12.5px;
  }

  .path strong {
    flex: 0 1 auto;
    font-weight: 500;
  }

  .info b {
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

  footer .round svg {
    transition: transform 240ms var(--ease-out);
  }

  footer .round.open svg {
    transform: rotate(180deg);
  }

  footer {
    position: relative;
    display: flex;
    gap: 11px;
    align-items: center;
    height: var(--bar);
    padding: 9px 2px 0;
  }

  .tray {
    position: absolute;
    inset: 8px 0 3px;
    z-index: 2;
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 0 9px 0 12px;
    border-radius: 16px;
    background: var(--card) var(--sheen);
    box-shadow: var(--key);
    opacity: 0;
    transform: scale(0.97);
    visibility: hidden;
    transition: opacity 140ms ease, transform 200ms var(--ease-out), visibility 0s 200ms;
  }

  .up {
    opacity: 1;
    transform: none;
    visibility: visible;
    transition: opacity 140ms ease, transform 220ms var(--ease-out);
  }

  .tray .screen {
    display: flex;
    gap: 2px;
    padding: 7px 8px;
  }

  .tray .count {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: 0;
  }

  .do {
    display: flex;
    gap: 8px;
    align-items: center;
    height: 36px;
    border-radius: 11px;
  }

  /* With words for all five, the last ones would be outside of the window. */
  .do:nth-of-type(n + 3) span {
    display: none;
  }

  .spot {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .spot :global(.list) {
    pointer-events: auto;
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

  .about {
    display: flex;
    gap: 10px;
  }

  .about > span {
    flex: 0 1 auto;
    min-width: 60px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .chosen .bad {
    color: var(--alert-text);
  }

  .by,
  .wax {
    animation: rise 240ms var(--ease-out);
  }

  .wax {
    flex-shrink: 0;
    rotate: -8deg;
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

    b:has(> i) {
      max-width: 104px;
    }

    .row b:nth-of-type(n + 2) {
      display: none;
    }

    /* The search with its keys, then the rest. */
    .find {
      flex: 1 1 200px;
    }

    header > :global(.group) {
      flex: 1;
      order: 1;
    }

    header > .button {
      order: 1;
    }

    .do span {
      display: none;
    }

    /* Its ID is in the menu too. */
    .id {
      display: none;
    }

    .deck {
      --bar: 76px;
    }

    .about {
      display: grid;
      gap: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .glow,
    .row,
    h3,
    .now,
    .slab,
    .sheet,
    .tray,
    footer .round svg {
      transition: none;
    }

    .body,
    li,
    .chosen,
    .by,
    .wax,
    .ping,
    .halo {
      animation: none;
    }
  }
</style>
