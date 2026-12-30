<script lang="ts" module>
  import type { Person } from './message'

  /** `was` is what the last commit said, while you change that. */
  type Draft = { subject: string; body: string; people: Person[]; was?: { id: string; subject: string; body: string; sure: boolean } }

  /** What you wrote and didn't commit yet, by repo. It is still there when you open the window again, or the app. */
  const drafts: Record<string, Draft> = JSON.parse(localStorage.getItem('drafts') ?? '{}')
  function keep(path: string, draft: Draft) {
    drafts[path] = draft
    const full = ({ subject, body, people, was }: Draft) => subject.trim() || body.trim() || people.length || was
    localStorage.setItem('drafts', JSON.stringify(Object.fromEntries(Object.entries(drafts).filter(([, draft]) => full(draft)))))
  }
</script>

<script lang="ts">
  import { tick } from 'svelte'
  import { slide } from 'svelte/transition'
  import { prefersReducedMotion } from 'svelte/motion'
  import { ask } from './ask.svelte'
  import { api, type Account, type Deed, type Item, type Lock, type Of, type Out, type Repo, type Work } from './api'
  import ClashView from './ClashView.svelte'
  import DiffView from './DiffView.svelte'
  import { hues, paint } from './color'
  import { tree } from './folders'
  import Held from './Held.svelte'
  import HuntBox from './HuntBox.svelte'
  import { t, fileCount } from './i18n.svelte'
  import Key from './Key.svelte'
  import { letter } from './keys'
  import { row as fading, smooth } from './leave'
  import Letter from './Letter.svelte'
  import Menu, { openAt, type Choice } from './Menu.svelte'
  import { apart, message } from './message'
  import NameDialog, { type Question } from './NameDialog.svelte'
  import Palette, { type Way } from './Palette.svelte'
  import Seal from './Seal.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'
  import { heavy } from './syntax'
  import Tag from './Tag.svelte'

  /** What isn't in a commit yet, what changed in it, and the box to commit it. */
  let {
    repo,
    work,
    stamp,
    beat,
    accounts,
    mine,
    busy,
    narrow,
    guard,
    locks,
    onlock,
    onact,
    onpush,
    onolder,
    onassign,
    onedit,
    onhistory,
    onblame,
    onstash,
    onpatch,
    onrules,
    onshow,
    onopen,
  }: {
    repo: Repo
    work: Work
    stamp: unknown
    beat: number
    accounts: Account[]
    /** Your own emails. */
    mine: Set<string>
    busy: boolean
    /** The change of a file lies over the list. */
    narrow: boolean
    /** Git refuses commits without an account. */
    guard: boolean
    /** Undefined when nobody can lock files here. */
    locks?: Lock[]
    /** Locks a file, or takes that away again. */
    onlock: (file: string, lock?: Lock) => void
    /** True when it worked. */
    onact: (deed: Deed | (() => Deed), said: string, after?: () => void) => Promise<boolean>
    onpush: () => void
    /** Puts what would be committed in an older commit. */
    onolder: () => void
    onassign: (id: string | null) => void
    onedit: (file: string) => void
    onhistory: (file: string) => void
    onblame: (file: string) => void
    /** Only these files. */
    onstash: (files: string[]) => void
    /** Saves what changed in them as a file. */
    onpatch: (files: string[]) => void
    /** To the lines of .gitignore. */
    onrules: () => void
    /** A commit in the history. */
    onshow: (id: string) => void
    onopen: (url: string) => void
  } = $props()

  type Section = 'clash' | 'staged' | 'changed'
  type Row = { key: string; section: Section; item?: Item; folder?: { path: string; name: string; all: Item[]; shut: boolean }; depth?: number }
  const ROW = 34
  const signs: Record<string, [letter: string, color: string, name: string]> = $derived({
    M: ['M', 'light-dark(#2c67dd, #6ea1ff)', t('Modified')],
    A: ['A', 'light-dark(#12804f, #4fd69c)', t('Added')],
    '?': ['N', 'light-dark(#12804f, #4fd69c)', t('New')],
    D: ['D', 'light-dark(#b3264a, #ff8ba5)', t('Deleted')],
    R: ['R', 'light-dark(#7a43cf, #c39bff)', t('Renamed')],
    C: ['C', 'light-dark(#7a43cf, #c39bff)', t('Copied from another file')],
    T: ['T', 'var(--quiet)', t('Another kind of file')],
  })
  const sign = (item: Item) => (item.kind.length > 1 ? (['!', 'var(--alert)', t('Changed on both sides')] as const) : (signs[item.kind] ?? signs.M))

  let list = $state<HTMLElement>()
  let top = $state(0)
  let height = $state(0)
  let chosen = $state<{ section: Section; path: string }>()
  let open = $state(false) // the change of the file, in a small window
  let some = $state.raw(new Set<string>()) // paths, when more than one is chosen
  let anchor = '' // where a range of them begins
  let folders = $state(localStorage.getItem('folders') === 'true')
  let shut = $state<Record<string, boolean>>({}) // folders that hide what is in them, by section

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const signer = $derived(accounts.find((a) => a.id === repo.signer)) // whose key git puts on it
  let mark = $state<HTMLElement>()
  const staged = $derived(new Set(work.staged.map((i) => i.path)))
  const rows = $derived.by(() => {
    // One that is only in one of the lists keeps its key, so it slides from one to the other.
    const file = (section: Section, item: Item, depth = 0): Row => ({ key: section === 'changed' && staged.has(item.path) ? `${item.path}\n2` : item.path, section, item, depth })
    const list = (section: Section, items: Item[]): Row[] => [
      { key: `${section}\n`, section },
      ...(folders
        ? tree(items, (folder) => shut[`${section}\n${folder}`]).map((leaf): Row => {
            if (leaf.folder === undefined) return file(section, leaf.item, leaf.depth)
            const key = `${section}\n${leaf.folder}`
            return { key, section, depth: leaf.depth, folder: { path: leaf.folder, name: leaf.name, all: leaf.all, shut: !!shut[key] } }
          })
        : items.map((item) => file(section, item))),
    ]
    return [...(work.clash.length ? list('clash', work.clash) : []), ...list('staged', work.staged), ...list('changed', work.changed)]
  })
  const here = $derived(new Set(rows.map((row) => row.key)))
  // svelte-ignore state_referenced_locally
  let old = here // those of the last time, to tell a new row from one that scrolls into sight
  $effect(() => {
    const now = here
    void tick().then(() => (old = now))
  })
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 4))
  // By key, and not from top to bottom: an element that gets another place on the page jumps there and doesn't slide.
  const seen = $derived(rows.slice(first, Math.ceil((top + height) / ROW) + 4).map((row, i) => ({ row, at: first + i })).sort((a, b) => (a.row.key < b.row.key ? -1 : 1)))
  const names = $derived({ clash: t('Conflicts'), staged: t('Staged'), changed: t('Changes') })
  const lists = $derived({ clash: work.clash, staged: work.staged, changed: work.changed })
  const movable = (item: Item) => !item.repo || !item.path.endsWith('/') // a repo that just lies there can't go in a commit
  const paths = (section: Section, items: Item[]) => items.filter(movable).flatMap((i) => (i.from && section === 'staged' ? [i.from, i.path] : [i.path]))

  // The file you look at, also after it went to the other list, or into a folder that is shut. Else the first one.
  const now = $derived.by((): { section: Section; item: Item } | undefined => {
    const order: Section[] = ['clash', 'staged', 'changed']
    const find = (section: Section, path?: string) => {
      const item = lists[section].find((i) => !path || i.path === path)
      return item && { section, item }
    }
    const first = rows.find((r) => r.item) // by folder it is another one
    return (chosen && (find(chosen.section, chosen.path) ?? order.map((s) => find(s, chosen!.path)).find(Boolean))) ?? (first?.item ? { section: first.section, item: first.item } : order.map((s) => find(s)).find(Boolean))
  })
  const at = $derived(rows.findIndex((r) => r.item && r.item === now?.item && r.section === now.section))
  const group = $derived(now && some.size > 1 && some.has(now.item.path) ? lists[now.section].filter((i) => some.has(i.path)) : [])
  const many = $derived(group.length > 1)
  // The tray keeps what it says while it goes away.
  let kept = $state.raw<{ count: number; section: Section }>({ count: 0, section: 'changed' })
  $effect(() => {
    if (many) kept = { count: group.length, section: now!.section }
  })
  const inside = (row: Row) => many && row.section === now?.section && some.has(row.item!.path)
  /** What a key in a row is about: that file, or all that are chosen with it. */
  const about = (row: Row) => (row.folder ? row.folder.all : inside(row) ? group : [row.item!])
  const of = $derived<Of | undefined>(now?.item && now.section !== 'clash' ? { file: now.item.path, from: now.item.from, staged: now.section === 'staged', new: now.item.kind === '?' } : undefined)
  $effect(() => {
    if (!now?.item) open = false
  })

  function choose(row: number, show = true) {
    const { section, item } = rows[row] ?? {}
    if (!section || !item) return
    if (row !== at) play.tick(row % 11)
    chosen = { section, path: item.path }
    some = new Set([item.path])
    anchor = item.path
    if (show) open = true
  }

  /** All from where it began to this row, in one list. */
  function range(row: number) {
    const { section, item } = rows[row]
    const from = rows.findIndex((r) => r.section === section && r.item?.path === anchor)
    if (from < 0 || section !== now?.section) return choose(row, false)
    const next = rows.slice(Math.min(from, row), Math.max(from, row) + 1).flatMap((r) => (r.item ? [r.item.path] : []))
    play.tick(next.length % 11)
    some = new Set(next)
    chosen = { section, path: item!.path }
    sight(row)
  }

  /** The tray and the edges never hide the row you are at. */
  function sight(row: number) {
    const y = row * ROW
    const room = height - (some.size > 1 ? 58 : 0)
    if (list && y < list.scrollTop + ROW) list.scrollTop = y - ROW
    else if (list && y > list.scrollTop + room - ROW * 2) list.scrollTop = y - room + ROW * 2
  }

  function click(event: MouseEvent, row: number) {
    const { section, item } = rows[row]
    if (event.shiftKey) return range(row)
    if (!event.metaKey && !event.ctrlKey) return choose(row)
    if (section !== now?.section) return choose(row, false)
    const next = new Set(some.has(now.item.path) ? some : [now.item.path])
    const on = !next.has(item!.path)
    if (on) next.add(item!.path)
    else if (next.size > 1) next.delete(item!.path)
    play.flip(on)
    some = next
    anchor = item!.path
    chosen = { section, path: on ? item!.path : [...next].at(-1)! }
    tick().then(() => sight(row))
  }

  function move(by: number, more = false) {
    const place = at < 0 ? rows.findIndex((r) => r.section === now?.section && r.folder?.shut && now.item.path.startsWith(`${r.folder.path}/`)) : at
    let next = place + by
    while (rows[next] && !rows[next].item) next += by
    if (!rows[next]) return
    if (more) return range(next)
    choose(next, false)
    sight(next)
  }

  /** Into the commit, or out of it again. */
  function toggle(section: Section, items: Item[]) {
    const files = paths(section, items)
    if (busy || section === 'clash' || !files.length) return
    play.file(section === 'changed')
    onact({ act: section === 'staged' ? 'unstage' : 'stage', files }, '')
  }

  function fold(row: Row) {
    shut[row.key] = !shut[row.key]
    play.folder(!shut[row.key])
  }
  function arrange() {
    folders = !folders
    play.flip(folders)
    localStorage.setItem('folders', `${folders}`)
  }

  async function discard(items: Item[]) {
    const some = items.filter((i) => !i.repo)
    if (!some.length || busy) return
    const question =
      some.length === 1
        ? t('Discard what you changed in {file}? The file as it is now goes to the trash.', { file: some[0].path })
        : t('Discard what you changed in {files}? The files as they are now go to the trash.', { files: fileCount(some.length) })
    if (!(await ask(question, { title: t('Discard changes'), kind: 'warning', okLabel: t('Discard') }))) return
    onact({ act: 'discard', files: some.map((i) => i.path) }, t('Discarded {files}. They are in the trash.', { files: fileCount(some.length) }))
  }

  function onlist(event: KeyboardEvent) {
    if (event.target !== list || !now) return
    if (event.key === 'ArrowDown') move(1, event.shiftKey)
    else if (event.key === 'ArrowUp') move(-1, event.shiftKey)
    else if (event.key === ' ') toggle(now.section, many ? group : [now.item])
    else if (event.key === 'Enter') open = true
    else if ((event.key === 'Backspace' || event.key === 'Delete') && now.section === 'changed') discard(many ? group : [now.item])
    else if (letter(event) === 'a' && (event.metaKey || event.ctrlKey)) some = new Set(lists[now.section].map((i) => i.path))
    else if (event.key === 'Escape' && many) single(), event.stopPropagation()
    else return
    event.preventDefault()
  }
  const single = () => (some = new Set())

  // ---- The menu of a right click

  let spot = $state<HTMLElement>()
  let choices = $state.raw<Choice[]>([])
  function menu(event: MouseEvent, row: Row, n: number) {
    event.preventDefault()
    if (row.item && !inside(row)) choose(n, false)
    choices = offers(row.section, about(row), row.folder?.path)
    if (choices.length) openAt(event, spot)
  }

  function offers(section: Section, items: Item[], folder?: string): Choice[] {
    const [one] = items
    const [n, alone] = [items.length, items.length === 1 && folder === undefined]
    const files = fileCount(n)
    const known = one.kind !== '?' && one.kind !== 'A'
    const ends = one.path.match(/[^/]\.([\p{L}\p{N}_-]+)$/u)?.[1]
    const above = one.path.replace(/\/$/, '').split('/').slice(0, -1).join('/')
    const out = (what: Out, name: string): Choice => ({ icon: 'ignore', label: t('Ignore {name}', { name }), run: () => ignore([what], items, name) })
    return [
      ...(section === 'staged' ? [{ icon: 'less' as const, label: alone ? t('Unstage') : t('Unstage {files}', { files }), run: () => toggle(section, items) }] : []),
      ...(section === 'changed' && items.some(movable) ? [{ icon: 'add' as const, label: alone ? t('Stage') : t('Stage {files}', { files }), run: () => toggle(section, items) }] : []),
      ...(section === 'changed' && items.some((i) => !i.repo) ? [{ icon: 'undo' as const, label: alone ? t('Discard') : t('Discard {files}', { files }), run: () => discard(items) }] : []),
      ...(section !== 'clash' && !work.halfway && items.some((i) => !i.repo) ? [{ icon: 'stash' as const, label: t('Stash {files}', { files }), run: () => stash(section, items) }] : []),
      ...(section !== 'clash' && items.some((i) => !i.repo) ? [{ icon: 'patch' as const, label: t('Save as a patch…'), run: () => onpatch(items.flatMap((i) => (i.repo ? [] : i.from ? [i.from, i.path] : [i.path]))) }] : []),
      ...(alone && !one.repo ? [
        ...(known ? [{ icon: 'blame' as const, label: t('Who wrote each line'), run: () => onblame(one.path) }, { icon: 'history' as const, label: t('History of this file'), run: () => onhistory(one.path) }] : []),
        ...(one.kind !== 'D' ? [{ icon: 'edit' as const, label: t('Open in your editor'), run: () => onedit(one.path) }] : []),
      ] : []),
      ...(alone && !one.repo && known && locks && (held.has(one.path) || heavy(one.path)) ? [{ icon: held.has(one.path) ? 'unlock' as const : 'lock' as const, label: held.has(one.path) ? t('Unlock') : t('Lock it, so everyone sees you work on it'), run: () => onlock(one.path, held.get(one.path)) }] : []),
      ...(alone && !one.repo && section !== 'clash' && one.kind !== 'D' && heavy(one.path) && !(ends && work.lfs.includes(`*.${ends}`)) ? [{ icon: 'archive' as const, label: t('Keep {name} in Git LFS', { name: ends ? `*.${ends}` : one.path }), run: () => big(one.path, ends) }] : []),
      ...(section === 'clash' || one.kind === 'D' ? [] : folder !== undefined ? [out({ folder }, `${folder}/`)] : !alone ? [{ icon: 'ignore' as const, label: t('Ignore {name}', { name: files }), run: () => ignore(items.map((i) => ({ file: i.path })), items, files) }] : [
        out(one.repo ? { folder: one.path.replace(/\/$/, '') } : { file: one.path }, one.path.slice(above ? above.length + 1 : 0)),
        ...(above ? [out({ folder: above }, `${above}/`)] : []),
        ...(ends && !one.repo ? [out({ kind: ends }, `*.${ends}`)] : []),
      ]),
      ...(section === 'clash' || one.kind === 'D' ? [] : [{ icon: 'ignore' as const, label: t('What stays out of git…'), run: onrules }]),
    ]
  }
  const stash = (section: Section, items: Item[]) => onstash(paths(section, items.filter((i) => !i.repo)))

  const held = $derived(new Map(locks?.map((lock) => [lock.path, lock])))
  const big = (file: string, end?: string) => onact({ act: 'big', file, kind: !!end }, t('{name} goes into Git LFS from the next commit on. Older commits stay as they are.', { name: end ? `*.${end}` : file }))

  async function ignore(what: Out[], items: Item[], name: string) {
    const known = items.some((i) => i.kind !== '?' && i.kind !== 'A')
    const question = t('Git has {name} already, so .gitignore alone changes nothing. Take it out of git too? It stays on this computer, but others lose it when they pull.', { name })
    if (known && !(await ask(question, { title: t('Ignore {name}', { name }), kind: 'warning', okLabel: t('Take it out of git') }))) return
    onact({ act: 'ignore', what, untrack: known }, t('{name} is in .gitignore now.', { name }))
  }

  // ---- The commit

  // svelte-ignore state_referenced_locally
  let draft = $state<Draft>(drafts[repo.path] ?? { subject: '', body: '', people: [] })
  let parting = $state(false) // the names of those people slide away, and have their room until then
  let form = $state.raw({ subject: '', body: '', hint: '' }) // how every message here begins
  const amend = $derived(!!draft.was)
  $effect(() => keep(repo.path, $state.snapshot(draft)))
  const blank = () => ({ subject: form.subject, body: form.body, people: [] })
  const untouched = $derived(draft.subject.trim() === form.subject.trim() && draft.body.trim() === form.body.trim())
  // svelte-ignore state_referenced_locally
  api.template(repo.path).then(({ text, hint }) => {
    const [subject, ...body] = text.split('\n')
    const fresh = untouched
    form = { subject, body: body.join('\n').trim(), hint }
    if (fresh && !amend) draft = { ...blank(), people: draft.people }
  }, () => {})
  const fixed = $derived(!work.last)
  // It is about one commit. When another one is the last, what you wrote stays, but not as words for that.
  $effect(() => {
    if (draft.was && (fixed || draft.was.id !== work.head)) leave()
  })
  function leave() {
    const { subject, body, was } = draft
    if (was && subject === was.subject && body === was.body) draft = blank()
    else delete draft.was
  }

  async function change(on: boolean) {
    if (on && work.last?.pushed && !(await ask(t('The last commit is on the host already, and others may have it. After this you have to force push.'), { title: t('Change the last commit'), kind: 'warning', okLabel: t('Change it') }))) return
    play.flip(on)
    if (!on || !work.last) return leave()
    const { subject, body, pushed } = work.last
    const said = apart(body)
    if (untouched) draft = { subject, ...said }
    draft.was = { id: work.head, subject, body: said.body, sure: pushed }
  }

  const count = $derived(work.staged.length || work.changed.length)
  const ready = $derived(!busy && !!draft.subject.trim() && !(untouched && !amend) && (count > 0 || amend) && !(guard && !account))
  let sending = $state(false) // the words stay as they are until git has them
  async function commit(push = false) {
    if (!ready) return
    // Without anything staged it takes all of it, and the button says so.
    if (!work.staged.length && work.changed.length && !amend && !(await onact({ act: 'stage', files: paths('changed', work.changed) }, ''))) return
    play.stamp()
    // Asked for again after a hook said no, it takes the words as they are by then.
    const words = (): Deed => {
      const deed: Deed = { act: 'commit', message: message(draft.subject, draft.body, draft.people), amend }
      return draft.was?.sure ? { act: 'anyway', deed } : deed
    }
    sending = true
    await onact(words, amend ? t('Changed the last commit.') : t('Committed “{subject}”.', { subject: draft.subject.trim() }), () => {
      if (signer && !prefersReducedMotion.current) mark?.animate({ transform: ['translateY(-7px) scale(1.4)', 'scale(0.92)', 'scale(1)'] }, { duration: 280, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' })
      draft = blank()
      if (push) onpush()
    })
    sending = false
  }

  // ---- Who wrote it with you

  let others = $state.raw<Way[]>()
  let naming = $state.raw<Question>()
  const join = (person: Person) => {
    play.file(true)
    draft.people = [...draft.people.filter((p) => p.email.toLowerCase() !== person.email.toLowerCase()), person]
  }
  async function pair() {
    play.tap()
    const known = await api.people(repo.path).catch((): Person[] => [])
    const here = new Set([...mine, repo.email, ...draft.people.map((p) => p.email)].map((email) => email?.toLowerCase()))
    others = known.map((p, i): Way => ({ icon: 'person', label: p.name, kind: p.email, color: paint(hues[i % hues.length], 6), run: () => join(p) })).filter((way) => !here.has(way.kind.toLowerCase()))
  }
  const stranger = (words: string) =>
    (naming = {
      title: t('Who wrote it with you?'),
      note: t('Hosts show both of you on the commit, if this is an email they know.'),
      fields: [{ key: 'name', label: t('Name'), value: words.includes('@') ? '' : words }, { key: 'email', label: t('Email'), value: words.includes('@') ? words : '', hint: 'bo@acme.dev', name: true }],
      ok: t('Add'),
      run: async ({ name, email }) => {
        if (!/^[^\s<>@]+@[^\s<>@]+$/.test(email) || /[<>]/.test(name)) return t('That is no email.')
        join({ name, email })
        return ''
      },
    })

  /** In a small window the keys have no room, so these are only in the menu. */
  const more = (of: Of): Choice[] => [
    ...(of.new || now?.item?.kind === 'A' ? [] : [{ icon: 'blame' as const, label: t('Who wrote each line'), run: () => onblame(of.file) }]),
    ...(narrow
      ? [
          { icon: 'history' as const, label: t('History of this file'), run: () => onhistory(of.file) },
          { icon: 'edit' as const, label: t('Open in your editor'), run: () => onedit(of.file) },
        ]
      : []),
  ]

  const doing = $derived.by(() => {
    const h = work.halfway
    if (!h) return ''
    const names = { ours: h.ours, theirs: h.theirs }
    if (h.what === 'merge') return t('Merging {theirs} into {ours}', names)
    if (h.what === 'squash') return t('Squashing {theirs} into {ours}', names)
    if (h.what === 'rebase') return t('Rebasing {theirs} onto {ours}', names)
    if (h.what === 'tidy') return t('Tidying up {ours}, at “{theirs}”', names)
    if (h.what === 'cherry-pick') return t('Cherry-picking “{theirs}”', names)
    if (h.what === 'revert') return t('Reverting “{theirs}”', names)
    if (h.what === 'stash') return t('The stash clashes with what is here')
    return t('Taking in “{theirs}”', names)
  })
  async function abort() {
    const question = t('Go back to before it began? What you chose or changed since then is lost.')
    if (await ask(question, { title: t('Abort'), kind: 'warning', okLabel: t('Abort') })) onact({ act: 'abort' }, t('Everything is as it was before.'))
  }
</script>

{#snippet does(section: Section, items: Item[], name: string)}
  {#if section === 'staged'}
    <Key icon="less" label={t('Unstage {file}', { file: name })} tone="plain" small disabled={busy} onclick={() => toggle(section, items)} />
  {:else if section === 'changed' && items.some(movable)}
    {#if items.some((i) => !i.repo)}<Key icon="undo" label={t('Discard {file}', { file: name })} tone="plain" small disabled={busy} onclick={() => discard(items)} />{/if}
    <Key icon="add" label={t('Stage {file}', { file: name })} tone="plain" small disabled={busy} onclick={() => toggle(section, items)} />
  {/if}
{/snippet}

{#snippet keys(of: Of)}
  {#if !narrow}
    <Key icon="history" label={t('History of this file')} tone="plain" onclick={() => onhistory(of.file)} />
    <Key icon="edit" label={t('Open in your editor')} tone="plain" onclick={() => onedit(of.file)} />
  {/if}
  <!-- The same two for both lists, so none of them moves when you go from one to the other. -->
  <Key icon="undo" label={t('Discard')} disabled={busy || of.staged || now?.item.repo} onclick={() => now && discard([now.item])} />
  <Key icon={of.staged ? 'less' : 'add'} label={of.staged ? t('Unstage') : t('Stage')} disabled={busy || (!of.staged && now?.item.repo && of.file.endsWith('/'))} onclick={() => now && toggle(now.section, [now.item])} />
  {#if narrow}<Key icon="close" label={t('Back to the files')} tone="plain" onclick={() => (open = false)} />{/if}
{/snippet}

<div class={['changes', { narrow, open }]}>
  <section class="left" inert={narrow && open}>
    <!-- The list keeps the focus and handles the keys. -->
    <div class="pile">
    <div class="list" role="listbox" tabindex="0" aria-multiselectable="true" aria-label={t('Changes')} aria-activedescendant={at < 0 ? undefined : `file-${at}`} bind:this={list} bind:clientHeight={height} onscroll={() => (top = list!.scrollTop)} onkeydown={onlist}>
      <div class="all" style:height="{rows.length * ROW + (many ? 58 : 0)}px" style:--row="{ROW}px">
        {#if at >= 0}<span class="glow" style:transform="translateY({at * ROW}px)"></span>{/if}
        {#each seen as { row, at: n } (row.key)}
          {#if row.item}
            {const item = $derived(row.item)}
            {const [letter, color, name] = $derived(sign(item))}
            {const cut = $derived(item.path.replace(/\/$/, '').lastIndexOf('/') + 1)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
            <div id="file-{n}" class="file" role="option" in:fading|global={() => !old.has(row.key)} out:fading|global={() => !here.has(row.key)} aria-selected={n === at || inside(row)} title="{name} · {item.path}" style:transform="translateY({n * ROW}px)" style:--depth={row.depth} onclick={(e) => click(e, n)} ondblclick={(e) => e.metaKey || e.ctrlKey || e.shiftKey || toggle(row.section, [item])} oncontextmenu={(e) => menu(e, row, n)}>
              <Letter label={letter} {color} size={15} />
              <span class="path"><strong>{item.path.slice(cut)}</strong>{#if !folders}<span>{item.path.slice(0, cut)}</span>{/if}</span>
              {const lock = $derived(held.get(item.path))}
              {#if lock}<Held {lock} />{/if}
              <!-- Double clicks on these would do it twice. -->
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <span class="keys" onclick={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()}>
                {@render does(row.section, about(row), inside(row) ? fileCount(group.length) : item.path)}
              </span>
            </div>
          {:else if row.folder}
            {const { path, name, all, shut } = $derived(row.folder)}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="file folder" in:fading|global={() => !old.has(row.key)} out:fading|global={() => !here.has(row.key)} title={path} style:transform="translateY({n * ROW}px)" style:--depth={row.depth} oncontextmenu={(e) => menu(e, row, n)}>
              <button class="fold" aria-expanded={!shut} onclick={() => fold(row)}><i></i><Stroke name="folder" size={17} /><span class="path"><strong>{name}</strong><span>{all.length}</span></span></button>
              <span class="keys">{@render does(row.section, all, `${path}/`)}</span>
            </div>
          {:else}
            <div class={['head', row.section]} style:transform="translateY({n * ROW}px)">
              <h3>{names[row.section]}</h3><span class="many">{lists[row.section].length}</span>
              {#if !n}<Key icon={folders ? 'list' : 'folders'} label={folders ? t('Show as one list') : t('Show by folder')} tone="plain" small onclick={arrange} />{/if}
              {#if row.section === 'staged'}
                <span class={['all-of', { idle: !work.staged.length }]} inert={!work.staged.length}><Key icon="less" label={t('Unstage all')} tone="plain" small disabled={busy} onclick={() => toggle('staged', work.staged)} /></span>
              {:else if row.section === 'changed'}
                <span class={['all-of', { idle: !work.changed.length }]} inert={!work.changed.length}>
                  <Key icon="undo" label={t('Discard all')} tone="plain" small disabled={busy} onclick={() => discard(work.changed)} />
                  <Key icon="add" label={t('Stage all')} tone="plain" small disabled={busy} onclick={() => toggle('changed', work.changed)} />
                </span>
              {/if}
            </div>
          {/if}
        {/each}
      </div>
      {#if !work.staged.length && !work.changed.length && !work.clash.length}
        <p class="none">{work.head ? t('Everything is in a commit.') : t('No files here yet.')}</p>
      {/if}
    </div>
    <span class="spot" bind:this={spot}><Menu {choices} label={t('What to do with it')} unseen /></span>
    <!-- What you do with all that are chosen. It comes up over the end of the list. -->
    <div class={['tray', { up: many }]} inert={!many}>
      <span class="screen" role="status" aria-label={fileCount(kept.count)}>{#each `${kept.count}` as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={14} />{/each}</span>
      <span class="files" aria-hidden="true">{fileCount(kept.count).replace(/[\d,]+ ?/, '')}</span>
      {#if kept.section === 'staged'}
        <Key icon="less" label={t('Unstage {files}', { files: fileCount(kept.count) })} disabled={busy} onclick={() => toggle('staged', group)} />
      {:else if kept.section === 'changed'}
        <Key icon="undo" label={t('Discard {files}', { files: fileCount(kept.count) })} disabled={busy} onclick={() => discard(group)} />
        <Key icon="add" label={t('Stage {files}', { files: fileCount(kept.count) })} disabled={busy} onclick={() => toggle('changed', group)} />
      {/if}
      {#if kept.section !== 'clash'}<Key icon="stash" label={t('Stash {files}', { files: fileCount(kept.count) })} disabled={busy || !!work.halfway} onclick={() => stash(kept.section, group)} />{/if}
      <Key icon="close" label={t('Choose only one')} tone="plain" onclick={() => (single(), list?.focus())} />
    </div>
    </div>

    <div class={['box', { free: work.no_lfs || work.halfway?.what === 'bisect' || draft.people.length || parting || form.body || form.hint, said: draft.body || form.hint }]}>
      {#if work.no_lfs}<p class="lfs">{t('This repo keeps big files in Git LFS, which is not on this computer.')} <button onclick={() => onopen('https://git-lfs.com')}>{t('Get Git LFS')}</button></p>{/if}
      {#if work.halfway?.what === 'bisect'}
        <HuntBox {work} {busy} {onact} {onshow} />
      {:else if work.halfway}
        <strong class="doing appears">{doing}{#if work.halfway.of > 1}<span>{t('{done} of {total}', { done: work.halfway.at, total: work.halfway.of })}</span>{/if}</strong>
        <p class="appears">{work.clash.length
            ? work.clash.length === 1 ? t('1 file changed on both sides. Choose what stays in it.') : t('{n} files changed on both sides. Choose what stays in them.', { n: work.clash.length })
            : t('Every conflict is resolved. Go on to finish it.')}</p>
        <div class="row end appears">
          {#if work.halfway.abort}<button class="button" disabled={busy} onclick={abort}>{t('Abort')}</button>{/if}
          {#if work.halfway.what !== 'stash'}
            <button class="button main" disabled={busy || work.clash.length > 0} onclick={() => onact({ act: 'continue' }, ['merge', 'squash'].includes(work.halfway!.what) ? t('Merged.') : t('Done.'))}>{t('Continue')}</button>
          {/if}
        </div>
      {:else}
        <div class="row who appears">
          <Tag repo={repo.name} {accounts} {account} onpick={onassign} />
          <span title={work.halfway ? '' : repo.email}>{repo.email || t('No email yet')}</span>
          <i class={{ on: signer }} title={signer && t("This commit is signed with {label}'s key", { label: signer.label })} bind:this={mark}>{#if signer ?? account}<Seal label={(signer ?? account)!.label} color={(signer ?? account)!.color} size={28} />{/if}</i>
        </div>
        <input class="field" placeholder={t('What does this commit do?')} aria-label={t('What does this commit do?')} autocomplete="off" readonly={sending} bind:value={draft.subject} onkeydown={(e) => e.key === 'Enter' && !e.isComposing && (e.metaKey || e.ctrlKey ? commit() : e.currentTarget.nextElementSibling instanceof HTMLElement && e.currentTarget.nextElementSibling.focus())} />
        <textarea class="field" rows="2" placeholder={form.hint || t('Why, if it needs saying')} aria-label={t('Description')} readonly={sending} bind:value={draft.body} onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && (e.preventDefault(), commit())}></textarea>
        {#if draft.people.length}
          <ul class="with" aria-label={t('Written with')} transition:slide={smooth} onoutrostart={() => (parting = true)} onintrostart={() => (parting = false)} onoutroend={() => (parting = false)}>
            {#each draft.people as { name, email } (email)}
              <li><button title={email} aria-label={t('Written with {name}. Take that away', { name })} onclick={() => (play.file(false), (draft.people = draft.people.filter((p) => p.email !== email)))}><Letter label={name} color="var(--lamp)" size={15} /><span>{name}</span><svg viewBox="0 0 10 10" width="9" height="9" aria-hidden="true"><path d="M2 2l6 6M8 2L2 8" /></svg></button></li>
            {/each}
          </ul>
        {/if}
        <div class="row amend" title={work.last?.subject}>
          <span id="amend">{t('Change the last commit')}<small>{!work.last ? t('There is none yet') : work.last.pushed ? t('It is pushed, so you would force push after') : work.last.subject}</small></span>
          <Key icon="into" label={t('Put it in an older commit')} tone="plain" small disabled={busy || !count || fixed || amend || !work.branch} onclick={onolder} />
          <button class="toggle" role="switch" aria-checked={amend} aria-labelledby="amend" disabled={fixed} onclick={() => change(!amend)}></button>
        </div>
        <div class="row">
          <button class="button main go" disabled={!ready} onclick={() => commit()}>
            {amend ? t('Amend') : work.staged.length || !count ? t('Commit {files}', { files: fileCount(work.staged.length) }) : t('Stage all and commit')}
          </button>
          <Key icon="person" label={t('Somebody wrote it with you')} onclick={pair} />
          <Key icon="push" label={amend ? t('Amend and push') : t('Commit and push')} disabled={!ready || !repo.remote || !account} onclick={() => commit(true)} />
        </div>
      {/if}
    </div>
  </section>

  <section class="right" inert={narrow && !open}>
    {#if now?.section === 'clash' && work.halfway}
      <ClashView path={repo.path} file={now?.item?.path ?? ''} halfway={work.halfway} stamp={`${stamp} ${beat}`} {busy} {onact} onedit={() => now?.item && onedit(now.item.path)} onback={narrow ? () => (open = false) : undefined} />
    {:else}
      <DiffView path={repo.path} {of} {stamp} {beat} {busy} empty={count ? t('Choose a file to see what changed.') : t('What you change in your editor shows up here.')} {onact} {more} {keys} />
    {/if}
  </section>
  {#if others}<Palette ways={others} label={t('Who wrote it with you?')} ask={t('Who wrote it with you?')} rest={{ icon: 'add', label: t('Somebody else…'), kind: '', run: stranger }} onclose={() => (others = undefined)} />{/if}
  {#if naming}<NameDialog question={naming} onclose={() => (naming = undefined)} />{/if}
</div>

<style>
  .changes {
    position: relative;
    display: grid;
    grid-template-columns: minmax(270px, 340px) minmax(0, 1fr);
    gap: 14px;
    height: 100%;
    min-height: 0;
  }

  .left {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
    min-height: 0;
  }

  .right {
    min-width: 0;
    min-height: 0;
  }

  .pile {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .lfs {
    padding: 9px 13px 10px;
    border-radius: 12px;
    background: var(--alert-well);
    color: var(--alert-text);
    font-size: 13px;
    line-height: 18px;
  }

  .lfs button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font-weight: 600;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .spot {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .spot :global(.list) {
    pointer-events: auto;
  }

  .list {
    position: relative;
    height: 100%;
    padding: 6px 0 6px 6px;
    overflow: hidden auto;
    scrollbar-gutter: stable; /* so the keys stay where they are when it gets longer */
    border-radius: 14px;
    outline-offset: -2px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  /* Clipped, as WebKit counts rows that are still on their way as height, and later scrolls back. That closes a menu. */
  .all {
    position: relative;
    overflow: clip;
  }

  .glow,
  .file,
  .head {
    position: absolute;
    right: 0;
    left: 0;
    height: var(--row);
    border-radius: 10px;
  }

  .glow {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 26%, transparent), color-mix(in oklab, var(--lamp) 9%, transparent) 80%);
  }

  .file {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 0 6px 0 calc(10px + var(--depth, 0) * 15px);
  }

  /* A thin line down from every folder it is in. */
  .file::before {
    content: '';
    position: absolute;
    inset: 0 auto 0 18px;
    width: calc(var(--depth, 0) * 15px);
    background: repeating-linear-gradient(90deg, var(--line) 0 1px, transparent 1px 15px);
    opacity: 0.6;
    pointer-events: none;
  }

  .folder {
    padding-left: 0;
  }

  .fold {
    display: flex;
    flex: 1;
    gap: 7px;
    align-items: center;
    min-width: 0;
    height: 100%;
    padding: 0 0 0 calc(10px + var(--depth, 0) * 15px);
    border: 0;
    border-radius: inherit;
    outline-offset: -2px;
    background: none;
    text-align: left;
  }

  .fold :global(svg) {
    flex-shrink: 0;
    color: var(--quiet);
  }

  .fold i {
    flex-shrink: 0;
    width: 6px;
    height: 6px;
    margin: 0 2px 0 3px;
    border: solid var(--quiet);
    border-width: 0 1.6px 1.6px 0;
    transform: translateY(-1px) rotate(45deg);
    transition: transform 200ms var(--ease-out);
  }

  .fold[aria-expanded='false'] i {
    transform: translateX(-2px) rotate(-45deg);
  }

  /* Those that are chosen too, beside the one you look at. */
  .file[aria-selected='true'] {
    background: color-mix(in oklab, var(--lamp) 15%, transparent);
  }

  .file:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  .path {
    display: flex;
    flex: 1;
    gap: 7px;
    align-items: baseline;
    min-width: 0;
    white-space: nowrap;
  }

  .path strong {
    flex-shrink: 1;
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
  }

  .path span {
    flex: 1 4 0;
    overflow: hidden;
    color: var(--quiet);
    font-size: 12.5px;
    text-overflow: ellipsis;
  }

  /* They show up where nothing was, so nothing makes room for them. */
  .keys {
    display: flex;
    gap: 2px;
    margin-left: -54px;
    opacity: 0;
    transition: opacity 120ms ease;
  }

  .file:is(:hover, [aria-selected='true']) .keys,
  .keys:focus-within {
    margin-left: 0;
    opacity: 1;
  }

  .tray {
    position: absolute;
    right: 8px;
    bottom: 8px;
    left: 8px;
    display: flex;
    gap: 6px;
    align-items: center;
    height: 50px;
    padding: 0 7px 0 9px;
    border-radius: 15px;
    background: var(--card) var(--sheen);
    box-shadow: var(--float);
    opacity: 0;
    transform: scale(0.94);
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
    padding: 6px 7px;
    border-radius: 8px;
  }

  .files {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    white-space: nowrap;
  }

  .head {
    display: flex;
    gap: 7px;
    align-items: center;
    padding: 0 6px 0 10px;
  }

  .all-of {
    display: flex;
    gap: 7px;
    transition: opacity 160ms ease;
  }

  h3 {
    margin: 0;
    font-size: 12.5px;
    font-weight: 600;
  }

  .clash h3 {
    color: var(--alert-text);
  }

  .many {
    flex: 1;
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  .none {
    position: absolute;
    inset: 90px 20px 20px;
    display: grid;
    place-items: center;
    color: var(--quiet);
    text-align: center;
  }

  /* As tall for every state, so the list above it never jumps. */
  .box {
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    gap: 9px;
    height: 250px;
  }

  /* As tall as what is in it. */
  .free {
    height: auto;
  }

  .free textarea {
    flex: 0 0 62px;
  }

  /* Those who wrote it with you. A click takes one away. */
  .with {
    display: flex;
    flex-shrink: 0;
    flex-wrap: wrap;
    gap: 7px;
    max-height: 66px;
    margin: 0 -4px;
    padding: 2px 4px;
    overflow: hidden auto;
    list-style: none;
  }

  .with li {
    min-width: 0;
    max-width: 100%;
    animation: pop 220ms var(--ease-out);
  }

  .with button {
    display: flex;
    gap: 7px;
    align-items: center;
    max-width: 100%;
    height: 28px;
    padding: 0 10px 0 8px;
    border: 0;
    border-radius: 14px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    font-size: 13.5px;
    font-weight: 500;
  }

  .with button:hover {
    background-color: var(--tile-hover);
  }

  .with button:active {
    box-shadow: var(--pressed);
  }

  .with span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .with path {
    fill: none;
    stroke: var(--quiet);
    stroke-linecap: round;
    stroke-width: 1.6;
  }

  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.8);
    }
  }

  .row {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  /* The wax that goes on this commit. */
  .who > i {
    flex-shrink: 0;
    margin-left: auto;
    opacity: 0;
    transform: translateY(-7px) scale(1.2);
    transform-origin: 100% 50%; /* or the row is wider than its box */
    transition: opacity 160ms var(--ease-out), transform 220ms var(--ease-out);
  }

  .who > .on {
    opacity: 1;
    transform: none;
  }

  .who > span {
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  textarea {
    flex: 1;
    min-height: 0;
    color: inherit;
    font: inherit;
    resize: none;
  }

  .amend {
    justify-content: space-between;
  }

  .amend > span {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 18px;
  }

  small {
    overflow: hidden;
    color: var(--quiet);
    font-size: 12.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .amend .toggle:disabled {
    opacity: 0.45;
  }

  .go {
    flex: 1;
    height: 36px;
  }

  .doing {
    display: flex;
    gap: 10px;
    justify-content: space-between;
    font-size: 16px;
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  .doing span,
  .box p:not(.lfs) {
    color: var(--quiet);
    font-weight: 400;
  }

  .end {
    justify-content: flex-end;
    margin-top: auto;
  }

  /* The change of a file slides over the list. */
  .narrow {
    display: block;
    height: calc(100% + 8px);
    margin: -4px; /* room for the ring of what has the focus */
    overflow: hidden;
  }

  .narrow > section {
    position: absolute;
    inset: 0;
    padding: 4px;
  }

  .narrow .right {
    padding-inline: 5px;
    visibility: hidden;
    background: var(--card);
    transform: translateX(102%);
    transition: transform 320ms var(--ease-out), visibility 0s 320ms;
  }

  .narrow.open .right {
    visibility: visible;
    transform: none;
    transition: transform 320ms var(--ease-out);
  }

  @media (prefers-reduced-motion: reduce) {
    .with li {
      animation: none;
    }

    .tray,
    .fold i {
      transition: none;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .file,
    .head,
    .glow {
      transition: transform 240ms cubic-bezier(0.4, 0, 0.2, 1);
    }
  }

  @media (max-height: 620px) {
    .box:not(.free) {
      height: 178px;
    }

    .box:not(.said) textarea {
      display: none;
    }

    .free textarea {
      flex-basis: 44px;
    }

    .with {
      flex-wrap: nowrap;
      overflow: auto hidden;
      scrollbar-width: none;
    }

    .with li {
      flex-shrink: 0;
      max-width: 60%;
    }
  }
</style>
