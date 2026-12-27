<script lang="ts">
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { ask, open } from '@tauri-apps/plugin-dialog'
  import { openUrl } from '@tauri-apps/plugin-opener'
  import { tick } from 'svelte'
  import { flip } from 'svelte/animate'
  import { prefersReducedMotion } from 'svelte/motion'
  import { fade } from 'svelte/transition'
  import AccountCard from './AccountCard.svelte'
  import AppearanceDialog from './AppearanceDialog.svelte'
  import AccountDialog from './AccountDialog.svelte'
  import AutoDialog from './AutoDialog.svelte'
  import ChangesDialog from './ChangesDialog.svelte'
  import Dock from './Dock.svelte'
  import Dots from './Dots.svelte'
  import Folder from './Folder.svelte'
  import FolderDialog from './FolderDialog.svelte'
  import GraphDialog from './GraphDialog.svelte'
  import Guide from './Guide.svelte'
  import HelpDialog from './HelpDialog.svelte'
  import StorageDialog from './StorageDialog.svelte'
  import Letter from './Letter.svelte'
  import MusicDialog from './MusicDialog.svelte'
  import Opening from './Opening.svelte'
  import Picker from './Picker.svelte'
  import Segments from './Segments.svelte'
  import Tag from './Tag.svelte'
  import Tape from './Tape.svelte'
  import Toast from './Toast.svelte'
  import { sortCommits, strangers, tally } from './activity'
  import { changes } from './changes'
  import { api, type Account, type BarItem, type BarSong, type Commits, type Folder as Found, type Past, type Repo, type Snapshot } from './api'
  import { hues, paint, read } from './color'
  import { fit, press, rgb } from './gloss'
  import { short } from './glyphs'
  import { keyPage, place } from './hosts'
  import { answer, commitCount, language, repoCount, t } from './i18n.svelte'
  import { logos } from './logos'
  import Recheck from './Recheck.svelte'
  import { records } from './records'
  import { music, play, setMusicVolume, setOrder, skip as next, spin, unlock } from './sound.svelte'
  import { mac, style } from './theme.svelte'

  let data = $state<Snapshot>()
  let commits = $state.raw<Commits>({})
  let past = $state.raw<Past>() // it comes in after the commits
  let older = $state.raw<Commits>({}) // every day there is, for going back in time
  let view = $state('all') // 'all', 'none', 'wrong' or an account id
  let filter = $state('')
  let editing = $state<Account>()
  let measuring = $state(false)
  let styling = $state(false)
  let listening = $state(false) // the records
  let helping = $state(false)
  let reading = $state(false) // what's new
  let checks = $state(0) // how often the menu bar asked for an update meanwhile
  let automating = $state(false)
  let update = $state('') // the version that is ready
  let updating = $state(false)
  let later = $state(false) // it waits in the corner instead
  let found = $state<Found[]>()
  let messages = $state<{ id: number; text: string; bad: boolean; about?: Account }[]>([]) // the last one is the newest
  let checking = $state<string[]>([]) // the accounts being checked
  let scanning = $state(false)
  let graphing = $state<{ repo: Repo; day?: string; wrong?: number }>()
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
  const shown = $derived.by(() => {
    const words = filter.toLowerCase()
    return repos.filter(
      (r) =>
        (view === 'all' || (view === 'wrong' ? r.path in all.wrong : (r.account ?? 'none') === view)) &&
        `${r.name} ${r.path} ${r.remote ?? ''}`.toLowerCase().includes(words),
    )
  })
  /** Always every repo, so another view or layout only hides and moves rows. By owner, the one with the most repos comes first. */
  const listed = $derived.by(() => {
    if (layout !== 'owners') return repos
    const owned: Record<string, Repo[]> = {}
    for (const r of shown) (owned[place(r.remote).owner] ??= []).push(r)
    return [...Object.values(owned).sort((a, b) => b.length - a.length).flat(), ...repos.filter((r) => !shown.includes(r))]
  })
  /** When you last committed there, as far as the chart goes back. */
  function last(repo: Repo) {
    const day = Object.keys(commits[repo.path] ?? {}).sort().at(-1)
    if (!day) return ''
    const back = Math.round((new Date().setHours(12, 0, 0, 0) - +new Date(`${day}T12:00`)) / 864e5)
    return new Intl.RelativeTimeFormat(language.now, { numeric: 'auto' }).format(-back, 'day')
  }

  function arrange(next: Layout) {
    localStorage.setItem('layout', next)
    layout = next
    turn()
  }

  /** The list changes in one go. Rows that come back would play how they came in when the app opened. */
  async function turn() {
    await tick()
    for (const motion of list?.getAnimations({ subtree: true }) ?? []) if (motion instanceof CSSAnimation) motion.finish()
    if (list) list.scrollTop = 0
    if (!prefersReducedMotion.current) list?.firstElementChild?.animate({ opacity: [0, 1] }, { duration: 140, easing: 'ease-out' })
  }

  const shownAccount = $derived(accounts.find((a) => a.id === view))
  const title = $derived(view === 'none' ? t('Repos without an account') : view === 'wrong' ? t('Wrong account') : (shownAccount?.label ?? t('Repos')))
  const missing = $derived(repos.filter((r) => !r.account).length)
  const unassigned = $derived(shown.filter((r) => !r.account && !r.problem))

  let latest = 0
  let stamp = $state('') // how the repos were when they were last read
  let seen = '' // what the commits on screen were read for
  const now = () => JSON.stringify([stamp, year, new Date().toDateString(), [...own], accounts.map((a) => a.name), data?.default_name])
  async function refresh() {
    const turn = ++latest
    stamp = await api.stamp().catch(() => stamp) // first, so what comes in while reading is seen as new
    const count = () => api.commits(year ? 372 : 31)
    const counting = now() === seen ? undefined : count()
    counting?.catch(() => {}) // reported below, unless `load` fails first
    const next = await api.load()
    if (data && turn !== latest) return // but the first answer always counts, `launch` waits for it
    if (JSON.stringify(next) !== JSON.stringify(data)) data = next // the same again would still draw every row
    if (view === 'none' && !missing) view = 'all' // its button is gone
    const key = now()
    if (key === seen) return // nothing new, so the chart is left alone
    const days = await (counting ?? count())
    if (turn !== latest) return
    commits = days
    look(turn, key)
  }

  /** Nothing waits for this, all commits of a big repo take a second. */
  async function look(turn: number, key: string) {
    const next = await api.past().catch(() => past)
    if (turn !== latest) return
    past = next
    if (view === 'wrong' && !Object.keys(all.wrong).length) view = 'all'
    const days = await api.commits(20_000).catch(() => older) // git finds nothing at all from before 1970
    if (turn !== latest) return
    older = days
    seen = key
  }

  // Commits made in an editor or a terminal show up by themselves, but not in a window nobody sees.
  $effect(() => {
    const timer = setInterval(async () => {
      if (document.hidden) return
      const next = await api.stamp().catch(() => stamp)
      if (next !== stamp) refresh().catch(() => {})
    }, 1000)
    return () => clearInterval(timer)
  })

  function setYear(next: boolean) {
    year = next
    localStorage.setItem('span', next ? 'year' : 'month')
    if (next) refresh().catch((e) => say(String(e), true)) // the month is already in the year
  }

  const LASTS = 4000
  let said = 0
  const drop = (id: number) => (messages = messages.filter((m) => m.id !== id))
  /** Each account keeps its own message, and the rest share one. */
  const hush = (about?: Account) => (messages = messages.filter((m) => m.about?.id !== about?.id))
  function say(text: string, bad = false, about?: Account) {
    hush(about)
    const id = ++said
    messages.push({ id, text: answer(text), bad, about })
    if (bad) play.fail()
    else setTimeout(() => drop(id), LASTS)
  }

  async function run(task: () => Promise<string | void>, about?: Account) {
    hush(about)
    try {
      const text = await task()
      if (text) say(text, false, about)
    } catch (e) {
      say(String(e), true, about)
    }
    await refresh().catch((e) => say(String(e), true))
  }

  let scene = $state<'in' | 'welcome' | 'leaving' | 'gone'>('in')
  let ready = $state(false)
  const away = $derived(ready && scene === 'welcome') // back on the opening screen, the app waits behind it
  let skip = () => {}

  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms))

  async function launch() {
    run(async () => {})
    // The name needs about half a second to gather. A click or a key skips it.
    await Promise.race([wait(560), new Promise<void>((done) => (skip = done))])
    while (!data && !messages.length) await wait(16)
    const updated = data && localStorage.getItem('version') !== changes[0].version
    if (updated) localStorage.setItem('version', changes[0].version)
    if (data && (localStorage.getItem('setup') || (!accounts.length && !repos.length))) {
      localStorage.setItem('setup', 'on') // closed halfway, it goes on from what is there
      step = !accounts.length ? 1 : accounts.some((a) => !a.username) ? 2 : !repos.length ? 3 : 4
      scene = 'welcome'
    } else {
      unread = !!updated
      if (!data || localStorage.getItem('checked') || !(await review())) await enter()
    }
  }

  let unread = false // an update brought news
  let reviewing = $state(false) // the opening screen shows what is wrong in all your commits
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
      if (Object.keys(others).length && !(await ask(question, { title: t('Check every commit'), okLabel: t('Check again'), cancelLabel: t('Cancel') }))) return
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
        { id: 'repeat', label: order === 'one' ? t('Repeat this record') : t('Repeat all records'), icon: order === 'one' ? 'repeat.1' : 'repeat', chosen: order !== 'shuffle' },
      ],
    }
  })
  const keys: Record<string, () => void> = {
    shuffle: () => setOrder(music.order === 'shuffle' ? 'on' : 'shuffle'),
    back: () => next(-1),
    play: () => spin(),
    on: () => next(1),
    repeat: () => setOrder(music.order === 'on' ? 'one' : 'on'),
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
      if (what === 'look') refresh().catch(() => {})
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
    show(next)
    if (scene === 'welcome') enter()
  }

  /** Under Wrong account it goes straight to those commits. */
  function openGraph(repo: Repo) {
    play.tap()
    const { fix, pushed } = (view === 'wrong' && all.wrong[repo.path]) || { fix: 0, pushed: 0 }
    graphing = { repo, wrong: fix + pushed }
  }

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
  const joined = $derived(accounts.find((a) => a.id === joining) ?? accounts.find((a) => !a.username) ?? accounts[0])
  const examples = [
    { text: 'WORK', color: '#3d6df2' },
    { text: 'HOME', color: '#1fa37a' },
    { text: 'YOU', color: '#d9478f' },
    { text: 'CLIENT', color: '#8f5bea' },
  ]
  const words = $derived.by(() => {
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
      say(String(e), true)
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
        if (!(await ask(question, { title: t('Assign account'), okLabel: t('Assign'), cancelLabel: t('Cancel') }))) return
      }
      play.assign(accounts.findIndex((a) => a.id === id))
      const paths = targets.map((r) => r.path)
      for (const repo of targets) repo.account = id ?? repo.folder // show it now, git catches up
      await api.assign(paths, id)
    })

  const addFolder = () =>
    run(async () => {
      const path = await open({ directory: true, title: t('Choose a repo, or a folder that holds repos') })
      if (!path) return
      scanning = true
      try {
        const folders = await api.scan(path)
        const paths = folders.flatMap((f) => f.repos.map((r) => r.path))
        if (!paths.length) return t('Every repo in that folder is already listed.')
        if (paths.length === 1) return await add(paths)
        found = folders
      } finally {
        scanning = false
      }
    })

  async function add(paths: string[]) {
    found = undefined
    await api.addRepos(paths)
    play.success()
    if (step) {
      data = await api.load()
      step = 4
    }
    return t('Added {repos}.', { repos: repoCount(paths.length) })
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

  const removeRepo = (repo: Repo) =>
    run(async () => {
      const question = t('Remove {name} from the list? Its files stay, but it stops using its account.', { name: repo.name })
      if (repo.account && repo.account !== repo.folder && !(await ask(question, { title: t('Remove repo'), okLabel: t('Remove'), cancelLabel: t('Cancel') }))) return
      await api.removeRepo(repo.path)
    })

  const deleteAccount = (account: Account) =>
    run(async () => {
      const used = repos.filter((r) => r.account === account.id).length
      const question = used
        ? t('Delete {label}? {repos} will have no account. The SSH key file stays on this computer.', { label: account.label, repos: repoCount(used) })
        : t('Delete {label}? The SSH key file stays on this computer.', { label: account.label })
      if (!(await ask(question, { title: t('Delete account'), kind: 'warning', okLabel: t('Delete'), cancelLabel: t('Cancel') }))) return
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
      return t('Copied the public key.')
    })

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
    view = next
    turn()
    messages = []
  }

  function edit(account: Account) {
    play.tap()
    editing = account
    messages = []
  }

  const remoteHosts = () => repos.flatMap((r) => r.remote?.match(/^[a-z0-9.-]+\.[a-z]+(?=\/)/i)?.[0] ?? [])

  const newAccount = () =>
    edit({
      id: '',
      label: '',
      color: paint(hues.find((h) => !accounts.some((a) => read(a.color).hue === h)) ?? hues[0], 6),
      name: data!.default_name,
      // The global email belongs to the first account, a second one needs its own.
      email: accounts.length ? '' : data!.default_email,
      host: 'github.com',
      key: data!.keys.find((key) => !accounts.some((a) => a.key === key)) ?? '',
    })

  async function saved(id: string) {
    editing = undefined
    play.success()
    await run(async () => {
      if (!step) return
      data = await api.load()
      joining = id
      step = 2
    })
    view = id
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
    if (!event.button && (event.target as Element).closest('button:enabled:not([role=switch], [aria-pressed], .days, .tick)')) play.press()
  }

  function onkeydown(event: KeyboardEvent) {
    delete document.documentElement.dataset.mouse
    skip()
    if (away && event.key === 'Escape') reviewing ? reviewed() : enter()
    if ((event.metaKey || event.ctrlKey) && event.key === 'f' && !away && !document.querySelector('dialog[open]')) {
      event.preventDefault()
      filterBox?.focus()
    }
  }
</script>

<!-- Repos can change in a terminal while PushAs is in the background. -->
<svelte:window {onkeydown} {onpointerdown} onfocus={() => refresh().catch(() => {})} />

{#if scene !== 'gone'}
  <Opening {scene} first={{ '': step === 3 ? 'YOUR' : 'PUSH AS', ask: 'IS THIS', wrong: 'FOUND', clean: 'ALL' }[verdict]} {words} room={step === 4 ? 440 : step > 1 || (step && accounts.length) ? 270 : 230} joined={step === 2 && !!joined?.username}>
    {#snippet children(top)}
      <Guide
        {top}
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
        onstart={ready ? () => (play.tap(), enter()) : newAccount}
        onadd={newAccount}
        onedit={edit}
        oncopy={copyKey}
        onopen={(account, page = keyPage(account.host)) => run(() => openUrl(page))}
        oncheck={check}
        onmusic={() => (play.tap(), (listening = true))}
        onconfirm={confirm}
        onfolder={addFolder}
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
        <h1>
          {#if /^[A-Z0-9./ ]{1,9}$/i.test(title)}
            <span class="hidden">{title}</span>{#each title as sign, i (i)}<Letter label={sign} color={shownAccount?.color ?? 'var(--ink)'} size={20} />{/each}
          {:else}{title}{/if}
        </h1>
        {#if view === 'wrong'}
          <span class="tally">{commitCount(all.fix + all.pushed)}{#if all.fix}, {t('{n} can be fixed', { n: all.fix.toLocaleString('en') })}{/if}</span>
          <Recheck onrecheck={recheck} />
        {:else if missing && view !== 'none'}
          <button class="pill" onclick={() => show('none')}>{t('{n} without an account', { n: missing })}</button>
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
          bind:value={filter}
          bind:this={filterBox}
        />
        {#if accounts.length && unassigned.length > 1}
          <Picker
            options={accounts.map((a) => ({ value: a.id, label: a.label }))}
            value=""
            label={t('Assign the {n} listed repos that have no account', { n: unassigned.length })}
            class="button choice"
            onpick={(id) => assign(unassigned, id)}
          >
            {#snippet mark(option)}<i class="spot" style:background={accounts.find((a) => a.id === option.value)?.color}></i>{/snippet}
            {t('Assign all {n} to', { n: unassigned.length })}
          </Picker>
        {/if}
      </header>

      <div class="cards">
        <section class="list" aria-label={t('Repos')} bind:this={list}>
          <ul class={`as-${layout}`} hidden={!shown.length}>
            {#each listed as repo, n (repo.path)}
              {const at = $derived(place(repo.remote))}
              {const account = $derived(accounts.find((a) => a.id === repo.account))}
              {#if layout === 'owners' && n < shown.length && (!n || at.owner !== place(listed[n - 1].remote).owner)}
                <li class="owner">
                  {#if logos[at.host]}<svg viewBox="0 0 24 24" width="16" height="16" role="img" aria-label={at.host}><path d={logos[at.host].path} /></svg>{/if}
                  <h2>{at.owner || t('No remote yet')}</h2>
                  <span>{repoCount(shown.filter((r) => place(r.remote).owner === at.owner).length)}</span>
                </li>
              {/if}
              <li class="item" style:--n={Math.min(n, 12)} hidden={!shown.includes(repo)}>
                <span class="letter"><Letter label={repo.name} color={account?.color ?? 'var(--ring)'} size={42} /></span>
                <div class="repo" title={`${repo.path}\n${repo.remote ?? t('No remote yet')}${repo.email && `\n${t('Commits as {email}', { email: repo.email })}`}`}>
                  <strong>{#each repo.name.split(/(?<=[-_.])/) as part, i (i)}{part}<wbr />{/each}</strong>
                  <span class="remote">{at.owner || t('No remote yet')}{#if at.name && at.name !== repo.name}<small>/{at.name}</small>{/if}</span>
                  {#if view === 'wrong' && all.wrong[repo.path]}
                    {const { fix, pushed } = $derived(all.wrong[repo.path])}
                    <span class="split">
                      {#if fix}<button class="more" onclick={() => openGraph(repo)}>{t('{n} can be fixed', { n: fix.toLocaleString('en') })}</button>{/if}
                      {#if pushed}<button class="more pushed" onclick={() => openGraph(repo)}>{t('{n} already pushed', { n: pushed.toLocaleString('en') })}</button>{/if}
                    </span>
                  {/if}
                  {#if repo.problem}
                    <span class="problem">{answer(repo.problem)}</span>
                  {:else if !repo.account}
                    <span class="now">{repo.email
                        ? t('Commits as {email} for now', { email: repo.email })
                        : data.guard
                          ? t("Git won't commit here until you choose an account")
                          : t('Git has no email for this repo yet')}</span>
                  {/if}
                  {#if repo.inside.length}
                    <span class="problem">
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
                <button class="tool remove" aria-label={t('Remove {name} from the list', { name: repo.name })} title={t('Remove from list')} onclick={() => removeRepo(repo)}>
                  <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" /></svg>
                </button>
                <button class="graph" aria-label={t('Git graph of {name}', { name: repo.name })} title={t('Git graph')} onclick={() => openGraph(repo)}>
                  <span class="film"><Tape days={commits[repo.path]} {account} {accounts} /></span>
                  <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M4.5 5.2v5.6M11.5 7.2c0 2.6-7 1.4-7 3.6" /><circle cx="4.5" cy="3.5" r="1.7" /><circle cx="4.5" cy="12.5" r="1.7" /><circle cx="11.5" cy="5.5" r="1.7" /></svg>
                </button>
                <div class="tag"><Tag
                  repo={repo.name}
                  {accounts}
                  {account}
                  none={repo.folder ? t('Same as its folder') : undefined}
                  onpick={(id) => assign([repo], id)}
                /></div>
              </li>
            {/each}
          </ul>
          {#if !shown.length}
            <div class="blank">
              {#if filter}
                <h2>{t('No repos match “{filter}”', { filter })}</h2>
                <button class="button" onclick={() => (filter = '')}>{t('Clear filter')}</button>
              {:else if !accounts.length}
                <h2>{t('Who do you push as?')}</h2>
                <p>{t('Add each of your git accounts once. Then choose one for every repo, and git uses it from any terminal or editor.')}</p>
                <button class="button main" onclick={newAccount}>{t('Add account')}</button>
              {:else if !repos.length}
                <h2>{t('Which repos are yours?')}</h2>
                <p>{t('Choose the folder you keep code in. PushAs finds the repos inside.')}</p>
                <button class="pick" onclick={addFolder} disabled={scanning}>
                  <Folder papers={[{ name: 'web', fill: 'linear-gradient(150deg, #ff5fa8, #d3145f)' }, { name: 'api', fill: 'linear-gradient(150deg, #3b4fe0, #101a86)' }, { name: 'docs', fill: 'linear-gradient(150deg, #ffd65c, #f39a1f)' }]} open={scanning}>
                    <strong>{scanning ? t('Looking…') : t('Add folder')}</strong>
                  </Folder>
                </button>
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
          <aside class={{ scrolled, below }} aria-label={t('Accounts')} onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 0)}>
            {#each accounts as account, n (account.id)}
              <AccountCard
                {account}
                {n}
                names={repos.filter((r) => r.account === account.id).map((r) => r.name)}
                selected={view === account.id}
                checking={checking.includes(account.id)}
                onselect={() => show(view === account.id ? 'all' : account.id)}
                oncheck={() => check(account)}
                oncopy={() => copyKey(account)}
                onopen={(page = keyPage(account.host)) => run(() => openUrl(page))}
                onconfirm={() => confirm(account)}
                onedit={() => edit(account)}
                ondelete={() => deleteAccount(account)}
              />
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
      onaccount={newAccount}
      onmusic={() => (play.tap(), (listening = true))}
      onauto={() => (play.tap(), (automating = true))}
      onstorage={() => (play.tap(), (measuring = true))}
      onappearance={() => (play.tap(), (styling = true))}
      onhelp={() => (play.tap(), (helping = true))}
      onchanges={news}
    />
  {/if}
</div>

<div class="toasts">
  {#each messages as { id, text, bad, about } (id)}
    <div animate:flip={{ duration: prefersReducedMotion.current ? 0 : 240 }}>
      <Toast {text} {about} kind={bad ? 'bad' : 'good'} lasts={bad ? undefined : LASTS} onclose={() => drop(id)} />
    </div>
  {:else}
    {#if updating}
      <Toast text={t('Updating. PushAs opens again by itself.')} kind="busy" />
    {:else if update && ready && !later}
      <Toast text={t('PushAs {version} is ready', { version: update })} kind="update">
        <button class="button" onclick={() => (play.tap(), (later = true))}>{t('Later')}</button>
        <button class="button main" onclick={install}>{t('Update')}</button>
      </Toast>
    {/if}
  {/each}
</div>

{#if reading}
  <ChangesDialog {update} {checks} oncheck={findUpdate} oninstall={() => ((reading = false), install())} onclose={() => ((reading = false), (checks = 0))} />
{/if}

{#if automating && data}
  <AutoDialog
    folders={data.folders}
    guard={data.guard}
    {accounts}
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
    onopen={(id) => (play.tap(), (helping = false), (automating = id === 'auto'), (styling = id === 'look'), (measuring = id === 'storage'), (reading = id === 'update'))}
    onclose={() => (helping = false)}
  />
{/if}

{#if graphing && data}
  <GraphDialog {...graphing} {stamp} {accounts} mine={own} onfixed={() => refresh().catch(() => {})} onclose={() => (graphing = undefined)} />
{/if}

{#if measuring}
  <StorageDialog {repos} onclose={() => (measuring = false)} />
{/if}

{#if found}
  <FolderDialog folders={found} onadd={(paths) => run(() => add(paths))} onclose={() => (found = undefined)} />
{/if}

{#if editing && data}
  <AccountDialog account={editing} keys={data.keys} seen={remoteHosts()} onsaved={saved} onclose={() => (editing = undefined)} />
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
  :is(.plate, .many, h1) :global(circle) {
    r: 5px;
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

  h1:has(.hidden) {
    --unlit: transparent;
    display: flex;
    flex-shrink: 0;
    gap: 4px;
  }

  .hidden {
    position: absolute;
    opacity: 0;
  }

  header .field {
    width: 200px;
    min-width: 110px;
    padding-block: 6px;
    border-radius: 999px;
    line-height: 20px;
  }

  .spot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    box-shadow: var(--led);
  }

  .cards {
    display: flex;
    flex: 1;
    gap: 14px;
    min-height: 0;
  }

  .list {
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
    overflow-y: auto;
  }

  aside > :global(*) {
    flex-shrink: 0;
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
    grid: 'letter repo last graph remove tag' / auto minmax(0, 1fr) auto auto auto auto;
    column-gap: 10px;
    align-items: center;
    min-height: 60px;
    padding: 6px 10px 6px 14px;
    border-radius: 11px;
    transition: background-color 180ms ease;
    animation: arrive 240ms var(--ease-out) calc(var(--n) * 14ms) backwards;
  }

  ul[hidden],
  .item[hidden] {
    display: none;
  }

  :is(.as-rows, .as-owners) .item {
    content-visibility: auto;
    contain-intrinsic-height: auto 60px; /* not the width, or rows out of sight stay as wide as the window once was */
  }

  :is(.as-rows, .as-owners) .item:hover {
    background-color: var(--hover);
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
    grid: 'letter repo remove' 1fr 'graph graph graph' auto 'last tag tag' auto / auto minmax(0, 1fr) auto;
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

  .as-cards .last {
    grid-column: 1 / -1;
    margin-right: 136px;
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
    grid: 'repo remove graph tag' auto 'last remove graph tag' 20px / minmax(0, 1fr) auto auto auto;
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
  }

  .remote {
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

  /* The search field needs the room more than its name. */
  @media (max-width: 1000px) {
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

  .pick {
    width: 204px;
    height: 160px;
    margin-top: 16px;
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
  }

  .dots {
    padding-top: 22px;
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

  @media (max-width: 900px) {
    aside {
      width: 286px;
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

    header {
      flex-wrap: wrap;
      padding: 0 0 12px;
    }

    header .field {
      flex: 1 1 110px;
      max-width: 200px;
    }

    h1 {
      padding-left: 4px;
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
      overflow-x: auto;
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
    .pill {
      margin-right: auto;
    }

    /* Leaves room beside it for the assign menu, on a second line. */
    header .field {
      max-width: none;
      flex: 1 1 calc(100% - 176px);
      margin: 0;
    }

    .item {
      --tag-width: 122px;
    }

    :is(.as-rows, .as-owners) .item {
      column-gap: 6px;
      padding: 8px 8px 8px 12px;
    }

    .as-rows .item:has(.split) .letter {
      display: none; /* its room goes to the numbers */
    }

    :is(.as-rows, .as-owners) .item:has(.split) {
      --tag-width: 100px;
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
    .away > main {
      transform: none;
    }

    .item {
      animation: none;
    }
  }
</style>
