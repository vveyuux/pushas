<script lang="ts">
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { open } from '@tauri-apps/plugin-dialog'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { openUrl, revealItemInDir } from '@tauri-apps/plugin-opener'
  import { setContext, tick, untrack } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { MediaQuery } from 'svelte/reactivity'
  import { fade, slide } from 'svelte/transition'
  import { ask, question as asked } from './ask.svelte'
  import AccountCard from './AccountCard.svelte'
  import { carry } from './carry'
  import AppearanceDialog from './AppearanceDialog.svelte'
  import AccountDialog from './AccountDialog.svelte'
  import AllTagsDialog from './AllTagsDialog.svelte'
  import AutoDialog from './AutoDialog.svelte'
  import AskDialog from './AskDialog.svelte'
  import Beam from './Beam.svelte'
  import ChangesDialog from './ChangesDialog.svelte'
  import CloneDialog from './CloneDialog.svelte'
  import Dock from './Dock.svelte'
  import Dots from './Dots.svelte'
  import Folder from './Folder.svelte'
  import Key from './Key.svelte'
  import KeysDialog from './KeysDialog.svelte'
  import EditorDialog from './EditorDialog.svelte'
  import FolderDialog from './FolderDialog.svelte'
  import Guide from './Guide.svelte'
  import HelpDialog from './HelpDialog.svelte'
  import { letter } from './keys'
  import { hold, room, smooth } from './leave'
  import LostDialog from './LostDialog.svelte'
  import RemoveDialog from './RemoveDialog.svelte'
  import RepoPage from './RepoPage.svelte'
  import RepoWindow from './RepoWindow.svelte'
  import ReportDialog from './ReportDialog.svelte'
  import { scrub } from './scrub'
  import ShimDialog from './ShimDialog.svelte'
  import SignDialog from './SignDialog.svelte'
  import StartDialog from './StartDialog.svelte'
  import StorageDialog from './StorageDialog.svelte'
  import Letter from './Letter.svelte'
  import Menu, { openAt, type Choice } from './Menu.svelte'
  import MoveDialog from './MoveDialog.svelte'
  import MusicDialog from './MusicDialog.svelte'
  import Opening from './Opening.svelte'
  import Party from './Party.svelte'
  import Palette, { type Way } from './Palette.svelte'
  import Picker from './Picker.svelte'
  import Segments from './Segments.svelte'
  import Stroke from './Stroke.svelte'
  import Shelf from './Shelf.svelte'
  import Sticker from './Sticker.svelte'
  import Tag from './Tag.svelte'
  import TagDialog from './TagDialog.svelte'
  import TagsDialog from './TagsDialog.svelte'
  import Tape from './Tape.svelte'
  import Title from './Title.svelte'
  import Toast from './Toast.svelte'
  import { foil } from './foil'
  import { flow, GLIDE, places } from './flow'
  import { inLine, put, type Order } from './order'
  import { sorter } from './sorter.svelte'
  import { sortCommits, strangers, tally } from './activity'
  import { changes } from './changes'
  import { api, linked, shares, type Account, type Act, type BarItem, type BarSong, type Commits, type Fresh, type Past, type Place, type Repo, type Snapshot, type Tone } from './api'
  import { fresh as freshColor, hues, paint, read } from './color'
  import { fit, press, rgb } from './gloss'
  import { short, writes } from './glyphs'
  import { emailPage, hostName, keyPage, place, proofPage, web } from './hosts'
  import { answer, commitCount, kindOf, language, repoCount, t } from './i18n.svelte'
  import { logoOf, logos } from './logos'
  import { few, group, inOrder, plus } from './tags'
  import Recheck from './Recheck.svelte'
  import { records } from './records'
  import { music, play, setMusicVolume, prepare, setOrder, skip as next, spin, unlock } from './sound.svelte'
  import { mac, style } from './theme.svelte'

  let data = $state<Snapshot>()
  let commits = $state.raw<Commits>({})
  let past = $state.raw<Past>() // it comes in after the commits
  let older = $state.raw<Commits>({}) // every day there is, for going back in time
  let view = $state('all') // 'all', 'none', 'wrong' or an account id
  let filter = $state('')
  let picked = $state<string>() // a tag, or '' for the repos without one
  let tagging = $state('') // the path of the repo whose tags are open
  let grouping = $state.raw<{ name: string }>() // the tag whose repos you choose, without a name for a new one
  let sorting = $state.raw<{ name: string }>() // the window with all tags, and which one is open in it
  let editing = $state<Account>()
  let measuring = $state(false)
  let styling = $state(false)
  let listening = $state(false) // the records
  let helping = $state(false)
  let reading = $state(false) // what's new
  let checks = $state(0) // how often the menu bar asked for an update meanwhile
  let automating = $state(false)
  let equipping = $state.raw<{ why?: string; again?: () => void }>() // choosing an editor
  let keying = $state(false) // the keys there are
  let moving = $state(false) // accounts to or from another computer
  let typing = $state(false) // the command for the terminal
  let reporting = $state(false)
  let trouble = $state.raw({ said: '', at: '' }) // what went wrong last
  let signing = $state('') // the account whose signature is open
  let update = $state('') // the version that is ready
  let updating = $state(false)
  let later = $state(false) // it waits in the corner instead
  let choosing = $state.raw<Place>() // the folders to choose repos from
  let cloning = $state(false)
  let hovering = $state(false) // something is dragged over the window
  type Sync = 'fetch' | 'pull' | 'push'
  let syncing = $state<Record<string, Sync>>({})
  let fetching = $state(false) // all of them
  let removing = $state<Repo>()
  let finding = $state.raw<Way[]>() // everything there is to do, to look for by name
  const rooms = $state<Record<string, ReturnType<typeof RepoPage>>>({}) // the pages of the repos that are open
  let missed = $state(false) // the window with what is gone
  let starting = $state<{ path: string; fresh?: Fresh; there?: string; from?: Place }>() // a folder without git, or a repo without a remote
  let messages = $state<{ id: number; text: string; tone: Tone; about?: Account; act?: Act; lasts?: number; /** Beside what you pressed, else in the corner. */ at?: DOMRect }[]>([]) // the last one is the newest
  let checking = $state<string[]>([]) // the accounts being checked
  let scanning = $state(false)
  let graphing = $state.raw<{ repo: Repo; tab?: 'changes' | 'history'; day?: string; wrong?: number }>()
  let tagLine = $state.raw<string[]>(JSON.parse(localStorage.getItem('tags') ?? '[]')) // your tags, in the order you gave them
  let tabs = $state.raw<string[]>(JSON.parse(localStorage.getItem('tabs') ?? '[]')) // paths of the repos with a tab
  let year = $state(localStorage.getItem('span') === 'year')
  let filterBox = $state<HTMLInputElement>()
  type Layout = 'rows' | 'cards' | 'owners'
  let layout = $state((localStorage.getItem('layout') ?? 'rows') as Layout)
  let list = $state<HTMLElement>()
  let scrolled = $state(false) // the accounts, off their top
  let below = $state(false) // more accounts, out of sight

  /** Sits after the last account, and is out of sight while there are more below. */
  function atEnd(node: HTMLElement) {
    const watch = new IntersectionObserver(([end]) => (below = !end.isIntersecting), { root: node.parentElement })
    watch.observe(node)
    return () => watch.disconnect()
  }

  const accounts = $derived(data?.accounts ?? [])
  const repos = $derived(data?.repos ?? [])
  const activity = $derived(sortCommits(commits, repos, accounts))
  const ages = $derived(sortCommits(older, repos, accounts))
  const others = $derived(data?.others ?? {})
  /** Every email you commit with, like `Saved::emails` in Rust. */
  const own = $derived(new Set([...accounts.map((a) => a.email), data?.default_email ?? '', ...Object.keys(others).filter((email) => others[email])].map((e) => e.toLowerCase())))
  const all = $derived(tally(past ?? {}, repos, accounts, own))
  const asking = $derived(strangers(past ?? {}, own, others))
  let sort = $state((localStorage.getItem('repo-sort') ?? 'name') as Order)
  let mine = $state.raw<string[]>(JSON.parse(localStorage.getItem('repo-order') ?? '[]')) // paths of the repos in your own order
  let made = $state.raw<Record<string, number>>(JSON.parse(localStorage.getItem('repo-latest') ?? '{}')) // kept, so they are in line before git has said it again
  const ordered = $derived.by(() => inLine(repos, sort, { mine, latest: made, tags: names }))
  const viewed = $derived(ordered.filter((r) => view === 'all' || (view === 'wrong' ? r.path in all.wrong : (r.account ?? (lost.has(r.path) ? 'lost' : 'none')) === view)))
  /** Your tags, with how many of these repos have each. The last one has no name: the repos without a tag. */
  const colors = $derived(data?.tag_colors ?? {})
  const names = $derived(inOrder([...new Set([...Object.keys(colors), ...repos.flatMap((r) => r.tags)])], tagLine, repos))
  const tags = $derived.by(() => {
    const count: Record<string, number> = {}
    for (const r of viewed) for (const tag of r.tags) count[tag] = (count[tag] ?? 0) + 1
    const all = names.map((name) => ({ name, count: count[name] ?? 0 }))
    return names.length && repos.some((r) => !r.tags.length) ? [...all, { name: '', count: viewed.filter((r) => !r.tags.length).length }] : all
  })
  const tag = $derived(tags.some((it) => it.name === picked) ? picked : undefined) // its last repo can lose it
  const shown = $derived.by(() => {
    const words = filter.toLowerCase()
    return viewed.filter(
      (r) => (tag === undefined || (tag ? r.tags.includes(tag) : !r.tags.length)) && `${r.name} ${r.path} ${r.remote ?? ''} ${r.tags.join(' ')}`.toLowerCase().includes(words),
    )
  })
  /** Always every repo, so another view or layout only hides and moves rows. By owner, the one with the most repos comes first. */
  const listed = $derived.by(() => {
    if (layout !== 'owners') return ordered
    const owned: Record<string, Repo[]> = {}
    for (const r of shown) (owned[place(r.remote).owner] ??= []).push(r)
    return [...Object.values(owned).sort((a, b) => b.length - a.length).flat(), ...ordered.filter((r) => !shown.includes(r))]
  })
  /** The rows you have been near. The others are empty until then: with hundreds of repos, every press and every window would take all of them along. */
  const met = new Set<string>()
  let nearer = $state(0)
  const drawn = $derived.by(() => {
    void nearer
    for (const r of shown.slice(0, 30)) met.add(r.path) // what a press shows is there in the same frame
    return new Set(met)
  })
  const narrow = new MediaQuery('max-width: 820px') // everything scrolls together there, as in the styles
  const scroller = () => (narrow.current ? list!.parentElement! : list!)
  const nears = new Map<Element, IntersectionObserver>()
  function comesNear(node: HTMLElement) {
    const root = node.closest(narrow.current ? '.cards' : '.list')!
    let watch = nears.get(root)
    if (!watch) {
      const see = (rows: IntersectionObserverEntry[]) => {
        const come = rows.filter((row) => row.isIntersecting)
        for (const { target } of come) met.add((target as HTMLElement).dataset.path!), watch!.unobserve(target)
        if (come.length) nearer++
      }
      nears.set(root, (watch = new IntersectionObserver(see, { root, rootMargin: '1200px 0px' })))
    }
    watch.observe(node)
    return () => watch.unobserve(node)
  }
  /** When you last committed there, as far as the chart goes back. */
  function last(repo: Repo) {
    const day = Object.keys(commits[repo.path] ?? {}).sort().at(-1)
    if (!day) return ''
    const back = Math.round((new Date().setHours(12, 0, 0, 0) - +new Date(`${day}T12:00`)) / 864e5)
    return new Intl.RelativeTimeFormat(language.now, { numeric: 'auto' }).format(-back, 'day')
  }

  function keepOrder(next: Order, line = mine) {
    localStorage.setItem('repo-sort', (sort = next))
    localStorage.setItem('repo-order', JSON.stringify((mine = line)))
  }
  async function readLast() {
    made = fresh(await api.latest().catch(() => made), made)
    localStorage.setItem('repo-latest', JSON.stringify(made))
  }
  async function sortRepos(next: Order) {
    play.tap()
    if (next === 'latest') await readLast()
    // Your own begins as they lie now.
    keepOrder(next, next === 'mine' && !mine.length ? ordered.map((r) => r.path) : mine)
    turn()
  }
  /** Drag a row to another place. Whatever they were sorted by, from then on it is your own order. */
  const lane = sorter(
    (from, to) => {
      const before = { sort, mine }
      keepOrder('mine', put(ordered.map((r) => r.path), inList[from].path, inList[to].path, to > from))
      play.slide()
      if (before.sort !== 'mine') say(t('The repos are in your own order now.'), '', undefined, { label: t('Undo'), run: () => keepOrder(before.sort, before.mine) })
    },
    {
      slots: (list) => [...list.querySelectorAll<HTMLElement>(':scope > .item:not([hidden])')],
      // By owner it stays with its owner.
      range(from, count) {
        if (layout !== 'owners') return [0, count - 1]
        const whose = inList.map((r) => place(r.remote).owner)
        return [whose.indexOf(whose[from]), whose.lastIndexOf(whose[from])]
      },
      scroller: () => scroller(),
    },
  )
  function grabRow(event: PointerEvent, repo: Repo) {
    if (!(event.target as Element).closest('button:not(.open), .tag, .problem')) lane.grab(event, list!.firstElementChild as HTMLElement, nth.get(repo.path)!)
  }

  function arrange(next: Layout) {
    localStorage.setItem('layout', next)
    layout = next
    turn()
  }

  /** Another choice of repos begins at the top. */
  let upward = false
  async function turn() {
    upward = true
    await tick()
    if (upward && list) scroller().scrollTop = 0
    upward = false
  }
  /** Which rows there are, and in what order. When that changes they glide, whatever changed it. */
  const inList = $derived(listed.filter((r) => shown.includes(r)))
  const nth = $derived(new Map(inList.map((r, i) => [r.path, i])))
  const lined = $derived([layout, ...inList.map((r) => r.path)].join('\n'))
  let was: ReturnType<typeof places> | undefined
  let laid = '' // the layout they were in
  let tall = 0
  $effect.pre(() => {
    void lined
    untrack(() => {
      const rows = list?.firstElementChild as HTMLElement | undefined
      was = laid && rows ? places(rows) : undefined
      tall = list?.offsetHeight ?? 0
      // Rows that come back would play how they came in when the app opened, and lines in them would slide.
      if (was) rows!.querySelectorAll<HTMLElement>('.item, .item .label').forEach((e) => (e.style.animation = 'none'))
    })
  })
  $effect(() => {
    void lined
    untrack(() => {
      const before = laid
      if (shown.length) laid = layout
      if (!was || !list) return
      for (const motion of list.getAnimations({ subtree: true })) if (motion.effect?.getComputedTiming().endTime !== Infinity) motion.finish()
      if (upward) scroller().scrollTop = 0
      upward = false
      if (prefersReducedMotion.current) return
      flow(list.firstElementChild as HTMLElement, scroller().getBoundingClientRect(), before === layout ? was : new Map())
      // In a narrow window it is as tall as its rows.
      if (tall !== list.offsetHeight) list.animate({ height: [`${tall}px`, `${list.offsetHeight}px`] }, { duration: 300, easing: GLIDE })
      hold(list)
    })
  })

  const shownAccount = $derived(accounts.find((a) => a.id === view))
  const title = $derived(view === 'none' ? t('No account') : view === 'wrong' ? t('Wrong account') : (shownAccount?.label ?? t('Repos')))
  const gone = $derived(data?.gone ?? [])
  const lost = $derived(new Map(gone.filter((g) => g.kind === 'repo').map((g) => [g.path, g.why])))
  const astray = $derived(gone.filter((g) => g.why !== 'drive').length)
  const missing = $derived(repos.filter((r) => !r.account && !lost.has(r.path)).length)
  const unassigned = $derived(shown.filter((r) => !r.account && !r.problem))

  /** The same again would still draw all of it, and hold up whatever moves meanwhile. */
  const fresh = <T,>(next: T, now: T) => (JSON.stringify(next) === JSON.stringify(now) ? now : next)
  let latest = 0
  let settled = 0 // the last one that got to its end
  let stamp = $state('') // how the repos were when they were last read
  let seen = '' // what the commits on screen were read for
  const now = () => JSON.stringify([stamp, year, new Date().toDateString(), [...own], accounts.map((a) => a.name), data?.default_name])
  async function refresh() {
    const turn = ++latest
    stamp = await api.stamp().catch(() => stamp) // first, so what comes in while reading is seen as new
    const count = () => api.commits(year ? 372 : 31)
    const counting = data?.gitless || now() === seen ? undefined : count()
    counting?.catch(() => {}) // reported below, unless `load` fails first
    const next = await api.load()
    if (data && turn !== latest) return // but the first answer always counts, `launch` waits for it
    data = fresh(next, data)
    if (next.gitless) return void (settled = turn) // the opening screen waits for it
    if (view === 'none' && !missing) view = 'all' // its button is gone
    trace()
    const key = now()
    if (key === seen) return void (settled = turn) // nothing new, so the chart is left alone
    const days = await (counting ?? count())
    if (turn !== latest) return
    if (sort === 'latest') await readLast() // with them, so the rows move once
    commits = fresh(days, commits)
    look(turn, key)
  }

  let traced = '' // what was gone when it last looked
  /** Something was moved or renamed: finds it and says so. What it can't find, it looks for again when you come back to the window. */
  async function trace() {
    const now = astray || data!.broken ? JSON.stringify([gone, data!.broken]) : ''
    if (now === traced) return
    traced = now
    const moved = now ? await api.follow().catch(() => []) : []
    if (!moved.length) return
    const [{ kind, name, to }] = moved
    play.success()
    await refresh()
    if (moved.length > 1) say(t('{n} things had moved. PushAs found them again.', { n: moved.length }))
    else if (kind === 'settings') say(t('A settings file of PushAs was gone. It is back.'))
    else if (kind === 'key') say(t('The key of {name} had moved. PushAs found it again.', { name }))
    else say(t('{name} had moved. PushAs found it in {to}.', { name, to }))
  }

  /** Nothing waits for this, all commits of a big repo take a second. */
  async function look(turn: number, key: string) {
    const next = await api.past().catch(() => past)
    if (turn !== latest) return
    past = fresh(next, past)
    if (view === 'wrong' && !Object.keys(all.wrong).length) view = 'all'
    const days = await api.commits(20_000).catch(() => older) // git finds nothing at all from before 1970
    if (turn !== latest) return
    older = fresh(days, older)
    seen = key
    settled = turn
  }

  // Commits made in an editor or a terminal show up by themselves, but not in a window nobody sees.
  $effect(() => {
    const timer = setInterval(async () => {
      if (document.hidden) return
      if (data?.gitless) return void refresh().catch(() => {})
      const next = await api.stamp().catch(() => stamp)
      if (next !== stamp) refresh().catch(() => {})
    }, 1000)
    return () => clearInterval(timer)
  })

  function setYear(next: boolean) {
    year = next
    localStorage.setItem('span', next ? 'year' : 'month')
    if (next) refresh().catch((e) => say(String(e), 'bad')) // the month is already in the year
  }

  /** One line goes while another comes, and together they stay as tall. */
  const LASTS = 4000
  let said = 0
  setContext('toasts', { get toasts() { return toasts }, said: () => said })
  const drop = (id: number) => (messages = messages.filter((m) => m.id !== id))
  const hush = (about?: Account) => (messages = messages.filter((m) => m.about?.id !== about?.id))
  /** The message goes when you press its button. */
  const closing = (id: number, { label, run, or }: Act): Act => ({ label, run: () => (drop(id), run()), or: or && closing(id, or) })
  function say(text: string, tone: Tone = '', about?: Account, act?: Act) {
    settle()
    const id = ++said
    const at = tone ? spotted() : undefined
    // Each account keeps its own message, and the rest share one. The next one takes the place of the last.
    const n = messages.findIndex((m) => m.about?.id === about?.id)
    messages.splice(n < 0 ? messages.length : n, 1, { id, text: answer(text), tone, about, at, act: act && closing(id, act), lasts: tone === 'bad' || at ? undefined : act ? LASTS * 2 : LASTS })
    if (tone === 'bad') play.fail()
    else if (!at) setTimeout(() => drop(id), act ? LASTS * 2 : LASTS)
    return id
  }

  let pressed: { when: number; at: DOMRect | Element } | undefined // the last thing you did, with the mouse or a key
  /** Where to answer that. Not when it took so long that you are somewhere else by now. */
  function spotted() {
    if (!pressed || performance.now() - pressed.when > 10_000) return
    if (pressed.at instanceof DOMRect) return pressed.at
    const box = pressed.at.getBoundingClientRect()
    if (box.width && box.height < 150) return box
  }
  /** What needs an answer stands there until you do something else. Then it goes to the corner, or away if there was nothing to answer. */
  function settle() {
    if (!messages.some((m) => m.at)) return
    messages = messages.filter((m) => !m.at || m.tone === 'bad' || m.act).map((m) => {
      if (!m.at) return m
      if (m.tone !== 'bad') setTimeout(() => drop(m.id), LASTS * 2)
      return { ...m, at: undefined, lasts: m.tone === 'bad' ? undefined : LASTS * 2 }
    })
  }
  const elsewhere = ({ target }: Event) => (target as Element).closest?.('.toast') || settle()
  /** Under it, or above it when there is no room, and never on it: a second click there means what it meant before. */
  const beside = (at?: DOMRect) => (node: HTMLElement) => {
    if (!at) return
    const up = innerHeight - at.bottom < node.offsetHeight + 80 && at.top > innerHeight - at.bottom
    const left = Math.max(12, Math.min(at.left - 34, innerWidth - node.offsetWidth - 12))
    node.style.left = `${left}px`
    node.style[up ? 'bottom' : 'top'] = `${up ? innerHeight - at.top + 14 : at.bottom + 14}px`
    node.style.setProperty('--from', `${at.left - left}px ${up ? '100%' : '0'}`)
  }

  let calm = $state(true) // the corner had nothing to say for a moment. What you do often says something right after it cleared the last answer
  $effect(() => {
    if (messages.some((m) => !m.at)) return void (calm = false)
    const timer = setTimeout(() => (calm = true), 600)
    return () => clearTimeout(timer)
  })
  /** What is on screen. The corner says that there is an update when it has nothing else to say, on the same plate. */
  function notes(since?: number) {
    const all = messages.filter((m) => m.id > (since ?? 0)).map((m) => ({ ...m, kind: m.tone || ('good' as const), key: m.at ? `${m.id}` : `in ${m.about?.id ?? ''}` }))
    if (since !== undefined || messages.some((m) => !m.at)) return all
    const wait = updating
      ? { kind: 'busy' as const, text: t('Updating. PushAs opens again by itself.') }
      : update && ready && !later && calm && { kind: 'update' as const, text: t('PushAs {version} is ready', { version: update }) }
    return wait ? [...all, { ...wait, id: wait.kind, key: 'in ', at: undefined, about: undefined, act: undefined, lasts: undefined }] : all
  }
  /** The others make room. They hang at the right and stand on the bottom, whatever their size. */
  const shift = (_: Element, { from, to }: { from: DOMRect; to: DOMRect }) => {
    const [x, y] = [from.right - to.right, from.bottom - to.bottom]
    return { duration: (x || y) && !prefersReducedMotion.current ? 300 : 0, easing: cubicOut, css: (_: number, u: number) => `transform: translate(${x * u}px, ${y * u}px)` }
  }

  /** What opens last is on top, so this waits for the window it is in. */
  const over = (node: HTMLElement, since?: number) => void (since !== undefined && tick().then(() => node.isConnected && node.showPopover()))

  type Where = { repo?: Repo; account?: Account; link?: string; again?: (account?: string) => void }
  /** Says what went wrong, with a button for what to do about it. */
  async function fail(e: unknown, where: Where = {}) {
    trouble = { said: String(e), at: '' }
    const id = say(String(e), 'bad', where.repo ? undefined : where.account)
    const act = await nextStep(e, where)
    const message = messages.find((m) => m.id === id)
    if (message && act) message.act = closing(id, act)
  }

  const copy = async (text: string, said: string) => {
    await navigator.clipboard.writeText(text)
    play.tap()
    say(said)
  }
  const quote = (text: string) => `'${text.replaceAll("'", "'\\''")}'`
  const reveal = (path: string) => run(() => revealItemInDir(path))

  const getGit = () => run(() => api.getGit().catch(() => openUrl('https://git-scm.com/downloads')))

  /** What to press for an error from the Rust side, by its kind. */
  async function nextStep(e: unknown, { repo, account = accounts.find((a) => a.id === repo?.account), link = repo?.remote ?? '', again }: Where): Promise<Act | undefined> {
    const host = account?.host ?? 'github.com'
    const label = (text: Act['label'], run: Act['run']) => ({ label: text, run })
    switch (kindOf(e)) {
      case 'git':
        return label(t('Get git'), getGit)
      case 'lfs':
        return label(t('Get Git LFS'), () => openUrl('https://git-lfs.com'))
      case 'network':
        return again && label(t('Try again'), again)
      case 'key':
        return account && label(t('Copy the key and open {host}', { host: hostName(host) }), () => run(async () => {
          await copyKey(account)
          await openUrl(keyPage(host, account.runs))
        }))
      case 'user':
        return account && label(t('Edit {label}', { label: account.label }), () => edit(account))
      case 'passphrase':
        return account && label(t('Copy the command'), () => {
          waiting = account.id
          copy(`ssh-add ${mac ? '--apple-use-keychain ' : ''}${quote(account.key)}`, t('Copied. Run it in a terminal, then come back.'))
        })
      case 'stranger':
        return label(t('Open {host}', { host: hostName(host) }), () => run(() => openUrl(proofPage(host))))
      case 'private':
        return label(t('See emails on {host}', { host }), () => run(() => openUrl(emailPage(host))))
      case 'protected':
        return repo?.remote ? label(t('Open {host}', { host: hostName(host) }), () => run(() => openUrl(web(repo.remote!)))) : undefined
      case 'hook':
        return repo && label(t('Copy the command'), () => copy(`git -C ${quote(repo.path)} push`, t('Copied. Run it in a terminal.')))
      case 'wrong':
        return repo && label(t('Show them'), () => (play.tap(), (graphing = { repo, wrong: all.wrong[repo.path]?.fix || 1 })))
      case 'behind':
        return repo && label(t('Pull'), () => row(repo, 'pull'))
      case 'clash':
        return repo && label(t('Resolve it here'), () => row(repo, 'pull', true))
      case 'dirty':
        return repo && again && label(t('Stash and try again'), async () => {
          try {
            await api.act(repo.path, { act: 'stash', message: '' })
            again()
          } catch (e) {
            fail(e, { repo })
          }
        })
      case 'aim': {
        const [, branch, other] = String(e).match(/^\[aim\] (\S+) follows (\S+),/) ?? []
        return repo && branch ? { ...label(t('Push to {name}', { name: other }), () => row(repo, 'push', false, other)), or: label(t('Make {name}', { name: branch }), () => row(repo, 'push', false, branch)) } : undefined
      }
      case 'halfway':
        return repo && label(t('Show it'), () => (play.tap(), (graphing = { repo, tab: 'changes' })))
      case 'ignored':
        return repo && label(t('Show the folder'), () => reveal(repo.path))
      case 'sign':
        if (account?.sign) return label(t('Signature'), () => sign(account!.id))
      // falls through
      case 'check':
        return label(t('Copy what it said'), () => copy(answer(String(e)), t('Copied.')))
      case 'shallow':
        return repo && again && label(t('Get the missing commits'), async () => {
          try {
            await api.unshallow(repo.path)
            again()
          } catch (e) {
            fail(e, { repo })
          }
        })
      case 'host': {
        const other = accounts.filter((a) => a.host === place(link).host)
        return other.length === 1 && again ? label(t('Use {label}', { label: other[0].label }), () => again(other[0].id)) : undefined
      }
      case 'access': {
        const able = again ? await api.able(link, !!repo?.remote).catch(() => []) : []
        const other = accounts.find((a) => able.includes(a.id) && a.id !== account?.id)
        return other && label(t('Use {label}, it can', { label: other.label }), () => again!(other.id))
      }
    }
    // Nobody wrote an answer for this one yet.
    if (/^[\w-]+ failed: /.test(String(e))) return label(t('Report it'), report)
  }

  const report = () => (play.tap(), (reporting = true))
  /** The last error, without what is only theirs. */
  const told = () => {
    const homes = data?.dir.match(/^(\/(Users|home)\/[^/]+|[A-Z]:\\Users\\[^\\]+)/)?.[0]
    const places = repos.map((r) => place(r.remote))
    const hosts = [...accounts.map((a) => a.host), ...places.map((p) => p.host)].filter((host) => !logos[host])
    const own = {
      path: [data?.dir, homes, ...repos.map((r) => r.path), ...accounts.map((a) => a.key)],
      repo: [...repos.map((r) => r.name), ...places.map((p) => p.name)],
      owner: places.map((p) => p.owner),
      account: accounts.flatMap((a) => [a.label, a.name, a.username]),
      host: hosts,
    }
    return [scrub(trouble.said, own), trouble.at].filter(Boolean).join('\n')
  }

  async function run(task: () => Promise<string | void>, about?: Account) {
    hush(about)
    try {
      const text = await task()
      if (text) say(text, '', about)
    } catch (e) {
      fail(e, { account: about })
    }
    await refresh().catch((e) => fail(e))
  }

  /** Asks a host for something, and shows it in the row meanwhile. With `stay` a pull stops where both sides changed the same lines. */
  async function sync(repo: Repo, what: Sync, stay = false, to?: string) {
    if (syncing[repo.path]) return ''
    syncing[repo.path] = what
    if (quiet?.path === repo.path) await quiet.done // or git finds its own lock
    refused.delete(repo.path)
    try {
      if (what === 'fetch') {
        const wrong = Object.values(await api.fetch([repo.path]))
        if (wrong.length) throw wrong[0]
        await refresh().catch(() => {})
        const behind = repos.find((r) => r.path === repo.path)?.behind ?? 0
        return behind ? t('{commits} to pull in {name}.', { commits: commitCount(behind), name: repo.name }) : t('Nothing new in {name}.', { name: repo.name })
      }
      if (what === 'pull') {
        const n = await api.pull(repo.path, stay)
        if (n === null) graphing = { repo, tab: 'changes' }
        return n === null ? t('Both sides changed the same lines. Choose what stays.') : n ? t('Pulled {commits} into {name}.', { commits: commitCount(n), name: repo.name }) : t('{name} has everything already.', { name: repo.name })
      }
      const commits = commitCount(repo.ahead)
      await api.push(repo.path, to)
      return repo.ahead ? t('Pushed {commits} of {name}.', { commits, name: repo.name }) : t('Pushed {name}.', { name: repo.name })
    } finally {
      delete syncing[repo.path]
      await refresh().catch(() => {})
    }
  }

  async function row(repo: Repo, what: Sync, stay = false, to?: string) {
    play.tap()
    hush()
    try {
      const text = await sync(repo, what, stay, to)
      if (!text) return
      say(text)
      play.success()
    } catch (e) {
      fail(e, {
        repo,
        again: async (other) => {
          if (other) await api.assign([repo.path], other)
          row(repo, what, stay, to)
        },
      })
    }
  }
  const push = (repo: Repo) => row(repo, 'push')

  // ---- Fetch by itself, one repo after the other, and only the numbers in the rows say so

  const online = () => repos.filter((r) => r.account && r.remote && !r.problem && !lost.has(r.path))
  let every = $state(localStorage.getItem('every') ?? '') // minutes, or never
  let quiet: { path: string; done: Promise<unknown> } | undefined // what it asks for now
  let fetched = 0 // when it asked them last
  const refused = new Set<string>() // it doesn't knock again where the host said no, until you do

  async function fetchQuietly() {
    if (!every || Date.now() - fetched < +every * 60_000 || fetching || quiet) return
    fetched = Date.now()
    const away = new Set<string>() // hosts that don't answer
    for (const { path, remote } of online()) {
      const host = remote!.split('/')[0]
      if (!every || fetching) break
      if (syncing[path] || refused.has(path) || away.has(host)) continue
      const done = api.fetch([path]).catch((e): Record<string, string> => ({ [path]: String(e) }))
      quiet = { path, done }
      const wrong = (await done)[path]
      if (wrong) kindOf(wrong) === 'network' ? away.add(host) : refused.add(path)
    }
    quiet = undefined
    await refresh().catch(() => {})
  }
  $effect(() => {
    if (!ready) return
    const timer = setInterval(fetchQuietly, 30_000)
    untrack(fetchQuietly)
    return () => clearInterval(timer)
  })

  function fetchEvery(minutes: string) {
    every = minutes
    localStorage.setItem('every', minutes)
    play.flip(!!minutes)
    hush()
    say(minutes ? t('PushAs asks your hosts what is new every {n} minutes, as long as it is open. It never pulls by itself.', { n: minutes }) : t('PushAs only fetches when you press the key.'))
    fetched = 0
    fetchQuietly()
  }

  /** Asks every host at once, and says it in one message. */
  async function fetchAll() {
    const asked = online()
    if (fetching || !asked.length) return
    play.tap()
    hush()
    fetching = true
    await quiet?.done
    fetched = Date.now()
    refused.clear()
    const wrong = await api.fetch(asked.map((r) => r.path)).catch((e): Record<string, string> => ({ [asked[0].path]: String(e) }))
    await refresh().catch(() => {})
    fetching = false
    const failed = asked.filter((r) => wrong[r.path])
    const news = repos.filter((r) => r.behind).length
    if (failed.length) {
      const text = failed.length === 1 ? `${failed[0].name}: ${answer(wrong[failed[0].path])}` : t('{repos} could not be fetched: {names}', { repos: repoCount(failed.length), names: failed.map((r) => r.name).join(', ') })
      return void say(text, 'bad', undefined, await nextStep(wrong[failed[0].path], { repo: failed[0], again: fetchAll }))
    }
    play.success()
    say(news ? t('Fetched {repos}. {n} have something to pull.', { repos: repoCount(asked.length), n: news }) : t('Fetched {repos}. Nothing new.', { repos: repoCount(asked.length) }))
  }

  /** The one key of a row: what the repo needs next. */
  function nextKey(repo: Repo, account?: Account) {
    if (!account || repo.problem || lost.has(repo.path)) return
    const fix = all.wrong[repo.path]?.fix ?? 0
    const going = syncing[repo.path]
    if (!repo.remote) return { icon: 'publish' as const, label: t('Publish repository'), tone: '' as const, count: 0, run: () => (play.tap(), (starting = { path: repo.path })) }
    if (going ? going === 'pull' : repo.behind) return { icon: 'pull' as const, label: t('Pull {commits}', { commits: commitCount(repo.behind) }), tone: 'main' as const, count: repo.behind, run: () => row(repo, 'pull') }
    if (fix && !going) return { icon: 'fix' as const, label: t('Fix {commits}, then push', { commits: commitCount(fix) }), tone: 'alert' as const, count: fix, run: () => (play.tap(), (graphing = { repo, wrong: fix })) }
    if (going ? going === 'push' : repo.ahead) return { icon: 'push' as const, label: t('Push {commits}', { commits: commitCount(repo.ahead) }), tone: 'main' as const, count: repo.ahead, run: () => push(repo) }
    return { icon: 'fetch' as const, label: t('Fetch {name}', { name: repo.name }), tone: 'plain' as const, count: 0, run: () => row(repo, 'fetch') }
  }

  /** The button behind the problem of a repo. */
  function remedy(repo: Repo): Act | undefined {
    const doing = (label: string, task: () => Promise<string | void>): Act => ({ label, run: () => (play.tap(), run(async () => {
      const text = await task()
      if (text) play.success()
      return text
    })) })
    const sure = (question: string, title: string, okLabel: string) => ask(question, { title, okLabel })
    if (repo.remedy === 'ssh')
      return doing(t('Use SSH'), async () => (await api.useSsh(repo.path), t('{name} goes over SSH now.', { name: repo.name })))
    if (repo.remedy === 'own')
      return doing(t('Remove them'), async () => {
        const question = t("Take these lines out of the settings of {name}? Then its account counts.", { name: repo.name })
        if (!(await sure(`${question}\n\n${repo.own.join('\n')}`, t('Settings of this repo'), t('Remove them')))) return
        await api.clearOwn(repo.path)
        return t('{name} uses {label} now.', { name: repo.name, label: label(repo.account!) })
      })
    if (repo.remedy === 'trust')
      return doing(t('Trust this folder'), async () => {
        const question = t('Only do this when you know who made {path}. Programs in a repo can run when git works there.', { path: repo.path })
        if (!(await sure(question, t('Trust this folder'), t('Trust this folder')))) return
        await api.trust(repo.path)
        return t('Git works in {name} now.', { name: repo.name })
      })
    if (repo.remedy !== 'host') return
    const { host } = place(repo.remote)
    const there = accounts.filter((a) => a.host === host)
    if (there.length === 1) return { label: t('Use {label}', { label: there[0].label }), run: () => assign([repo], there[0].id) }
    if (!there.length) return { label: t('Add an account for {host}', { host: hostName(host) }), run: () => newAccount((id) => assign([repo], id), host) }
  }

  // They went to the page of a key, or to a terminal. When they come back, it looks by itself and only says so when it works.
  let waiting = ''
  async function recall() {
    const account = accounts.find((a) => a.id === waiting)
    if (!account || checking.length) return
    checking.push(account.id)
    try {
      const text = await api.checkAccount(account.id)
      waiting = ''
      play.success()
      say(text, '', account)
      refresh().catch(() => {})
    } catch {
      // not yet
    }
    checking = checking.filter((id) => id !== account.id)
  }

  let scene = $state<'in' | 'welcome' | 'leaving' | 'gone'>('in')
  let ready = $state(false)
  const away = $derived(ready && scene === 'welcome') // back on the opening screen, the app waits behind it
  let seeking = $state(false) // it can't start without git
  let skip = () => {}

  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms))

  async function launch() {
    run(async () => {})
    // The name needs about half a second to gather. A click or a key skips it.
    await Promise.race([wait(560), new Promise<void>((done) => (skip = done))])
    while (!data && !messages.length) await wait(16)
    if (data?.gitless) {
      seeking = true
      scene = 'welcome'
      while (data.gitless) await wait(100)
      play.success()
      await wait(1900) // time to see that it is there
    }
    const [old, { version }] = [localStorage.getItem('version'), changes[0]]
    const updated = data && old !== version
    if (updated) localStorage.setItem('version', version) // now, so it is only celebrated once
    if (data && (localStorage.getItem('setup') || (!accounts.length && !repos.length))) {
      localStorage.setItem('setup', 'on') // closed halfway, it goes on from what is there
      step = !accounts.length ? 1 : accounts.some((a) => !linked(a)) ? 2 : !repos.length ? 3 : 4
      scene = 'welcome'
    } else {
      unread = !!updated
      // Only what they had before can be updated, and going back is no reason for a party.
      if (updated && old && old.localeCompare(version, 'en', { numeric: true }) < 0 && writes(old)) {
        scene = 'in'
        unread = await new Promise<boolean>((done) => (partying = { from: old, done }))
        if (!localStorage.getItem('checked')) await wait(480) // its beads fall first, something else comes after them
      }
      if (!data || localStorage.getItem('checked') || !(await review())) await enter()
    }
    seeking = false
  }

  let unread = false // an update brought news
  let partying = $state<{ from: string; left?: boolean; done: (news: boolean) => void }>() // the first start of a new version
  function leaveParty(news: boolean) {
    if (!partying || partying.left) return
    play.press()
    partying.left = true
    if (!news) return partying.done(false)
    reading = true // at once. The app comes behind it when it stands still, as drawing all of that takes a moment
    setTimeout(partying.done, 420, false)
  }
  let reviewing = $state(false) // the opening screen shows what is wrong in all your commits
  const git = $derived(!seeking || reviewing ? '' : data?.gitless ? 'none' : 'here')
  const verdict = $derived(!reviewing ? '' : asking.length ? 'ask' : all.fix + all.pushed ? 'wrong' : 'clean')

  /** Once after the setup, and when they ask for it. False when there is nothing to tell yet. */
  async function review(always = false) {
    const from = scene
    past = await api.past().catch(() => past)
    if (scene !== from || (!always && !all.commits && !asking.length)) return false // they left while it looked
    reviewing = true
    scene = 'welcome'
    return true
  }

  async function reviewed(next = 'all') {
    play.tap()
    localStorage.setItem('checked', 'on')
    filter = ''
    picked = undefined
    view = next
    if (next !== 'all') unread = false // they are on their way to something else
    await enter()
    reviewing = false
  }

  /** Asks about every email again, so a wrong answer isn't forever. */
  const recheck = () =>
    run(async () => {
      play.tap()
      const question = t("Check every commit again? PushAs forgets what you said about emails it didn't know, and asks again.")
      if (Object.keys(others).length && !(await ask(question, { title: t('Check every commit'), okLabel: t('Check again') }))) return
      localStorage.removeItem('checked')
      await api.setEmails({})
      data!.others = {}
      await review(true)
    })

  /** The menu bar of a Mac: what needs a look, and the repos you worked in last. */
  const bar = $derived.by(() => {
    const orange = [240, 120, 50]
    const choose = (repo: Repo) => accounts.map((a) => ({ id: `assign\n${repo.path}\n${a.id}`, text: a.label, color: rgb(a.color), chosen: a.id === repo.account }))
    const lone = repos.filter((r) => !r.account && !r.problem)
    const day = (repo: Repo) => Object.keys(commits[repo.path] ?? {}).sort().at(-1) ?? ''
    const recent = repos.filter((r) => r.account && day(r)).sort((a, b) => day(b).localeCompare(day(a))).slice(0, 3)
    const groups: BarItem[][] = [
      [{ id: 'open', text: `PushAs ${changes[0].version}`, note: t(all.fix || lone.length ? 'Something needs a look' : 'Every repo is in order') }],
      [
        ...(update ? [{ id: 'update', text: t('Update {version} is waiting', { version: update }) }] : []),
        ...(all.fix ? [{ id: 'wrong', text: t('{commits} to fix', { commits: commitCount(all.fix) }), color: orange }] : []),
        ...(lone.length > 3
          ? [{ id: 'none', text: t('{repos} without an account', { repos: repoCount(lone.length) }), color: orange }]
          : lone.map((r) => {
              const text = t('{name} has no account', { name: r.name })
              return { id: '', ...(fit(text) === text ? { text } : { text: fit(r.name), note: t('No account') }), color: orange, items: choose(r) }
            })),
      ],
      recent.map((r) => {
        const account = accounts.find((a) => a.id === r.account)!
        return { id: '', text: fit(r.name), note: fit(account.label, 11), color: rgb(account.color), items: choose(r) }
      }),
      [...(update ? [] : [{ id: 'check', text: `${t('Check for updates')}…` }]), { id: 'quit', text: t('Quit PushAs') }],
    ]
    return groups.filter((g) => g.length).flatMap((g, i) => (i ? [{ id: '' }, ...g] : g))
  })

  const record = $derived(records.find((r) => r.id === music.track)!)
  const disc = $derived(press(record))
  const song = $derived.by((): BarSong => {
    const { name, color } = record
    const { on, order, volume } = music
    return {
      name,
      color: rgb(color),
      on,
      volume,
      loudness: t('Volume'),
      disc,
      keys: [
        { id: 'shuffle', label: t('Shuffle'), icon: 'shuffle', chosen: order === 'shuffle' },
        { id: 'back', label: t('Previous record'), icon: 'backward.end.fill', chosen: false },
        { id: 'play', label: on ? t('Stop the music') : t('Play music'), icon: on ? 'pause.circle.fill' : 'play.circle.fill', chosen: false },
        { id: 'on', label: t('Next record'), icon: 'forward.end.fill', chosen: false },
        { id: 'repeat', label: t('Repeat this record'), icon: order === 'one' ? 'repeat.1' : 'repeat', chosen: order === 'one' },
      ],
    }
  })
  const keys: Record<string, () => void> = {
    shuffle: () => setOrder(music.order === 'shuffle' ? 'on' : 'shuffle'),
    back: () => next(-1),
    play: () => spin(),
    on: () => next(1),
    repeat: () => setOrder(music.order === 'one' ? 'on' : 'one'),
  }

  if (mac) {
    $effect(() => {
      const on = style.bar && past && accounts.length && repos.length
      api.setBar(on ? bar : [], all.fix > 0, song).catch(() => {})
    })
    // Nobody looks at a closed window, so it can't wait for that.
    $effect(() => {
      if (!style.bar) return
      const timer = setInterval(() => refresh().catch(() => {}), 300_000)
      return () => clearInterval(timer)
    })
    listen<string>('bar', ({ payload }) => {
      const [what, path, id] = payload.split('\n')
      const repo = repos.find((r) => r.path === path)
      if (what === 'look') refresh().catch(() => {}), prepare()
      else if (what === 'music') keys[path]()
      else if (what === 'volume') +path !== music.volume && setMusicVolume(+path)
      else if (what === 'update') install()
      else if (what === 'check') (reading = true), checks++
      else if (what === 'assign') repo && repo.account !== id && assign([repo], id)
      else if (what !== 'open') visit(what)
    })
  }

  /** From the opening screen too, but not halfway the setup. */
  function visit(next: string) {
    if (reviewing) return reviewed(next)
    if (!ready) return
    filter = ''
    picked = undefined
    show(next)
    if (scene === 'welcome') enter()
  }

  /** Under Wrong account it goes straight to those commits. */
  function openGraph(repo: Repo) {
    play.tap()
    const { fix, pushed } = (view === 'wrong' && all.wrong[repo.path]) || { fix: 0, pushed: 0 }
    graphing = { repo, tab: 'history', wrong: fix + pushed }
  }

  function pickTag(name: string) {
    play.lamp(tag !== name)
    picked = tag === name ? undefined : name
    turn()
  }
  let saving = 0
  let behind = false // something was read meanwhile, and may have the old ones
  async function setTags(next: Record<string, string[]>, paint: Record<string, string> = {}) {
    if (!Object.keys({ ...next, ...paint }).length) return
    behind ||= settled !== latest
    const mine = (settled = ++latest)
    for (const repo of data!.repos) if (next[repo.path]) repo.tags = next[repo.path]
    data!.tag_colors = Object.fromEntries(Object.entries({ ...data!.tag_colors, ...paint }).filter(([, color]) => color)) // without a color it is gone
    saving++
    try {
      await api.setTags(next, paint)
    } catch (e) {
      behind = true
      fail(e)
    }
    // Else the screen has it all. To read every repo again takes a while.
    if (--saving || !(behind || latest !== mine)) return
    behind = false
    refresh().catch(() => {})
  }
  /** A tag gets this name, color and these repos. The list shows them right away. */
  function setGroup(old: string, name: string, color: string, paths: string[]) {
    play.success()
    const here = tag === old || (!old && paths.length > 0)
    if (old) lineUp(names.includes(name) ? names.filter((it) => it !== old || it === name) : names.map((it) => (it === old ? name : it)))
    else if (!names.includes(name)) lineUp([name, ...names])
    setTags(group(repos, old, name, paths), { ...(old && { [old]: '' }), [name]: color })
    if (here) picked = name
    turn()
  }
  function dropTag(name: string) {
    const color = colors[name]
    const before = Object.fromEntries(repos.filter((r) => r.tags.includes(name)).map((r) => [r.path, r.tags]))
    play.tap()
    setTags(group(repos, name, name, []), { [name]: '' })
    say(t('Removed the tag {name} from {repos}.', { name, repos: repoCount(Object.keys(before).length) }), '', undefined, { label: t('Undo'), run: () => setTags(before, { [name]: color }) })
    turn()
  }
  const openTags = (repo: Repo) => (play.tap(), (tagging = repo.path))
  const openTag = (name = '') => (play.tap(), (grouping = { name }))
  const openAll = (name = '') => (play.tap(), (sorting = { name }))
  function lineUp(next: string[]) {
    tagLine = next
    localStorage.setItem('tags', JSON.stringify(next))
  }
  /** It comes first, where you see it, and waits for a repo. */
  function newTag(name: string, color: string) {
    lineUp([name, ...names])
    setTags({}, { [name]: color })
  }
  let aim = $state.raw<{ name: string; path?: string }>() // the tag in your hand, and the repo it would go on
  let landing: (() => void) | undefined // when it lies there
  function aimTag(name: string, at?: { x: number; y: number }) {
    if (!at) {
      landing?.()
      landing = aim = undefined
      return
    }
    const box = scroller()
    const { top, bottom } = box.getBoundingClientRect()
    if (at.y > bottom - 40 && at.y < bottom + 60) box.scrollTop += (at.y - bottom + 40) / 6
    else if (at.y > top && at.y < top + 30) box.scrollTop -= (top + 30 - at.y) / 6
    const path = document.elementFromPoint(at.x, at.y)?.closest<HTMLElement>('.item')?.dataset.path
    const repo = path && !lost.has(path) ? repos.find((r) => r.path === path) : undefined
    const next = path === pulled?.path ? path : repo && !repo.tags.includes(name) ? path : undefined
    if (aim?.name === name && aim.path === next) return
    if (next) play.tick(4)
    aim = { name, path: next }
  }
  function dropOn() {
    if (!aim?.path) return
    const { name, path } = aim
    const from = pulled && repos.find((r) => r.path === pulled!.path)
    if (path !== from?.path) landing = () => (play.lamp(true), setTags({ ...(from && { [from.path]: without(from, name) }), [path]: plus(repos.find((r) => r.path === path)!.tags, name) }))
    return () => list!.querySelector<HTMLElement>('.taking .hollow')
  }
  const without = (repo: Repo, name: string) => repo.tags.filter((tag) => tag !== name)
  /** The others on that repo close up. */
  async function takeOff(repo: Repo, name: string) {
    play.lamp(false)
    const lamps = () => [...(list?.querySelector(`[data-path="${CSS.escape(repo.path)}"]`)?.querySelectorAll<HTMLElement>('.marks .sticker') ?? [])]
    const was = new Map(lamps().map((lamp) => [lamp, lamp.getBoundingClientRect()]))
    setTags({ [repo.path]: without(repo, name) })
    await tick()
    if (prefersReducedMotion.current) return
    for (const lamp of lamps()) {
      const from = was.get(lamp)
      const to = lamp.getBoundingClientRect()
      if (!from) lamp.animate({ opacity: [0, 1] }, 200)
      else if (from.left !== to.left || from.top !== to.top) lamp.animate({ transform: [`translate(${from.left - to.left}px, ${from.top - to.top}px)`, 'none'] }, { duration: 200, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' })
    }
  }
  let pulled = $state.raw<{ name: string; path: string }>() // the tag in your hand is from this repo
  /** Take a tag from its repo: to another one, or away. */
  function pull(event: PointerEvent, repo: Repo, name: string) {
    let place: ReturnType<typeof dropOn>
    carry(event, event.currentTarget as HTMLElement, {
      lift: () => (pulled = { name, path: repo.path }),
      move: (x, y) => aimTag(name, { x, y }),
      drop(put) {
        if (!put) aim = pulled
        place = dropOn()
        if (place) return
        pulled = aim = undefined
        takeOff(repo, name)
        return false
      },
      place: () => place!(),
      end() {
        aimTag(name)
        pulled = undefined
      },
    })
  }

  let held = $state.raw<{ name: string; repo?: Repo }>() // the tag that was right-clicked, and where
  let tagSpot = $state<HTMLElement>() // its menu
  const tagChoices = ({ name, repo }: { name: string; repo?: Repo }): Choice[] => [
    ...(repo ? [{ icon: 'close' as const, label: t('Take off this repo'), run: () => takeOff(repo, name) }] : []),
    { icon: 'rename', label: t('Name and color'), run: () => openAll(name) },
    { icon: 'list', label: t('Choose repos'), run: () => openTag(name) },
    { icon: 'trash', label: t('Remove tag'), bad: true, run: () => dropTag(name) },
  ]
  async function menuTag(event: MouseEvent, name: string, repo?: Repo) {
    event.preventDefault()
    event.stopPropagation()
    if (!name) return
    held = { name, repo }
    await tick()
    openAt(event, tagSpot)
  }

  let aimed = $state.raw<Repo>() // the row that was right-clicked
  let spot = $state<HTMLElement>() // its menu
  const openRepo = (repo: Repo) => (play.tap(), (graphing = { repo }))
  /** All of a row opens its repo, except its buttons, and text you selected. */
  function pressRow({ target }: MouseEvent, repo: Repo) {
    if (!lost.has(repo.path) && !(target as Element).closest('button, .tag') && !getSelection()?.toString()) openRepo(repo)
  }
  async function menuRow(event: MouseEvent, repo: Repo) {
    event.preventDefault()
    if (lost.has(repo.path) || (event.target as Element).closest('.tag')) return
    aimed = repo
    await tick()
    openAt(event, spot)
  }
  async function editRepo(repo: Repo) {
    try {
      await api.edit(repo.path)
    } catch (e) {
      if (kindOf(e) === 'editor') equipping = { why: answer(String(e)), again: () => editRepo(repo) }
      else fail(e, { repo, again: () => editRepo(repo) })
    }
  }
  const terminal = (repo: Repo): Promise<void> => api.terminal(repo.path).catch((e) => fail(e, { repo, again: () => terminal(repo) }))
  const rowChoices = (repo: Repo): Choice[] => [
    { icon: 'compare', label: t('Changes'), run: () => (graphing = { repo, tab: 'changes' }) },
    { icon: 'history', label: t('History'), run: () => (graphing = { repo, tab: 'history' }) },
    { icon: 'tag', label: t('Tags'), run: () => openTags(repo) },
    { icon: 'edit', gap: true, label: t('Open in your editor'), run: () => editRepo(repo) },
    { icon: 'terminal', label: t('Open in the terminal'), run: () => terminal(repo) },
    { icon: 'folder', label: t('Show the folder'), run: () => reveal(repo.path) },
  ]

  let answered = 0
  function claim(email: string, mine: boolean) {
    if (performance.now() - answered < 500) return // a double click would answer the next one too
    answered = performance.now()
    play.tap()
    run(async () => {
      data!.others[email] = mine // show it now
      await api.setEmails({ ...data!.others })
    })
  }

  let step = $state(0) // of the setup: 1 account, 2 connect, 3 folder, 4 choose accounts. 0 when it isn't running
  let joining = $state('') // the account it connects, else the first that isn't connected
  const joined = $derived(accounts.find((a) => a.id === joining) ?? accounts.find((a) => !linked(a)) ?? accounts[0])
  const examples = [
    { text: 'WORK', color: '#3d6df2' },
    { text: 'HOME', color: '#1fa37a' },
    { text: 'YOU', color: '#d9478f' },
    { text: 'CLIENT', color: '#8f5bea' },
  ]
  const words = $derived.by(() => {
    if (git) return [{ text: 'GIT', color: git === 'here' ? '#1fa37a' : '#e2621f' }]
    if (verdict === 'ask') return [{ text: 'YOU', color: '#d9478f' }]
    if (verdict === 'wrong') return [{ text: `${all.fix + all.pushed}`, color: '#e2621f' }]
    if (verdict === 'clean') return [{ text: 'GOOD', color: '#1fa37a' }]
    if (step === 3) return [{ text: 'REPOS', color: '#3d6df2' }]
    const named = !step ? [] : step === 2 && joined ? [joined] : accounts
    return named.length ? named.map((a) => ({ text: short(a.label), color: a.color })) : examples
  })

  function forward() {
    play.tap()
    messages = []
    if (step === 4 || !accounts.length || (step === 3 && !repos.length)) return finish()
    step = step === 2 && repos.length ? 4 : step + 1
  }

  function back() {
    play.tap()
    messages = []
    step--
  }

  async function finish() {
    localStorage.removeItem('setup')
    view = 'all'
    if (localStorage.getItem('checked') || !(await review())) await enter()
    step = 0
  }

  /** The opening dots drop while the app comes in behind them. */
  async function enter() {
    scene = 'leaving'
    await wait(60)
    ready = true
    await wait(440)
    scene = 'gone'
    if (unread && !document.querySelector('dialog[open]')) reading = true
    unread = false
  }

  launch()

  /** Shows the repo somebody asked for in a terminal, with `pushas .`. */
  async function called() {
    const path = await api.visit()
    if (!path) return
    while (scene !== 'gone') {
      if (ready && scene === 'welcome' && !reviewing) enter()
      await wait(100)
    }
    const at = () => repos.filter((r) => path === r.path || path.startsWith(r.path + (r.path.includes('\\') ? '\\' : '/'))).sort((a, b) => b.path.length - a.path.length)[0]
    if (!at()) await run(() => take([path]))
    const repo = at()
    if (!repo) return
    play.tap()
    graphing = { repo }
  }
  called().catch(() => {})
  $effect(() => {
    const off = listen('visit', () => called().catch(() => {}))
    return () => void off.then((stop) => stop())
  })
  const findUpdate = async () => (update = (await api.findUpdate()) ?? '')
  const lookUp = () => findUpdate().catch(() => {}) // without a connection it just asks again next time
  lookUp()
  $effect(() => {
    const timer = setInterval(lookUp, 3600_000)
    return () => clearInterval(timer)
  })

  async function install() {
    play.tap()
    updating = true
    try {
      await api.installUpdate()
    } catch (e) {
      later = true
      say(String(e), 'bad')
    }
    updating = false
  }

  function home() {
    if (scene !== 'gone') return
    play.tap()
    messages = []
    scene = 'welcome'
  }

  const label = (id: string) => accounts.find((a) => a.id === id)?.label ?? ''

  const assign = (targets: Repo[], id: string | null) =>
    run(async () => {
      if (targets.length > 1 && id) {
        const question = t('Use {label} for {repos}? To change that later, you choose for each repo again.', { label: label(id), repos: repoCount(targets.length) })
        if (!(await ask(question, { title: t('Assign account'), okLabel: t('Assign') }))) return
      }
      play.assign(accounts.findIndex((a) => a.id === id))
      const paths = targets.map((r) => r.path)
      for (const repo of targets) repo.account = id ?? repo.folder // show it now, git catches up
      await api.assign(paths, id)
    })

  const addFolder = () =>
    run(async () => {
      const path = await open({ directory: true, title: t('Choose a project, or a folder that holds projects') })
      if (path) return await take([path])
    })

  /** One repo is added, a project without git gets the window to start it, and from all else you choose. */
  async function take(paths: string[]) {
    scanning = true
    try {
      const place = await api.browse(paths)
      const { entries, inside } = place
      const name = (path: string) => path.split(/[\\/]/).pop() ?? path
      if (inside) {
        if (repos.some((r) => r.path === inside)) return t('That folder is part of {name}, which is in the list.', { name: name(inside) })
        await add([inside])
        return t('That folder is part of {name}, so PushAs added that.', { name: name(inside) })
      }
      const found = entries.flatMap((e) => e.repos.map((r) => r.path))
      const own = entries.find((e) => e.path === place.path)
      if (own && !found.length) return t('{name} is in the list already.', { name: own.name })
      if (own && found.length === 1) return await add(found)
      if (!found.length && place.project && place.start && !entries.some((e) => e.listed)) return await startGit(place.path, place)
      choosing = place
    } finally {
      scanning = false
    }
  }

  const clone = () => {
    if (!accounts.length) return newAccount(() => (cloning = true))
    play.tap()
    messages = []
    cloning = true
  }

  /** The folder most repos of an account are in, else of all of them. */
  function near(id?: string) {
    const parents = (list: Repo[]) => list.map((r) => r.path.replace(/[\\/][^\\/]*$/, ''))
    const mine = parents(repos.filter((r) => r.account === id))
    const from = mine.length ? mine : parents(repos)
    return from.toSorted((a, b) => from.filter((p) => p === b).length - from.filter((p) => p === a).length)[0] ?? ''
  }

  // Folders dropped from the Finder. A window that is open keeps what you do there.
  $effect(() => {
    const free = () => !document.querySelector('dialog[open]') && (scene === 'gone' || step === 3)
    const stop = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === 'leave') hovering = false
      else if (payload.type === 'drop') {
        if (hovering) run(() => take(payload.paths))
        hovering = false
      } else hovering = free()
    })
    return () => stop.then((off) => off(), () => {})
  })

  async function add(paths: string[]) {
    choosing = undefined
    const back = await api.addRepos(paths)
    play.success()
    if (step) {
      data = await api.load()
      step = 4
    }
    const added = t('Added {repos}.', { repos: repoCount(paths.length) })
    if (!back.length) return added
    const ids = new Set(back.map(([, id]) => id))
    const labels = accounts.filter((a) => ids.has(a.id)).map((a) => a.label).join(', ')
    say(`${added} ${back.length === 1 ? t('{name} uses {label} again, as before.', { name: back[0][0].split(/[\\/]/).pop()!, label: labels }) : t('{repos} have the account again they had before: {labels}.', { repos: repoCount(back.length), labels })}`, '', undefined, {
      label: t('Undo'),
      run: () => run(async () => (await api.assign(back.map(([path]) => path), null), t('Choose their account yourself.'))),
    })
  }

  /** `from` is the folder window to go back to, `there` a repo to connect it to with that account. */
  async function startGit(path: string, from?: Place, there?: string, account?: string) {
    if (!accounts.length) return newAccount((id) => run(() => startGit(path, from, there, id)))
    const fresh = await api.look(path)
    starting = { path, fresh: { ...fresh, account: account ?? fresh.account }, from, there }
    choosing = undefined
  }

  async function started() {
    await refresh()
    if (step) step = 4
  }

  /** Lists a repo's submodules, with the account the repo has. */
  const addInside = (repo: Repo) =>
    run(async () => {
      const { inside, account } = repo
      await api.addRepos(inside)
      if (account) await api.assign(inside, account)
      play.success()
      const added = repoCount(inside.length)
      return account ? t('Added {repos} with {label}.', { repos: added, label: label(account) }) : t('Added {repos}.', { repos: added })
    })

  /** Shows another folder of a repo, or a repo inside it, in the window that is open. */
  async function enterRepo(path: string, account: string | null) {
    try {
      if (!repos.some((r) => r.path === path)) {
        await api.addRepos([path])
        if (account) await api.assign([path], account)
        await refresh()
      }
      const repo = repos.find((r) => r.path === path)
      if (repo) graphing = { repo }
    } catch (e) {
      fail(e)
    }
  }

  /** Of a repo that is gone there is only the row to remove. */
  function removeRepo(repo: Repo) {
    play.tap()
    if (lost.has(repo.path)) run(() => api.removeRepo(repo.path))
    else removing = repo
  }

  const deleteAccount = (account: Account) =>
    run(async () => {
      const used = repos.filter((r) => r.account === account.id).length
      const question = used
        ? t('Delete {label}? {repos} will have no account. The SSH key file stays on this computer.', { label: account.label, repos: repoCount(used) })
        : t('Delete {label}? The SSH key file stays on this computer.', { label: account.label })
      if (!(await ask(question, { title: t('Delete account'), kind: 'warning', okLabel: t('Delete') }))) return
      await api.deleteAccount(account.id)
      view = 'all'
    })

  const check = async (account: Account) => {
    await run(async () => {
      play.tap()
      checking.push(account.id)
      try {
        const answer = await api.checkAccount(account.id)
        play.success()
        return answer
      } finally {
        checking = checking.filter((id) => id !== account.id)
      }
    }, account)
    // Opens the card that asks about the email.
    const now = accounts.find((a) => a.id === account.id)
    if (now?.username && (now.unsure || now.twin)) view = now.id
  }

  const copyKey = (account: Account) =>
    run(async () => {
      await navigator.clipboard.writeText(account.public_key!)
      play.tap()
      waiting = account.id
      return t('Copied the public key.')
    })

  const openPage = (account: Account, page?: string) => {
    if (!page) waiting = account.id
    run(() => openUrl(page ?? keyPage(account.host, account.runs)))
  }

  const confirm = (account: Account) =>
    run(async () => {
      await api.confirmEmail(account.id)
      play.success()
    })

  const news = () => (play.tap(), (reading = true))

  function show(next: string) {
    const folder = (name: string) => accounts.some((a) => a.id === name)
    if (folder(next) || folder(view)) play.folder(folder(next))
    else play.tap()
    if (next === 'all' && view === 'all') picked = undefined // all of them
    view = next
    turn()
    messages = []
  }

  function sign(id: string) {
    play.tap()
    signing = id
    messages = []
  }

  /** The account whose key git signs the commits of a repo with, when that isn't its own. */
  const foreign = (repo: Repo) => {
    const own = accounts.find((a) => a.id === repo.account)
    const signer = accounts.find((a) => a.id === repo.signer)
    return own && signer && !shares(own, signer) ? signer : undefined
  }

  let shelf = $state<HTMLElement>()
  const order = sorter(async (from, to) => {
    const next = [...accounts]
    next.splice(to, 0, ...next.splice(from, 1))
    // One that moves in the page would come in once more.
    shelf!.querySelectorAll<HTMLElement>('article, .more > *').forEach((e) => (e.style.animation = 'none'))
    latest++ // what is being read still has the old order
    data!.accounts = next
    try {
      await api.sortAccounts(next.map((a) => a.id))
    } catch (e) {
      fail(e)
    }
    refresh()
  })

  function edit(account: Account) {
    play.tap()
    editing = account
    messages = []
  }

  const remoteHosts = () => repos.flatMap((r) => r.remote?.match(/^[a-z0-9.-]+\.[a-z]+(?=\/)/i)?.[0] ?? [])

  let then: ((id: string) => void) | undefined // what they were doing when it turned out an account was missing
  const newAccount = (next?: (id: string) => void, host = 'github.com') => {
    then = next
    edit({
      id: '',
      label: '',
      color: paint(hues.find((h) => !accounts.some((a) => read(a.color).hue === h)) ?? hues[0], 6),
      name: data!.default_name,
      // The global email belongs to the first account, a second one needs its own.
      email: accounts.length ? '' : data!.default_email,
      host,
      key: data!.keys.find((key) => !accounts.some((a) => a.key === key)) ?? '',
    })
  }

  async function saved(id: string) {
    const signs = !!editing?.sign
    editing = undefined
    play.success()
    await run(async () => {
      if (!step) {
        // Without this no commit would work anymore.
        const now = signs && (await api.load()).accounts.find((a) => a.id === id)
        return now && !now.sign ? t("The new key can't sign, so commits of {label} have no signature now.", { label: now.label }) : undefined
      }
      data = await api.load()
      joining = id
      step = 2
    })
    const next = then
    then = undefined
    if (next) next(id)
    else view = id
  }

  /** The dark around a dialog covers the strip that moves the window, so it does that itself. */
  function drag({ target, button, clientX: x, clientY: y }: PointerEvent) {
    if (button || !(target instanceof HTMLDialogElement)) return
    const box = target.getBoundingClientRect()
    if (x < box.left || x > box.right || y < box.top || y > box.bottom) getCurrentWindow().startDragging().catch(() => {})
  }

  /** Every key sounds when it goes in. The ones that stay in and the chart have a sound of their own. */
  function onpointerdown(event: PointerEvent) {
    document.documentElement.dataset.mouse = ''
    skip()
    unlock()
    drag(event)
    // A button in the corner is answered in the corner.
    pressed = (event.target as Element).closest('.toasts > :not(.here)') ? undefined : { when: performance.now(), at: new DOMRect(event.clientX, event.clientY) }
    elsewhere(event)
    if (!event.button && (event.target as Element).closest('button:enabled:not([role=switch], [aria-pressed], .days, .tick), .opens')) play.press()
  }

  // A repo you open gets a tab, and keeps it until you close that.
  $effect(() => {
    const path = graphing?.repo.path
    if (path && !tabs.includes(path)) keep([...tabs, path])
  })
  function keep(next: string[]) {
    tabs = next
    localStorage.setItem('tabs', JSON.stringify(next))
  }
  /** Closes a tab. The one beside it comes to the front, and after the last one the list of all repos. */
  function shutTab(repo: Repo, open: Repo[]) {
    if (graphing?.repo.path === repo.path) {
      const at = open.findIndex((r) => r.path === repo.path)
      const next = open[at + 1] ?? open[at - 1]
      graphing = next && { repo: next }
    }
    keep(tabs.filter((path) => path !== repo.path))
  }

  function sortTabs(open: Repo[], from: number, to: number) {
    const next = open.map((r) => r.path)
    next.splice(to, 0, ...next.splice(from, 1))
    keep([...next, ...tabs.filter((path) => !next.includes(path))]) // also of those that aren't in the list right now
  }

  function find() {
    const app = (icon: Way['icon'], label: string, run: () => void): Way => ({ icon, label, run, kind: 'PushAs' })
    const to = (next: string, name?: string) => () => ((graphing = undefined), (filter = ''), show(next), (picked = name))
    finding = [
      ...(rooms[graphing?.repo.path ?? '']?.ways() ?? []),
      ...repos.filter((r) => !lost.has(r.path) && r.path !== graphing?.repo.path).map((repo) => ({ icon: 'folder' as const, label: repo.name, kind: label(repo.account ?? '') || t('Repo'), color: accounts.find((a) => a.id === repo.account)?.color ?? 'var(--ring)', also: repo.tags.join(' '), run: () => (graphing = { repo }) })),
      ...names.map((name) => ({ icon: 'tag' as const, label: name, kind: t('Tag'), run: to('all', name) })),
      ...(repos.some((r) => r.account && r.remote) ? [app('fetch', t('Fetch all'), fetchAll)] : []),
      app('folder', t('Add folder'), addFolder),
      app('pull', t('Clone a repo'), clone),
      app('person', t('Add account'), () => newAccount()),
      ...accounts.map((a) => ({ icon: 'rename' as const, label: t('Edit {name}', { name: a.label }), kind: t('Account'), run: () => edit(a) })),
      ...accounts.map((a) => ({ icon: 'list' as const, label: t('Repos of {name}', { name: a.label }), kind: t('Account'), run: to(a.id) })),
      ...(repos.length ? [app('list', t('All repos'), to('all'))] : []),
      ...(missing ? [app('list', t('Repos without an account'), to('none'))] : []),
      ...(accounts.length ? [app('auto', t('Automatic accounts'), () => (automating = true))] : []),
      ...(repos.length ? [app('tag', t('Tag repos'), () => openTag()), app('tag', t('Your tags'), () => openAll(tag))] : []),
      app('look', t('Appearance'), () => (styling = true)),
      ...(repos.length ? [app('storage', t('Storage per project'), () => (measuring = true)), app('edit', t('Editor'), () => (equipping = {}))] : []),
      app('terminal', t('PushAs in the terminal'), () => (typing = true)),
      app('move', t('Accounts on another computer'), () => (moving = true)),
      app('music', t('Music'), () => (listening = true)),
      app('keys', t('Keyboard shortcuts'), () => (keying = true)),
      app('report', t('Report a problem'), report),
      app('help', t('How it works'), () => (helping = true)),
      app('news', t("What's new"), () => (reading = true)),
    ]
  }

  /** Something in the app itself broke. */
  const broke = (error: unknown, at = '') => (trouble = { said: String(error), at })

  function onkey(event: KeyboardEvent) {
    if (event.key === 'Escape' && messages.some((m) => m.at)) return event.preventDefault(), event.stopPropagation(), settle() // not the window behind it
    if (event.target instanceof Element) pressed = { when: performance.now(), at: event.target }
  }

  function onkeydown(event: KeyboardEvent) {
    if (!/^(Meta|Shift|Control|Alt)$/.test(event.key)) delete document.documentElement.dataset.mouse // a picture of the screen starts with these
    skip()
    if (away && event.key === 'Escape') reviewing ? reviewed() : enter()
    if (event.key === 'Escape') leaveParty(false)
    if (!(event.metaKey || event.ctrlKey) || away) return
    const open = document.querySelectorAll('dialog[open]:not([data-leaving])').length
    if (letter(event) === 'f' && !open) {
      event.preventDefault()
      filterBox?.focus()
    }
    if ((event.key === '/' || event.code === 'Slash') && open <= (graphing ? 1 : 0) + +keying) {
      event.preventDefault()
      keying = !keying
      play.tap()
    }
    if (letter(event) === 'k') {
      event.preventDefault()
      if (finding) finding = undefined
      else if (open === (graphing ? 1 : 0)) find()
    }
  }
</script>

<!-- Repos can change in a terminal while PushAs is in the background. -->
<svelte:window onerror={(e) => e instanceof ErrorEvent && !/ResizeObserver/.test(e.message) && broke(e.message, `${e.filename.split('/').at(-1)}:${e.lineno}:${e.colno}`)} onunhandledrejection={(e) => broke(e.reason)} {onkeydown} {onpointerdown} onwheel={elsewhere} onkeydowncapture={onkey} onfocus={() => ((traced = ''), refresh().catch(() => {}), recall())} />

{#if partying && scene !== 'gone' && scene !== 'welcome'}
  <Party from={partying.from} leaving={!!partying.left} onstart={() => leaveParty(false)} onnews={() => leaveParty(true)} />
{:else if scene !== 'gone'}
  <Opening {scene} first={git ? { none: 'GET', here: 'GOT' }[git] : { '': step === 3 ? 'YOUR' : 'PUSH AS', ask: 'IS THIS', wrong: 'FOUND', clean: 'ALL' }[verdict]} {words} room={step === 4 ? 440 : step > 1 || (step && accounts.length) ? 270 : 230} joined={git === 'here' || (step === 2 && !!joined?.username)}>
    {#snippet children(top)}
      <Guide
        {top}
        {git}
        ongit={() => (play.tap(), getGit())}
        {step}
        again={ready}
        {missing}
        {verdict}
        {all}
        stranger={asking[0]}
        onclaim={claim}
        onreviewed={reviewed}
        onrecheck={recheck}
        fine={!!past && repos.length > 0 && !repos.some((r) => r.problem)}
        onshow={visit}
        {accounts}
        {repos}
        account={joined}
        checking={checking.length > 0}
        {scanning}
        onstart={ready ? () => (play.tap(), enter()) : () => newAccount()}
        onadd={() => newAccount()}
        onedit={edit}
        oncopy={copyKey}
        onopen={openPage}
        oncheck={check}
        onmusic={() => (play.tap(), (listening = true))}
        onconfirm={confirm}
        onfolder={addFolder}
        onclone={clone}
        onassign={assign}
        onback={back}
        onnext={forward}
        {styling}
        onappearance={() => (play.tap(), (styling = true))}
      />
    {/snippet}
  </Opening>
{/if}

<div class={['shell', { away }]} inert={away}>
  <div class="strip" data-tauri-drag-region>
    {#if ready && update && later && !updating}
      <button class="version waiting" title={t('Update')} onclick={install} transition:fade={{ duration: 200 }}><span>{t('Update {version} is waiting', { version: update })}</span></button>
    {/if}
    {#if ready}
      <button class="version plate" title={t("What's new")} aria-label="PushAs {changes[0].version}" onclick={news}>
        <span class="name">{#each 'PUSHAS' as sign, i (i)}<Letter label={sign} color={i < 4 ? 'var(--ink)' : 'var(--lamp)'} size={13} />{/each}</span>
        <span class="screen">{#each changes[0].version as sign, i (i)}<Letter label={sign} color="var(--lamp)" size={14} />{/each}</span>
      </button>
    {/if}
  </div>

  {#if data && ready}
    <main>
      <header>
        {#if repos.length}
          <span class="many screen" role="img" aria-label={repoCount(shown.length)}>{#each String(shown.length).padStart(2, '0') as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={14} />{/each}</span>
        {/if}
        <h1><Title text={title} color={shownAccount?.color ?? 'var(--ink)'} /></h1>
        {#if astray}<button class="pill" onclick={() => (play.tap(), (missed = true))}>{astray === 1 ? t("1 thing is gone") : t('{n} things are gone', { n: astray })}</button>{/if}
        {#if view === 'wrong'}
          <span class="tally">{commitCount(all.fix + all.pushed)}{#if all.fix}<span class="fixes">, {t('{n} can be fixed', { n: all.fix.toLocaleString('en') })}</span>{/if}</span>
          <Recheck onrecheck={recheck} />
        {:else if missing && view !== 'none'}
          <button class="pill appears" onclick={() => show('none')}>{t('{n} without an account', { n: missing })}</button>
        {/if}
        {#if accounts.length && unassigned.length > 1}
          <Picker
            options={accounts.map((a) => ({ value: a.id, label: a.label }))}
            value=""
            label={t('Assign the {n} listed repos that have no account', { n: unassigned.length })}
            class="button choice appears"
            onpick={(id) => assign(unassigned, id)}
          >
            {#snippet mark(option)}<i class="spot" style:background={accounts.find((a) => a.id === option.value)?.color}></i>{/snippet}
            {t('Assign all {n} to', { n: unassigned.length })}
          </Picker>
        {/if}
        {#if repos.some((r) => r.account && r.remote)}
          <span class="fetches duo">
            <Key icon="fetch" label={t('Fetch all')} on={fetching} onclick={fetchAll} />
            <Picker options={[{ value: '', label: t('Only when I press it') }, ...['5', '15', '60'].map((n) => ({ value: n, label: t('Every {n} minutes', { n }) }))]} value={every} label={t('Fetch by itself')} wide={230} onpick={fetchEvery}>
              {#snippet mark(option)}<Stroke name={option.value ? 'history' : 'less'} size={18} />{/snippet}
              <span class={['how', { lit: every }]} title={t('Fetch by itself')}><svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M2.5 4L5 6.5 7.5 4" /></svg></span>
            </Picker>
          </span>
        {/if}
        {#if repos.length}
          <div class="switch">
            <Segments
              label={t('Layout')}
              options={[
                { value: 'rows', name: t('Rows'), icon: 'M2.5 4h11M2.5 8h11M2.5 12h11' },
                { value: 'cards', name: t('Cards'), icon: 'M2.5 2.5h4v4h-4zM9.5 2.5h4v4h-4zM2.5 9.5h4v4h-4zM9.5 9.5h4v4h-4z' },
                { value: 'owners', name: t('By owner'), icon: 'M2.5 3h5M5 6.5h8.5M2.5 10h5M5 13.5h8.5' },
              ]}
              value={layout}
              onpick={arrange}
            />
          </div>
        {/if}
        <input
          class="field"
          type="search"
          placeholder={t('Filter repos')}
          aria-label={t('Filter repos')}
          bind:value={() => filter, (words) => ((filter = words), turn())}
          bind:this={filterBox}
        />
        {#if repos.length > 1}
          <Picker
            class="sorts"
            options={[{ value: 'mine', label: t('My order'), note: t('Drag them') }, { value: 'name', label: t('Name') }, { value: 'latest', label: t('Last commit') }, ...(names.length ? [{ value: 'tag', label: t('Tag') }] : [])]}
            value={sort}
            label={t('Sort repos')}
            onpick={(by) => sortRepos(by as Order)}
          >
            {#snippet mark(option)}<Stroke name={({ mine: 'grip', name: 'list', latest: 'history', tag: 'tag' } as const)[option.value as Order]} size={18} />{/snippet}
            <span class="sorting" title={t('Sort repos')}><Stroke name="sort" size={20} /></span>
          </Picker>
        {/if}
      </header>

      {#if names.length}
        <div class="shelves" transition:room>
          <Shelf {tags} {colors} picked={tag} onpick={pickTag} onmenu={(e, name) => menuTag(e, name)} onsort={lineUp} onnew={() => openAll()} onedit={() => openAll(tag || names[0])} onover={aimTag} ondrop={dropOn} />
          <span class="over" bind:this={tagSpot}>{#if held}<Menu choices={tagChoices(held)} label={held.name} unseen />{/if}</span>
        </div>
      {/if}

      <div class="cards">
        <section class="list" aria-label={t('Repos')} bind:this={list}>
          <ul class={[`as-${layout}`, { moving: lane.moving }]} hidden={!shown.length}>
            {#each listed as repo, n (repo.path)}
              {const at = $derived(place(repo.remote))}
              {const account = $derived(accounts.find((a) => a.id === repo.account))}
              {const todo = $derived(nextKey(repo, account))}
              {#if layout === 'owners' && n < shown.length && (!n || at.owner !== place(listed[n - 1].remote).owner)}
                <li class="owner">
                  {const logo = $derived(logoOf(at.host, accounts))}
                  {#if logo}<svg viewBox="0 0 24 24" width="16" height="16" role="img" aria-label={at.host}><path d={logo.path} /></svg>{/if}
                  <h2>{at.owner || t('No remote yet')}</h2>
                  <span>{repoCount(shown.filter((r) => place(r.remote).owner === at.owner).length)}</span>
                </li>
              {/if}
              <!-- The name is the button of the row, for the keyboard. -->
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
              <li class={['item', lane.card(nth.get(repo.path) ?? -1), { opens: !lost.has(repo.path), aimed: repo === aimed, taking: aim?.path === repo.path, has: aim && repo.tags.includes(aim.name) && repo.path !== pulled?.path }]} style:--n={Math.min(n, 12)} style:transform={nth.has(repo.path) ? lane.off(nth.get(repo.path)!) : undefined} hidden={!nth.has(repo.path)} data-path={repo.path} {@attach comesNear} onpointerdown={(e) => grabRow(e, repo)} onkeydown={(e) => nth.has(repo.path) && lane.key(e, list!.firstElementChild as HTMLElement, nth.get(repo.path)!)} onclick={(e) => pressRow(e, repo)} oncontextmenu={(e) => menuRow(e, repo)}>
                {#if drawn.has(repo.path)}
                {const takes = $derived(aim?.path === repo.path)}
                {const mine = $derived(pulled?.path === repo.path)}
                {const worn = $derived(takes && !mine ? plus(repo.tags, aim!.name) : repo.tags)}
                {#if takes}<Beam color={colors[aim!.name]} round={11} />{/if}
                <span class="letter"><Letter label={repo.name} color={account?.color ?? 'var(--ring)'} size={42} /></span>
                <div class="repo" title={`${repo.path}\n${repo.remote ?? t('No remote yet')}${repo.email && `\n${t('Commits as {email}', { email: repo.email })}`}`}>
                  <strong>{#if lost.has(repo.path)}{repo.name}{:else}<button class="open" onclick={() => openRepo(repo)}>{#each repo.name.split(/(?<=[-_.])/) as part, i (i)}{part}<wbr />{/each}</button>{/if}</strong>
                  <span class="under"><span class="remote">{at.owner || (lost.has(repo.path) ? repo.path : t('No remote yet'))}{#if at.name && at.name !== repo.name}<small>/{at.name}</small>{/if}</span>
                    <span class="marks">
                      {#each few(worn, takes && !mine ? aim!.name : tag) as name (name)}<Sticker {name} color={colors[name]} lit={tag === name} small hollow={(takes && name === aim!.name) || (mine && name === pulled!.name)} title={`${t('Only repos with {name}', { name })}\n${t('Drag it off to take it off')}`} onclick={() => pickTag(name)} oncontextmenu={(e) => menuTag(e, name, repo)} onpointerdown={(e) => pull(e, repo, name)} />{/each}
                      {#if worn.length > 3}<Sticker name="+{worn.length - 3}" small title={repo.tags.filter((name) => !few(repo.tags, tag).includes(name)).join(', ')} onclick={() => openTags(repo)} />{/if}
                      <button class="tool stick" aria-label={t('Tags of {name}', { name: repo.name })} title={t('Tags')} onclick={() => openTags(repo)}><Stroke name="tag" size={15} /></button>
                    </span></span>
                  {#if view === 'wrong' && all.wrong[repo.path]}
                    {const { fix, pushed } = $derived(all.wrong[repo.path])}
                    <span class="split" transition:slide={smooth}>
                      {#if fix}<button class="more" onclick={() => openGraph(repo)}>{t('{n} can be fixed', { n: fix.toLocaleString('en') })}</button>{/if}
                      {#if pushed}<button class="more pushed" onclick={() => openGraph(repo)}>{t('{n} already pushed', { n: pushed.toLocaleString('en') })}</button>{/if}
                    </span>
                  {/if}
                  {#if repo.problem}
                    {const act = $derived(remedy(repo))}
                    <span class="problem" transition:slide={smooth}>{answer(repo.problem)}{#if act}{' '}<button class="more" onclick={act.run}>{act.label}</button>{/if}{#if lost.has(repo.path) && lost.get(repo.path) !== 'drive'}{' '}<button class="more" onclick={() => (play.tap(), (missed = true))}>{t('Find it')}</button>{/if}</span>
                  {:else if foreign(repo)}
                    <span class="problem" transition:slide={smooth}>{t("Git signs commits here with {label}'s key.", { label: foreign(repo)!.label })} <button class="more" onclick={() => sign(repo.account!)}>{t('Signature')}</button></span>
                  {:else if !repo.account}
                    <span class="now" transition:slide={smooth}>{repo.email
                        ? t('Commits as {email} for now', { email: repo.email })
                        : data.guard
                          ? t("Git won't commit here until you choose an account")
                          : t('Git has no email for this repo yet')}</span>
                  {/if}
                  {#if repo.inside.length}
                    <span class="problem" transition:slide={smooth}>
                      {repo.inside.length === 1
                        ? t("1 submodule inside isn't listed, so nothing sets its account.")
                        : t("{n} submodules inside aren't listed, so nothing sets their account.", { n: repo.inside.length })}
                      <button class="more" onclick={() => addInside(repo)}>
                        {repo.account ? t('Add with {label}', { label: label(repo.account) }) : t('Add to the list')}
                      </button>
                    </span>
                  {/if}
                </div>
                <span class="last">{last(repo)}</span>
                <button class="tool remove" aria-label={t('Remove {name}', { name: repo.name })} title={t('Remove')} onclick={() => removeRepo(repo)}>
                  <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" /></svg>
                </button>
                <button class="graph" aria-label={t('History of {name}', { name: repo.name })} title={t('History')} onclick={() => openGraph(repo)}>
                  <span class="film"><Tape days={commits[repo.path]} {account} {accounts} /></span>
                  <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M4.5 5.2v5.6M11.5 7.2c0 2.6-7 1.4-7 3.6" /><circle cx="4.5" cy="3.5" r="1.7" /><circle cx="4.5" cy="12.5" r="1.7" /><circle cx="11.5" cy="5.5" r="1.7" /></svg>
                </button>
                <span class="next">{#if todo}<Key icon={todo.icon} label={todo.label} tone={todo.tone} count={todo.count} on={!!syncing[repo.path]} disabled={fetching} onclick={todo.run} />{/if}</span>
                <div class="tag">{#if !lost.has(repo.path)}<Tag
                  repo={repo.name}
                  {accounts}
                  {account}
                  none={repo.folder ? t('Same as its folder') : undefined}
                  onpick={(id) => assign([repo], id)}
                />{/if}</div>
                {/if}
              </li>
            {/each}
          </ul>
          <span class="over" bind:this={spot}>{#if aimed}<Menu choices={rowChoices(aimed)} label={aimed.name} unseen />{/if}</span>
          {#if !shown.length}
            <div class="blank appears">
              {#if filter || tag !== undefined}
                <h2>{t('No repos match “{filter}”', { filter: [tag === '' ? t('No tag') : tag, filter].filter(Boolean).join(' + ') })}</h2>
                <button class="button" onclick={() => ((filter = ''), (picked = undefined))}>{t('Clear filter')}</button>
              {:else if !accounts.length}
                <h2>{t('Who do you push as?')}</h2>
                <p>{t('Add each of your git accounts once. Then choose one for every repo, and git uses it from any terminal or editor.')}</p>
                <button class="button main" onclick={() => newAccount()}>{t('Add account')}</button>
              {:else if !repos.length}
                <h2>{t('Which repos are yours?')}</h2>
                <p>{t('Choose the folder you keep code in. PushAs finds the repos inside, and can initialize git in a project that has none.')}</p>
                <div class="ways">
                  <button class="pick" {@attach foil} onclick={addFolder} disabled={scanning}>
                    <Folder papers={[{ name: 'web' }, { name: 'api' }, { name: 'docs' }]} open={scanning}>
                      <strong>{scanning ? t('Looking…') : t('Add folder')}</strong>
                    </Folder>
                  </button>
                  <button class="button" onclick={clone}>{t('Clone a repo')}</button>
                </div>
              {:else if view === 'wrong' && !past}
                <h2>{t('Reading the history…')}</h2>
              {:else}
                <h2>{t('No repos use this account yet')}</h2>
                <button class="button" onclick={() => show('all')}>{t('Show all repos')}</button>
              {/if}
            </div>
          {/if}
        </section>

        {#if accounts.length}
          <aside bind:this={shelf} class={{ scrolled, below, moving: order.moving }} aria-label={t('Accounts')} onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 0)}>
            {#each accounts as account, n (account.id)}
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <div class={['slot', order.card(n)]} style:transform={order.off(n)} onpointerdown={(e) => order.grab(e, shelf!, n)} onkeydown={(e) => order.key(e, shelf!, n)}>
                <AccountCard
                  {account}
                  {n}
                  movable={accounts.length > 1}
                  names={repos.filter((r) => r.account === account.id).map((r) => r.name)}
                  selected={view === account.id}
                  checking={checking.includes(account.id)}
                  lost={gone.some((g) => g.kind === 'key' && g.account === account.id)}
                  onfind={() => (play.tap(), (missed = true))}
                  onselect={() => show(view === account.id ? 'all' : account.id)}
                  oncheck={() => check(account)}
                  oncopy={() => copyKey(account)}
                  onopen={(page) => openPage(account, page)}
                  onconfirm={() => confirm(account)}
                  onedit={() => edit(account)}
                  onsign={() => sign(account.id)}
                  ondelete={() => deleteAccount(account)}
                />
              </div>
            {/each}
            <i class="end" {@attach atEnd}></i>
          </aside>
        {/if}
      </div>
    </main>

    <div class="dots"><Dots
        {activity}
        {ages}
        {commits}
        {older}
        {repos}
        {accounts}
        busy={scanning}
        {year}
        {view}
        onview={show}
        onyear={setYear}
        ongraph={(repo, day) => (play.tap(), (graphing = { repo, day }))}
      /></div>

    <Dock
      {view}
      empty={!repos.length}
      alone={!accounts.length}
      missing={missing > 0}
      {scanning}
      onhome={home}
      onview={show}
      onfolder={addFolder}
      onclone={clone}
      onaccount={() => newAccount()}
      onmusic={() => (play.tap(), (listening = true))}
      onauto={() => (play.tap(), (automating = true))}
      oneditor={() => (play.tap(), (equipping = {}))}
      onstorage={() => (play.tap(), (measuring = true))}
      onappearance={() => (play.tap(), (styling = true))}
      onhelp={() => (play.tap(), (helping = true))}
      onchanges={news}
      onfind={find}
      onkeys={() => (play.tap(), (keying = true))}
      onreport={report}
      onmove={() => (play.tap(), (moving = true))}
      onshim={() => (play.tap(), (typing = true))}
    />
  {/if}
</div>

{#snippet toasts(since?: number)}
  <div class="toasts" popover={since === undefined ? undefined : 'manual'} {@attach (node) => over(node, since)}>
    {#each notes(since) as { key, id, text, kind, about, act, lasts, at } (key)}
      <div class={{ here: at }} animate:shift {@attach beside(at)}>
        <Toast turn={id} {text} {about} {act} {kind} here={!!at} {lasts} onclose={typeof id === 'number' ? () => drop(id) : undefined} children={kind === 'update' ? ways : undefined} />
      </div>
    {/each}
  </div>
{/snippet}

{#snippet ways()}
  <button class="button" onclick={() => (play.tap(), (later = true))}>{t('Later')}</button>
  <button class="button main" onclick={install}>{t('Update')}</button>
{/snippet}

{@render toasts()}

{#if reading}
  <ChangesDialog {update} {checks} oncheck={findUpdate} oninstall={() => ((reading = false), install())} onclose={() => ((reading = false), (checks = 0))} />
{/if}

{#if keying}<KeysDialog onclose={() => (keying = false)} />{/if}
{#if typing}<ShimDialog onclose={() => (typing = false)} />{/if}
{#if moving}<MoveDialog any={accounts.length > 0} ondone={(text) => ((moving = false), run(async () => text))} onclose={() => (moving = false)} />{/if}
{#if reporting}<ReportDialog trouble={told()} onopen={(url) => run(() => openUrl(url))} onclose={() => (reporting = false)} />{/if}
{#if equipping}<EditorDialog why={equipping.why} onchosen={equipping.again} onclose={() => (equipping = undefined)} />{/if}

{#if accounts.some((a) => a.id === signing)}
  {const account = $derived(accounts.find((a) => a.id === signing)!)}
  <SignDialog {account} other={repos.filter((r) => r.account === signing).map(foreign).find(Boolean)?.label} onchange={() => refresh().catch(() => {})} onopen={(url) => run(() => openUrl(url))} onclose={() => (signing = '')} />
{/if}

{#if automating && data}
  <AutoDialog
    folders={data.folders}
    guard={data.guard}
    {accounts}
    gone={gone.map((g) => g.path)}
    email={data.default_email}
    onchange={refresh}
    onclose={() => (automating = false)}
  />
{/if}

{#if styling}
  <AppearanceDialog corner={scene !== 'gone'} onclose={() => (styling = false)} />
{/if}

{#if listening}
  <MusicDialog onclose={() => (listening = false)} />
{/if}

{#if helping && data}
  <HelpDialog
    dir={data.dir}
    onopen={(id) => (play.tap(), (helping = false), (automating = id === 'auto'), (styling = id === 'look'), (measuring = id === 'storage'), (reading = id === 'update'), (keying = id === 'keys'), (typing = id === 'shim'), (moving = id === 'move'), (reporting = id === 'trouble'))}
    onclose={() => (helping = false)}
  />
{/if}

{#if graphing && data}
  {const now = $derived(graphing.repo.path)}
  {const open = $derived([...tabs, ...(tabs.includes(now) ? [] : [now])].flatMap((path) => repos.find((r) => r.path === path) ?? (path === now ? graphing!.repo : [])))}
  <RepoWindow repos={open} rest={repos.filter((r) => !open.includes(r) && !lost.has(r.path))} {now} {accounts} onpick={(repo) => (graphing = { repo })} onshut={(repo) => shutTab(repo, open)} onsort={(from, to) => sortTabs(open, from, to)} onhome={() => (graphing = undefined)} onfind={find}>
  {#snippet page(repo, front)}
  <RepoPage
    bind:this={rooms[repo.path]}
    {front}
    goto={front ? graphing : undefined}
    {repo}
    guard={data!.guard}
    syncing={syncing[repo.path]}
    onsync={(what) => row(repo, what)}
    onsay={(text, act, tone) => say(text, tone, undefined, act)}
    onfail={(e, again) => fail(e, { repo, again: async (other) => (other && (await api.assign([repo.path], other)), again()) })}
    onassign={(id) => assign([repo], id)}
    onpublish={() => (play.tap(), (graphing = undefined), (starting = { path: repo.path }))}
    onopen={(url) => run(() => openUrl(url))}
    onreveal={reveal}
    onvisit={(path, inside) => enterRepo(path, inside ? repo.account : null)}
    {stamp} {accounts} mine={own} onfixed={() => refresh().catch(() => {})} onfind={find} />
  {/snippet}
  </RepoWindow>
{/if}

{#if finding}<Palette ways={finding} onclose={() => (finding = undefined)} />{/if}

{#if repos.some((r) => r.path === tagging)}
  {const repo = $derived(repos.find((r) => r.path === tagging)!)}
  <TagsDialog {repo} color={accounts.find((a) => a.id === repo.account)?.color ?? 'var(--ring)'} {names} {colors} fresh={freshColor(Object.values(colors))} onset={(next, paint) => setTags({ [repo.path]: next }, paint)} onclose={() => (tagging = '')} />
{/if}

{#if sorting}
  <AllTagsDialog name={sorting.name} {names} {colors} {repos} fresh={freshColor(Object.values(colors))} onmake={newTag} onpaint={(name, color) => setTags({}, { [name]: color })} onrename={(old, name) => setGroup(old, name, colors[old], repos.filter((r) => r.tags.includes(old)).map((r) => r.path))} onsort={lineUp} onrepos={openTag} onremove={dropTag} onclose={() => (sorting = undefined)} />
{/if}

{#if grouping}
  {const { name } = $derived(grouping)}
  <TagDialog {name} color={colors[name] ?? freshColor(Object.values(colors))} {repos} {accounts} {names} onset={(next, color, paths) => setGroup(name, next, color, paths)} onclose={() => (grouping = undefined)} />
{/if}

{#if measuring}
  <StorageDialog {repos} onclose={() => (measuring = false)} />
{/if}

{#if choosing}
  <FolderDialog place={choosing} {accounts} onadd={(paths) => run(() => add(paths))} onstart={(path) => run(() => startGit(path))} onclose={() => (choosing = undefined)} />
{/if}

{#if cloning && data}
  <CloneDialog
    {accounts}
    folders={data.folders}
    {near}
    onchange={started}
    onopen={(url) => run(() => openUrl(url))}
    onshow={reveal}
    onnext={(e, link, again, account) => nextStep(e, { link, account, again })}
    onjoin={(path, link, account) => ((cloning = false), run(() => startGit(path, undefined, link, account)))}
    onadd={(path) => ((cloning = false), run(() => add([path])))}
    onclose={() => (cloning = false)}
  />
{/if}

{#if hovering}
  <div class="drop" transition:fade={{ duration: prefersReducedMotion.current ? 0 : 160 }}>
    <div class="land"><Folder papers={[{ name: 'web' }, { name: 'api' }, { name: 'docs' }]} open><strong>{t('Drop it here')}</strong></Folder></div>
  </div>
{/if}

{#if removing}
  <RemoveDialog
    repo={removing}
    account={accounts.find((a) => a.id === removing?.account)}
    ondone={async (text) => {
      removing = undefined
      if (text) say(text)
      await refresh()
    }}
    onclose={() => (removing = undefined)}
  />
{/if}

{#if missed}
  <LostDialog
    {gone}
    {accounts}
    onchange={() => ((traced = ''), refresh())}
    onstart={(path) => ((missed = false), run(() => startGit(path)))}
    onedit={(account) => ((missed = false), edit(account))}
    onclose={() => (missed = false)}
  />
{/if}

{#if starting}
  {const { path } = $derived(starting)}
  {const repo = $derived(repos.find((r) => r.path === path))}
  {const place = $derived(starting.from)}
  <StartDialog
    {...starting}
    {repo}
    {accounts}
    onchange={started}
    onopen={(url) => run(() => openUrl(url))}
    onnext={(e, link, again, account) =>
      nextStep(e, { repo: repo && { ...repo, remote: null }, account, link, again: async (other) => (other && repo && (await api.assign([path], other)), again(other)) })}
    onresolve={() => {
      const here = repo // gone as soon as the window is
      starting = undefined
      if (here) row(here, 'pull', true)
    }}
    onaccount={(next) => newAccount(next, 'gitlab.com')}
    onbrowse={place?.entries.length ? () => ((choosing = place), (starting = undefined)) : undefined}
    onclose={() => (starting = undefined)}
  />
{/if}

{#if editing && data}
  <AccountDialog account={editing} keys={data.keys} seen={remoteHosts()} onsaved={saved} onclose={() => ((editing = undefined), (then = undefined))} />
{/if}

{#if asked.now}
  {#key asked.now}<AskDialog asked={asked.now} />{/key}
{/if}

<style>
  .shell {
    display: grid;
    grid-template: auto minmax(0, 1fr) auto auto / minmax(0, 1fr);
    max-width: 1500px;
    height: 100vh;
    margin: 0 auto;
    padding: 0 28px;
  }

  .strip {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
    height: 36px;
  }

  .version {
    padding: 1px 9px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--quiet);
    font-size: 12.5px;
    transition: background-color 140ms ease, color 140ms ease;
  }

  .version:hover {
    background: var(--line);
    color: var(--ink);
  }

  /* A key with a small screen in it, like the big one in What's new that it opens. */
  .plate {
    display: flex;
    gap: 9px;
    align-items: center;
    padding: 3px 3px 3px 12px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .plate:hover {
    background-color: var(--tile-hover);
  }

  .plate:active {
    box-shadow: var(--pressed);
  }

  .plate .screen,
  .many {
    display: flex;
    flex-shrink: 0;
    gap: 2px;
    padding: 4px 9px;
    border-radius: 999px;
  }

  .many {
    padding: 5px 8px;
    border-radius: 9px;
  }

  .plate .name {
    --unlit: transparent;
    display: flex;
    gap: 2.5px;
  }

  .plate .name > :global(svg:nth-child(5)) {
    margin-left: 3px;
  }

  /* No room for the name next to a waiting update and the buttons of the window. */
  @media (max-width: 480px) {
    .waiting + .plate {
      padding-left: 3px;

      .name {
        display: none;
      }
    }
  }

  /* So small that the dots have to touch to be bright. */
  :is(.plate, .many) :global(.bulbs) {
    stroke-width: 10px;
  }

  /* A light runs through the green letters. */
  .waiting span {
    --green: light-dark(#12804f, #2fbf8b);
    background: linear-gradient(100deg, var(--green) 38%, light-dark(#5fdcaa, #dcfff0) 50%, var(--green) 62%) 0 0 / 250% 100%;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    font-weight: 500;
    animation: run-through 2.2s linear infinite;
  }

  @keyframes run-through {
    from {
      background-position: 125% 0;
    }

    to {
      background-position: -40% 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .waiting span {
      animation: none;
    }
  }

  .shell > :global(:is(.dots, nav)) {
    transition: opacity 300ms var(--ease-out), transform 420ms var(--ease-out);
  }

  /* Everything moves out of the way of the opening screen, and comes back the same way. */
  .away > :global(*) {
    opacity: 0;
    transform: translateY(24px);
  }

  .away > main {
    transform: translateY(-18px) scale(0.985);
  }

  :global(.mac) .strip {
    height: 44px;
  }

  main {
    display: flex;
    flex-direction: column;
    isolation: isolate; /* what opens from the chart lies over all of it */
    padding: 18px;
    border-radius: 24px;
    background: var(--panel) var(--sheet);
    box-shadow: var(--plate);
    transition: opacity 300ms var(--ease-out), transform 300ms var(--ease-out);
  }

  @starting-style {
    main {
      opacity: 0;
      transform: translateY(-10px);
    }
  }

  header {
    position: relative;
    z-index: 6; /* the ring of the search field lies over the strip on the cards */
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 36px;
    padding: 0 0 14px 8px;
  }

  /* Short names are in dots, like the letters of the repos. */
  h1 {
    overflow: hidden;
    font-size: 21px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 3px 11px;
    border: 0;
    border-radius: 999px;
    background: var(--alert-well) var(--sheen);
    box-shadow: var(--key);
    color: var(--alert-text);
    font-size: 13px;
    white-space: nowrap;
    transition: box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .pill:active {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .pill::before {
    content: '';
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--alert);
    box-shadow: var(--led), 0 0 7px var(--alert);
  }

  header .field {
    width: 200px;
    min-width: 110px;
    padding-block: 6px;
    border-radius: 999px;
    line-height: 20px;
  }

  .sorting {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .sorting:hover {
    background-color: var(--tile-hover);
  }

  .sorting:active,
  :global(.sorts[aria-expanded='true'] > .sorting) {
    box-shadow: var(--pressed);
  }

  .spot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    box-shadow: var(--led);
  }

  .shelves {
    position: relative;
    z-index: 5;
    flex-shrink: 0;
  }

  .cards {
    display: flex;
    flex: 1;
    gap: 14px;
    min-height: 0;
  }

  .list {
    position: relative;
    container-type: inline-size;
    flex: 1;
    min-width: 0;
    overflow: hidden scroll; /* always there, or the rows change their width when a layout needs it */
    border-radius: 16px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  :is(.list, .cards)::-webkit-scrollbar-track:disabled {
    background: none;
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: 14px;
    width: 322px;
    margin: -14px -14px -8px -8px;
    padding: 14px 6px 8px 8px;
    scrollbar-gutter: stable; /* so the cards keep their width */
    overflow: hidden auto; /* one you hold is turned a little, and wider than its place */
  }

  aside > :global(*) {
    flex-shrink: 0;
  }

  .slot > :global(article) {
    transition: transform 200ms var(--ease-out);
  }

  /* The one in your hand follows it, and all others take their time. */
  .moving {
    scroll-snap-type: none !important;
  }

  .moving .slot {
    cursor: grabbing;
    transition: transform 240ms var(--ease-out);
    will-change: transform;
  }

  .moving .slot :global(*) {
    cursor: inherit;
  }

  .slot.up {
    position: relative;
    z-index: 2;
  }

  .slot.held {
    transition: none;
  }

  .held > :global(article) {
    transform: rotate(-1.2deg) scale(1.02);
  }

  .held :global(.back) {
    box-shadow: var(--key), 0 20px 30px -6px rgb(0 0 0 / 0.45);
  }

  /* The cards are gone at the top and bottom of the repos. Strips of the sheet, as a mask on them all is slow. */
  aside::before,
  aside::after {
    content: '';
    position: sticky;
    z-index: 5;
    background: var(--panel);
    opacity: 0;
    pointer-events: none;
    transition: opacity 140ms ease;
  }

  aside::before {
    top: -14px;
    flex: 0 0 34px;
    margin: -14px -6px -34px -8px;
    background: var(--sheet) 0 -54px / 100% 200px no-repeat var(--panel);
    -webkit-mask-image: linear-gradient(#000 14px, transparent);
    mask-image: linear-gradient(#000 14px, transparent);
  }

  aside::after {
    bottom: -8px;
    flex: 0 0 28px;
    margin: -42px -6px 0 -8px;
    -webkit-mask-image: linear-gradient(transparent, #000 20px);
    mask-image: linear-gradient(transparent, #000 20px);
  }

  .end {
    margin-top: -14px;
  }

  .scrolled::before,
  .below::after {
    opacity: 1;
  }

  .switch {
    margin-left: auto;
  }

  /* Every length in here is a whole number of pixels, and icons sit on even ones. Between two pixels, WebKit moves things when it draws them again. */
  ul {
    position: relative;
    --columns: 1;
    --gap: 12px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    margin: 0;
    padding: 8px;
    list-style: none;
  }

  .as-cards,
  .as-owners {
    --wide: calc((100cqi - var(--edge) * 2 - (var(--columns) - 1) * var(--gap)) / var(--columns));
    grid-template-columns: repeat(var(--columns), round(down, var(--wide), 1px));
    column-gap: var(--gap);
    padding: var(--edge);
  }

  .item {
    display: grid;
    grid: 'letter repo last graph remove next tag' / auto minmax(0, 1fr) auto auto auto auto auto;
    column-gap: 10px;
    align-items: center;
    min-height: 60px;
    padding: 6px 10px 6px 14px;
    border-radius: 11px;
    transition: background-color 180ms ease, box-shadow 180ms ease, opacity 180ms ease;
    animation: arrive 240ms var(--ease-out) calc(var(--n) * 14ms) backwards;
  }

  ul[hidden],
  .item[hidden] {
    display: none;
  }

  /* One in your hand follows it, and the others make room. */
  ul.moving {
    cursor: grabbing;
  }

  .moving .item {
    transition: transform 240ms var(--ease-out), background-color 180ms ease, box-shadow 180ms ease;
    pointer-events: none;
  }

  .list .item.up {
    z-index: 3;
    background: var(--card) var(--sheen);
    box-shadow: var(--key), 0 18px 28px -8px rgb(0 0 0 / 0.4);
  }

  .item.held {
    transition: background-color 180ms ease, box-shadow 180ms ease;
    will-change: transform;
  }

  /* It fades where it was, see flow.ts. */
  ul[hidden]:global([data-goes]),
  .item[hidden]:global([data-goes]) {
    display: grid;
    position: absolute;
    pointer-events: none;
  }

  ul[hidden]:global([data-goes]) {
    right: 0;
    left: 0;
  }

  :is(.as-rows, .as-owners) .item {
    content-visibility: auto;
    contain-intrinsic-height: auto 44px; /* a plain row, without its padding; not the width, or rows out of sight stay as wide as the window once was */
  }

  /* All of it is one key that rises under the pointer, and stays up while its menu is open. */
  .opens {
    cursor: pointer;
  }

  :is(.as-rows, .as-owners) .item:hover,
  .list:has(> .over :global([aria-expanded='true'])) :is(.as-rows, .as-owners) .aimed {
    background-color: var(--hover);
  }

  :is(.as-rows, .as-owners) .opens:hover,
  .list:has(> .over :global([aria-expanded='true'])) .aimed {
    box-shadow: var(--key);
  }

  .list .opens:active:not(:has(button:not(.open):active)) {
    box-shadow: var(--pressed);
  }

  .letter {
    grid-area: letter;
    display: flex;
    width: 30px;
    margin-right: 4px;
  }

  .last {
    grid-area: last;
    min-width: 0;
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    line-height: 20px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .last::first-letter {
    text-transform: uppercase;
  }

  .as-rows .last {
    width: 96px;
    text-align: right;
  }

  .tag {
    grid-area: tag;
  }

  /* As wide whatever is on it, so nothing beside it moves. */
  .next {
    grid-area: next;
    display: flex;
    justify-content: flex-end;
    width: 72px;
  }

  .open {
    max-width: 100%;
    padding: 0;
    overflow: inherit;
    border: 0;
    outline: 0;
    background: none;
    font-weight: inherit;
    text-align: left;
    text-overflow: inherit;
    text-decoration: underline transparent;
    text-underline-offset: 3px;
    transition: text-decoration-color 140ms ease;
  }

  .open:hover {
    text-decoration-color: currentColor;
  }

  .fetches {
    margin-left: auto;
  }

  .fetches + .switch {
    margin-left: 0;
  }

  /* The commits of a repo, and the key to its graph. */
  .graph {
    grid-area: graph;
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 8px 10px;
    border: 0;
    border-radius: 13px;
    background: none;
    color: light-dark(var(--quiet), color-mix(in srgb, var(--quiet) 60%, transparent));
    transition: color 180ms ease, background-color 180ms ease, box-shadow 180ms ease, transform 140ms var(--ease-out);
  }

  .film {
    display: flex;
    justify-content: flex-end; /* the newest days, when there isn't room for all */
    width: 240px;
    overflow: hidden;
  }

  /* The dots rise as a key. Only plain colors and shadows change: they fade evenly, and a layer that fades makes WebKit draw what is on it again. */
  .item .graph:is(:hover, :focus-visible) {
    background-color: var(--tile);
    box-shadow: var(--key);
    color: var(--lamp);
  }

  .item .graph:active {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .as-cards {
    --edge: 12px;
    row-gap: 12px;
  }

  .as-cards .item {
    grid: 'letter repo remove' 1fr 'graph graph graph' auto 'next tag tag' auto / auto minmax(0, 1fr) auto;
    gap: 12px 0;
    padding: 14px;
    border-radius: 16px;
    background: var(--card) var(--sheen);
    box-shadow: var(--key);
    --tag-width: 130px;
  }

  .as-cards :is(.letter, .repo, .remove) {
    align-self: start;
  }

  .as-cards .letter {
    margin-right: 12px;
  }

  /* When you last committed, until there is something to do. Pointing at the card brings the key to fetch in its place. */
  .as-cards .last {
    grid-area: next;
    grid-column: 1 / -1;
    margin-right: calc(var(--tag-width) + 10px);
    pointer-events: none; /* faded out it still lies over the key */
    transition: opacity 140ms ease;
  }

  .as-cards .item:has(.next :global(.key:not(.plain))) .last {
    display: none;
  }

  .as-cards .next:has(:global(.plain)) {
    opacity: 0;
    transition: opacity 140ms ease;
  }

  .as-cards .item:is(:hover, :focus-within, :has(:global([aria-busy='true']))) {
    .last {
      opacity: 0;
    }

    .next {
      opacity: 1;
    }
  }

  .as-cards .next {
    grid-column: 1 / -1;
    justify-content: flex-start;
  }

  .as-cards .tag {
    grid-column: 1 / -1;
    justify-self: end;
  }

  .as-cards .repo strong {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .as-cards .remove {
    margin: -6px -8px 0 -6px;
  }

  .as-cards .item .graph {
    --grid: rgb(255 255 255 / 0.13);
    color: #8a8a92;
    padding: 9px;
    border-radius: 10px;
    background: var(--screen) linear-gradient(rgb(255 255 255 / 0.07), transparent 46%);
    box-shadow: inset 0 2px 6px rgb(0 0 0 / 0.65), inset 0 0 0 1px rgb(0 0 0 / 0.35), 0 1px 0 var(--hi);
  }

  .as-cards .item:hover {
    background-color: light-dark(#ffffff, var(--tile));
  }

  .as-cards .item .graph:is(:hover, :focus-visible) {
    background-color: light-dark(#3d404a, #2a2a2f);
    color: color-mix(in oklab, var(--tint) 82%, #fff);
  }

  .as-cards .film {
    flex: 1;
    width: 0;
  }

  .as-owners {
    --edge: 8px;
    --gap: 8px;
  }

  .as-owners .item {
    grid: 'repo remove graph next tag' auto 'last remove graph next tag' 20px / minmax(0, 1fr) auto auto auto auto;
    column-gap: 8px;
    align-content: center;
    --tag-width: 128px;
  }

  .as-cards small,
  .as-owners :is(.letter, .remote) {
    display: none;
  }

  /* Nothing under the name, so it goes in the middle. */
  .as-owners .item:has(.last:empty) .repo {
    grid-row: 1 / -1;
  }

  .as-owners .graph {
    gap: 6px;
    margin-block: -4px;
    padding-inline: 8px;
  }

  .as-owners .film {
    width: 56px; /* a week */
  }

  :is(.as-rows, .as-owners) .repo strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .owner {
    display: flex;
    grid-column: 1 / -1;
    gap: 9px;
    align-items: center;
    height: 40px;
    padding: 8px 14px 0;
    color: var(--quiet);
    font-size: 13px;
  }

  .owner:not(:first-child) {
    margin-top: 10px;
  }

  .owner svg {
    fill: var(--ink);
  }

  .owner h2 {
    color: var(--ink);
    font-size: 15px;
    line-height: 20px;
    letter-spacing: 0;
  }

  @container (min-width: 496px) {
    .as-cards {
      --columns: 2;
    }
  }

  @container (min-width: 744px) {
    .as-cards {
      --columns: 3;
    }
  }

  @container (min-width: 900px) {
    .as-owners {
      --columns: 2;
    }
  }

  @container (min-width: 992px) {
    .as-cards {
      --columns: 4;
    }
  }

  @container (min-width: 1240px) {
    .as-cards {
      --columns: 5;
    }
  }

  @container (max-width: 900px) {
    .as-rows .film {
      width: 136px;
    }

    .as-rows .last {
      display: none;
    }
  }

  @container (max-width: 720px) {
    .as-rows .film {
      width: 96px;
    }
  }

  @container (max-width: 560px) {
    .as-rows .remove {
      grid-area: graph;
      margin-left: -32px;
    }

    :is(.as-rows, .as-owners) .film {
      display: none;
    }

    /* Too narrow to say something beside the name, so it goes under the row. */
    .as-rows .item {
      grid: 'letter name graph next tag' auto 'letter remote graph next tag' auto / auto minmax(0, 1fr) auto auto auto;
      align-content: center;
    }

    .as-owners .item {
      grid: 'name remove graph next tag' auto 'last remove graph next tag' 20px / minmax(0, 1fr) auto auto auto auto;
    }

    :is(.as-rows, .as-owners) .repo {
      display: contents;
    }

    :is(.as-rows, .as-owners) .repo strong {
      grid-area: name;
    }

    .as-owners .item:has(.last:empty) strong {
      grid-row: 1 / 3;
    }

    .as-rows .under {
      grid-area: remote;
    }

    .as-rows :is(.split, .problem, .now) {
      grid-column: 2 / -1;
    }

    .as-owners :is(.split, .problem, .now) {
      grid-column: 1 / -1;
    }
  }

  /* The name needs the room. What to do next takes the place of the letter, and the history is behind the name. */
  @container (max-width: 440px) {
    .tool.stick,
    :is(.as-rows, .as-owners) .graph,
    .as-rows .item:has(.next :global(.key:not(.plain))) .letter,
    .as-rows .next:has(:global(.plain)) {
      display: none;
    }

    .as-rows .item {
      grid: 'next name tag' auto 'next remote tag' auto / 58px minmax(0, 1fr) auto;
    }

    .as-rows .letter {
      grid-area: next;
      justify-self: center;
      margin: 0;
    }

    .as-rows .remove {
      grid-area: tag;
      justify-self: start;
    }

    :is(.as-rows, .as-owners) .next {
      width: 58px;
      justify-content: center;
    }
  }

  .repo {
    grid-area: repo;
    display: grid;
    min-width: 0;
  }

  .repo strong {
    font-size: 15px;
    font-weight: 500;
    line-height: 22px;
    justify-self: start;
    max-width: 100%; /* else it is never less wide than the name */
  }

  /* It cuts off a long name, and would cut off the ring of the button in it. */
  :global(:root:not([data-mouse])) .repo strong:has(:focus-visible) {
    outline: 2px solid var(--lamp);
    outline-offset: 2px;
    border-radius: 3px;
  }

  /* Where it is, and beside that what you call it, or under it where there is no room. */
  .under {
    display: flex;
    flex-wrap: wrap;
    gap: 3px 9px;
    align-items: center;
    min-width: 0;
  }

  /* The one the tag in your hand goes on. Those that have it already step back. */
  .taking,
  :is(.as-rows, .as-owners) .taking {
    position: relative;
    background-color: var(--hover);
    box-shadow: var(--key);
  }

  .has {
    opacity: 0.45;
  }

  .marks {
    display: flex;
    flex: 0 0 auto;
    flex-wrap: wrap;
    gap: 5px;
    align-items: center;
    max-width: 100%;
  }

  /* A name you can read goes before a low row. */
  .marks > :global(.sticker) {
    flex-shrink: 0;
  }

  .tool.stick {
    flex-shrink: 0;
    width: 22px;
    height: 22px;
    margin-right: -27px; /* no new line only for this */
    border-radius: 6px;
    color: transparent;
  }

  .item:hover .stick,
  .stick:focus-visible {
    color: var(--quiet);
  }

  /* Only the name is there, so its tags stand under that. A right click gives it the first one. */
  .as-owners .under:not(:has(:global(.sticker))) {
    display: none;
  }

  .remote {
    max-width: 100%;
    line-height: 20px;
    overflow: hidden;
    color: var(--quiet);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tally,
  .split {
    color: var(--quiet);
  }

  .tally {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The search field needs the room more than its name. */
  @media (max-width: 1200px) {
    header :global(.recheck span) {
      display: none;
    }
  }

  .split {
    display: flex;
    flex-wrap: wrap;
    gap: 0 12px;
    font-size: 13px;
    line-height: 20px;
  }

  .split > * {
    white-space: nowrap;
  }

  .split .more {
    color: var(--alert-text);
    font-size: inherit;
  }

  .split .pushed {
    color: inherit;
    font-weight: inherit;
  }

  .problem {
    margin-top: 2px;
    color: var(--alert-text);
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
  }

  .now {
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .more {
    padding: 0;
    border: 0;
    background: none;
    font-weight: 600;
    text-align: start;
    text-decoration: underline;
    text-decoration-color: color-mix(in srgb, currentColor 40%, transparent);
    text-underline-offset: 3px;
    transition: text-decoration-color 140ms ease;
  }

  .more:hover {
    text-decoration-color: currentColor;
  }

  .tool {
    padding: 0;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--quiet);
    transition: color 180ms ease, background-color 180ms ease, box-shadow 180ms ease, transform 140ms var(--ease-out);
  }

  .remote small {
    font-size: inherit;
    opacity: 0.7;
  }

  /* Shows up in the empty space, so nothing seems to make room for it. Only its color changes: a fade lets WebKit draw it again a little further. */
  .remove {
    grid-area: remove;
    margin-inline: -2px;
    color: transparent;
  }

  .item:hover .remove,
  .remove:focus-visible {
    color: var(--quiet);
  }

  .item .tool:hover {
    background-color: var(--tile);
    box-shadow: var(--key);
    color: var(--ink);
  }

  .tool:active {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  :is(.tool, .graph) > svg {
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }

  .blank {
    display: grid;
    justify-items: start;
    gap: 12px;
    max-width: 420px;
    padding: 40px 32px;
  }

  .blank h2 {
    font-size: 26px;
    line-height: 1.2;
    text-wrap: balance;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: flex-end;
    margin-top: 16px;
  }

  .pick {
    width: 204px;
    height: 160px;
    padding: 0;
    border: 0;
    border-radius: 16px;
    background: none;
    text-align: left;
  }

  .pick strong {
    position: absolute;
    bottom: 16px;
    left: 16px;
    font-size: 16px;
    font-weight: 600;
  }

  .blank p {
    color: var(--quiet);
    font-size: 15px;
    text-wrap: pretty;
  }

  .dots {
    padding-top: 22px;
  }

  /* What a dragged folder falls into. */
  .drop {
    position: fixed;
    inset: 10px;
    z-index: 3;
    display: grid;
    place-items: center;
    border: 3px dotted var(--tint);
    border-radius: 22px;
    background: color-mix(in srgb, var(--desk) 82%, transparent);
    pointer-events: none;
  }

  .land {
    position: relative;
    width: 230px;
    height: 180px;
    animation: arrive 320ms var(--ease-out);
  }

  .land strong {
    position: absolute;
    bottom: 16px;
    left: 18px;
    font-size: 17px;
    font-weight: 600;
  }

  .toasts {
    position: fixed;
    z-index: 2; /* over the opening screen */
    right: 28px;
    bottom: 88px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-end;
    max-width: min(480px, calc(100vw - 56px));
    pointer-events: none;
  }

  .here {
    position: fixed;
    width: max-content;
    max-width: min(420px, calc(100vw - 24px));
  }

  /* On top of a window. */
  .toasts[popover] {
    top: auto;
    left: auto;
    margin: 0;
    padding: 0;
    border: 0;
    overflow: visible;
    background: none;
    color: inherit;
  }

  @media (max-width: 900px) {
    aside {
      width: 286px;
    }
  }

  @media (max-width: 1020px) {
    /* Always two lines, so the list stays where it is when one of the keys comes or goes. */
    header {
      flex-wrap: wrap;
      row-gap: 5px;
      padding: 0 0 12px;
    }

    header::after {
      content: '';
      flex: 0 0 100%;
    }

    .tally,
    .pill,
    header :global(:is(.recheck, .choice)) {
      order: 2;
    }

    header :global(.sorts) {
      order: 1;
    }

    header .field {
      flex: 1 1 110px;
      order: 1;
      max-width: none;
      margin: 0;
    }

    h1 {
      flex: 1 1 0;
      min-width: 0;
      max-height: 36px; /* two lines of dots; the card has the whole name */
      padding-left: 4px;
    }
  }

  /* Each repo says it too. */
  @media (max-width: 480px) {
    .fixes {
      display: none;
    }
  }

  @media (max-width: 820px) {
    .toasts {
      right: 12px;
      bottom: 78px;
      max-width: calc(100vw - 24px);
    }

    .shell {
      padding: 0 12px;
    }

    main {
      padding: 12px;
      border-radius: 20px;
    }

    /* One scroller for everything, with the accounts in a row on top. */
    .cards {
      flex-direction: column-reverse;
      justify-content: flex-end;
      gap: 10px;
      margin: 0 -12px -12px;
      padding: 2px 12px 12px;
      overflow: hidden scroll;
      border-radius: 0 0 20px 20px;
    }

    .list {
      flex: none;
      overflow: visible;
    }

    aside {
      flex-direction: row;
      flex-shrink: 0;
      gap: 10px;
      align-items: flex-start;
      width: auto;
      margin: 0 -12px;
      padding: 2px 12px;
      overflow: auto hidden;
      scroll-padding: 12px;
      scroll-snap-type: x proximity;
      scrollbar-gutter: auto;
    }

    aside::-webkit-scrollbar,
    aside::before,
    aside::after,
    aside > .end {
      display: none;
    }

    aside > :global(*) {
      flex: 1 0 min(248px, 84%);
      min-width: 0;
      scroll-snap-align: start;
    }

    .dots {
      padding-top: 14px;
    }

  }

  @media (max-width: 640px) {
    h1 :global(.words) {
      zoom: 0.8;
    }

    /* There is room for one of the two: the pill lists those repos, and there the menu is in its place. */
    header .pill.appears ~ :global(.choice) {
      display: none;
    }

    .item {
      --tag-width: 122px;
    }

    :is(.as-rows, .as-owners) .item {
      column-gap: 6px;
      padding: 8px 8px 8px 12px;
    }

    :is(.as-rows, .as-owners) .graph {
      padding: 5px;
    }

    .blank {
      padding: 28px 20px;
    }
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (max-height: 640px) {
    .dots {
      display: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    main,
    .shell > :global(:is(.dots, nav)) {
      transition: opacity 200ms ease;
    }

    .away > :global(*),
    .away > main,
    .held > :global(article) {
      transform: none;
    }

    .moving .slot,
    .moving .item,
    .slot > :global(article) {
      transition: none;
    }

    .item {
      animation: none;
    }
  }
</style>
