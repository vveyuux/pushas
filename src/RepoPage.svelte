<script lang="ts">
  import { open, save } from '@tauri-apps/plugin-dialog'
  import { tick, untrack } from 'svelte'
  import { ask } from './ask.svelte'
  import { api, type Account, type Act, type Coming, type Commit, type Deed, type Been, type Finished, type Lock, type Refs, type Repo, type Stash, type Step, type Tone, type Work } from './api'
  import BlameView from './BlameView.svelte'
  import Changes from './Changes.svelte'
  import CleanDialog from './CleanDialog.svelte'
  import CompareView, { type Ends } from './CompareView.svelte'
  import EditorDialog from './EditorDialog.svelte'
  import FilesView from './FilesView.svelte'
  import ForceDialog from './ForceDialog.svelte'
  import History from './History.svelte'
  import { hostName, page } from './hosts'
  import { answer, commitCount, fileCount, kindOf, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { hold } from './leave'
  import type { Ref } from './graph'
  import Menu, { groups, type Choice } from './Menu.svelte'
  import MergeDialog from './MergeDialog.svelte'
  import NameDialog, { type Question } from './NameDialog.svelte'
  import Picker from './Picker.svelte'
  import PlacesView from './PlacesView.svelte'
  import RefsList, { type Thing, type What } from './Refs.svelte'
  import ResetDialog from './ResetDialog.svelte'
  import Segments from './Segments.svelte'
  import IgnoreDialog from './IgnoreDialog.svelte'
  import OnlyDialog from './OnlyDialog.svelte'
  import Palette, { type Way } from './Palette.svelte'
  import { play } from './sound.svelte'
  import StashView from './StashView.svelte'
  import Stroke from './Stroke.svelte'
  import TidyView, { type Start } from './TidyView.svelte'

  type Sync = 'fetch' | 'pull' | 'push'
  type Goto = { tab?: 'changes' | 'history'; day?: string; wrong?: number }
  /** All of one repo: what you changed, its history, and its branches, tags and stashes beside that. A tab of a `RepoWindow`. */
  let {
    repo,
    front,
    goto,
    stamp: latest,
    accounts,
    mine,
    guard,
    syncing,
    onsync,
    onsay,
    onfail,
    onassign,
    onpublish,
    onopen,
    onreveal,
    onvisit,
    onfixed,
    onfind,
  }: {
    repo: Repo
    tab?: 'changes' | 'history'
    /** Behind another tab it does nothing until you are back. */
    front: boolean
    /** Where to begin, and a new one goes there when it is open already. */
    goto?: Goto
    stamp: string
    accounts: Account[]
    mine: Set<string>
    guard: boolean
    syncing?: Sync
    /** Settles when it is over, however it went. */
    onsync: (what: Sync) => Promise<unknown>
    /** `bad` is a warning, and stays until you close it. `ask` comes up where you pressed. */
    onsay: (text: string, act?: Act, tone?: Tone) => void
    onfail: (error: unknown, again: () => void) => void
    onassign: (id: string | null) => void
    onpublish: () => void
    onopen: (url: string) => void
    onreveal: (path: string) => void
    /** Opens another folder of this repo, or a repo inside it, in this window. */
    onvisit: (path: string, inside: boolean) => void
    onfixed: () => void
    /** The window to find a command in. */
    onfind: () => void
  } = $props()

  // svelte-ignore state_referenced_locally
  const { tab: start, day, wrong = 0 } = goto ?? {}
  // Without a place to begin it is what you changed, or the history when that is nothing. Only `work` knows, and nothing shows before that is here.
  let placed = $state(!!(start || day || wrong))
  let tab = $state<'changes' | 'history' | 'stash' | 'tidy' | 'blame' | 'compare' | 'places' | 'files'>(start ?? 'history')
  // svelte-ignore state_referenced_locally
  let stamp = $state(latest)
  $effect(() => {
    if (front) stamp = latest
  })
  // svelte-ignore state_referenced_locally
  let went = goto
  $effect(() => {
    if (!goto || goto === went) return
    went = goto
    if (goto.wrong || goto.day) (tab = 'history'), begun++ // it begins at another commit
    else if (goto.tab) tab = goto.tab
  })
  let begun = $state(0)
  let work = $state.raw<Work>()
  let refs = $state.raw<Refs>()
  let locks = $state.raw<Lock[]>() // none when nobody can lock files here
  let error = $state('')
  const ready = $derived(!!work || !!error)
  let busy = $state(false)
  let beat = $state(0) // how often it looked at the files
  let goal = $state.raw<{ id?: string; file?: string }>()
  let kept = $state.raw<Stash>()
  let tidying = $state.raw<Start>({}) // where the cards begin
  let blaming = $state.raw<{ file: string; commit?: string; from: 'changes' | 'history' | 'files' }>({ file: '', from: 'changes' })
  let looking = $state.raw<{ ref: string; name: string }>() // whose files are shown
  let ends = $state.raw<Ends>() // what is compared
  let forcing = $state(false)
  let ruling = $state(false) // the lines of .gitignore
  let fewer = $state(false) // which folders are here
  let done = $state.raw<Finished[]>() // branches that can go
  let swept = $state.raw<string[]>(JSON.parse(localStorage.getItem('swept') ?? '[]')) // the last commits of those that were gone on the host the last time
  let question = $state.raw<Question>()
  let resetting = $state.raw<{ commit: Commit; count: number; pushed: number }>()
  let olders = $state.raw<Way[]>() // commits that can still take something in
  let merging = $state.raw<{ full: string; name: string; coming: Coming }>()
  let width = $state(0)
  let whole = $state<HTMLElement>()
  let aside = $state(false) // the branches, over the rest in a small window
  // svelte-ignore state_referenced_locally
  let been = $state({ changes: start === 'changes', history: placed && start !== 'changes' }) // the tabs that are made already

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const narrow = $derived(width > 0 && width < 760)
  /** The one of the two views that a special one belongs to. */
  const under = $derived<'changes' | 'history'>(tab === 'stash' ? 'changes' : tab === 'tidy' || tab === 'compare' || tab === 'places' || tab === 'files' || (tab === 'blame' && blaming.from === 'files') ? 'history' : tab === 'blame' ? (blaming.from as 'changes' | 'history') : tab)
  const slim = $derived(width > 0 && width < 940)
  const small = $derived(width > 0 && width < 520)
  const changes = $derived(work ? new Set([...work.staged, ...work.changed, ...work.clash].map((i) => i.path)).size : 0)
  const gone = $derived(refs?.branches.filter((b) => b.gone && b.name !== work?.branch).map((b) => b.id) ?? [])
  const home = $derived(refs?.remotes.find((r) => r.name === 'origin') ?? refs?.remotes[0])
  const web = $derived(repo.remote && /^[\w.-]+\.\w+\//.test(repo.remote) ? repo.remote : '')

  const fresh = <T,>(next: T, now: T) => (JSON.stringify(next) === JSON.stringify(now) ? now : next)
  let reading: Promise<void> | undefined
  const read = () =>
    (reading ??= (async () => {
      try {
        const [now, names] = await Promise.all([api.work(repo.path), api.refs(repo.path)])
        ;[work, refs, error] = [fresh(now, work), fresh(names, refs), '']
        beat++
        if (!placed && (changes || now.halfway)) tab = 'changes'
        placed = true
      } catch (e) {
        error = answer(String(e))
      }
    })().finally(() => (reading = undefined)))

  // Nothing tells when someone types in an editor, so it looks again and again. Less often in a repo that takes long.
  $effect(() => {
    if (!front) return
    let timer: ReturnType<typeof setTimeout>
    let over = false
    const look = async () => {
      const from = performance.now()
      if (!document.hidden && !busy) await read()
      if (!over) timer = setTimeout(look, Math.max(1500, (performance.now() - from) * 10))
    }
    untrack(look)
    return () => ((over = true), clearTimeout(timer))
  })
  // A commit or fetch from outside.
  $effect(() => {
    void stamp
    untrack(() => void (busy || read()))
  })
  // Who locked what is only on the host. It comes when you open a repo with big files, and with what is new there.
  const locking = $derived(!!work?.lfs.length && !work.no_lfs && !!account && !!web)
  let asked = 0
  const readLocks = async () => {
    asked = Date.now()
    if (locking) locks = await api.locks(repo.path).catch(() => locks)
    else locks = undefined
  }
  $effect(() => {
    void [stamp, locking]
    if (front) untrack(() => (locking !== !!locks || Date.now() - asked > 60_000) && void readLocks())
  })
  async function lock(file: string, lock?: Lock) {
    const name = file.split('/').at(-1)!
    if (!lock) return far(() => api.lockFile(repo.path, file).then(readLocks), t('{name} is locked. Everyone sees that you work on it.', { name }))
    if (!lock.mine && !(await sure(t('{who} locked {name} to work on it alone. Take the lock away only when they know.', { who: lock.who, name }), t('Unlock {name}?', { name }), t('Unlock')))) return
    void far(() => api.unlockFile(repo.path, lock, !lock.mine).then(readLocks), t('{name} is free again.', { name }))
  }
  /** What you press in a message can come while the last thing isn't over. Then it waits for that. */
  const calm = async () => {
    while (busy || syncing) await new Promise((done) => setTimeout(done, 30))
  }
  const say = (text: string, act?: Act, tone?: Tone) => onsay(text, act && { ...act, run: async () => (await calm(), act.run()) }, tone)
  const fail = (e: unknown, again: () => void) => onfail(e, async () => (await calm(), again()))

  $effect(() => {
    if (kept && refs && !refs.stashes.some((s) => s.id === kept!.id)) {
      if (tab === 'stash') tab = 'changes'
      kept = undefined
    }
  })
  $effect(() => {
    if (placed && (tab === 'changes' || tab === 'history')) been[tab] = true
  })
  // It fades in when it has something to show, and so does each of its views. One that wasn't there before is made in between, so not before `tick`.
  $effect(() => {
    void [tab, looking]
    if (ready) void tick().then(() => whole && hold(whole.parentElement!))
  })

  // What you chose in the branches would be behind them.
  $effect(() => {
    void [tab, looking, ends, tidying]
    aside = false
  })
  $effect(() => {
    if (tab !== 'files' && !(tab === 'blame' && blaming.from === 'files')) looking = undefined
  })

  const now = (deed: Deed | (() => Deed)) => (typeof deed === 'function' ? deed() : deed)
  /** What comes `after` it also does when it only works the second time. */
  async function act(what: Deed | (() => Deed), said = '', after?: () => void): Promise<boolean> {
    if (busy) return false
    busy = true
    let done = false
    try {
      const { undo, clash, left } = await api.act(repo.path, now(what))
      done = true
      if (clash) {
        tab = 'changes'
        play.fail()
        say(t('Both sides changed the same lines. Choose what stays.'))
      } else if (left) {
        const [id, n] = left
        play.success()
        say(`${said} ${t('No branch has the {commits} you left.', { commits: commitCount(n) })}`, { label: t('Keep them in a branch'), run: () => newBranch(id) }, 'ask')
      } else if (said) {
        play.success()
        say(said, undo ? { label: t('Undo'), run: () => act(undo, t('It is back.')) } : undefined)
      }
    } catch (e) {
      trouble(e, what, said, after)
    }
    await reading
    await read()
    busy = false
    if (done) after?.()
    return done
  }

  function trouble(e: unknown, deed: Deed | (() => Deed), said: string, after?: () => void) {
    const kind = kindOf(e)
    const tell = (label: string, run: () => void) => say(answer(String(e)), { label, run }, 'bad')
    if (kind === 'dirty') return tell(t('Stash and try again'), async () => (await act({ act: 'stash', message: '' })) && act(deed, said, after))
    if (kind === 'pushed') return anyway(answer(String(e)), deed, said, after)
    if (kind === 'check') return tell(t('Commit without the check'), () => act(() => ({ act: 'unchecked', deed: now(deed) }), said, after))
    if (kind === 'halfway' || kind === 'marks') return tell(t('Show it'), () => (tab = 'changes'))
    fail(e, () => act(deed, said, after))
  }

  const there = $derived(hostName(repo.remote?.split('/')[0] ?? ''))
  /** Changes commits that are on the host. Only a force push brings that there. */
  async function anyway(why: string, deed: Deed | (() => Deed), said: string, after?: () => void) {
    const text = t('After this you have to force push, and everyone who has them has to get yours. PushAs shows you what goes before that.')
    if (await sure(`${why} ${text}`, t('Change commits on {host}?', { host: there }), t('Change them'))) act(() => ({ act: 'anyway', deed: now(deed) }), said, after)
  }

  function tidy(next: Start = {}) {
    tidying = next
    tab = 'tidy'
  }
  function files(ref: string, name: string) {
    looking = { ref, name }
    tab = 'files'
  }
  function blame(file: string, commit?: string, from: typeof blaming.from = commit ? 'history' : 'changes') {
    blaming = { file, commit, from }
    tab = 'blame'
  }
  function compare(next: Ends) {
    ends = next
    tab = 'compare'
  }
  async function tidied(steps: Step[], pushed: boolean, was: number, now: number) {
    const deed: Deed = { act: 'rewrite', steps }
    const done = await act(pushed ? { act: 'anyway', deed } : deed, was === now ? t('Your commits are tidy.') : t('{was} are {now} now.', { was: commitCount(was), now }))
    if (done && tab === 'tidy') tab = 'history'
    return done && work?.halfway ? undefined : done
  }

  async function replaced(count: number, undo: () => Promise<void>) {
    say(t('Pushed {commits} of {name}.', { commits: commitCount(count), name: repo.name }), { label: t('Undo'), run: () => far(undo, t('{host} has the old commits again. Yours are still here.', { host: there })) })
    await reading
    await read()
  }

  /** A window that asks for something shows what went wrong itself. */
  const tried = (deed: (values: Record<string, string>, on: boolean) => Deed, said: (values: Record<string, string>) => string) => async (values: Record<string, string>, on: boolean) => {
    try {
      const { undo } = await api.act(repo.path, deed(values, on))
      play.success()
      say(said(values), undo ? { label: t('Undo'), run: () => act(undo, t('It is back.')) } : undefined)
      await reading
      await read()
      return ''
    } catch (e) {
      return answer(String(e))
    }
  }

  function newBranch(at: string, from = '', name = '') {
    question = {
      title: t('New branch'),
      note: from ? t('It starts from {name}.', { name: from }) : undefined,
      fields: [{ key: 'name', label: t('Name'), value: name, hint: 'feature/login', name: true }],
      toggle: { key: 'switch', label: t('Switch to it'), on: true },
      ok: t('Create branch'),
      run: tried(({ name }, on) => ({ act: 'branch', name, at, switch: on }), ({ name }) => t('{name} is ready.', { name })),
    }
  }
  function newTag(at: string, from = '') {
    question = {
      title: t('New tag'),
      note: from ? t('On “{name}”.', { name: from }) : t('On the last commit of the branch you are on.'),
      fields: [{ key: 'name', label: t('Name'), hint: 'v1.0.0', name: true }, { key: 'message', label: t('Message'), optional: true }],
      ok: t('Create tag'),
      run: tried(({ name, message }) => ({ act: 'tag', name, at, message }), ({ name }) => t('{name} is ready.', { name })),
    }
  }
  /** Without files it takes all of them. */
  function newStash(files: string[] = []) {
    if (!changes) return say(t('There is nothing to stash.'), undefined, 'ask')
    question = {
      title: t('Stash {files}', { files: fileCount(files.length || changes) }),
      note: files.length ? t('Puts only what you changed in them aside. You get it back from Stashes.') : t('Puts everything you changed aside, new files too. You get it back from Stashes.'),
      fields: [{ key: 'message', label: t('Message'), optional: true }],
      ok: t('Stash'),
      run: tried(({ message }) => ({ act: 'stash', message, files }), () => t('Your changes are in the stash.')),
    }
  }
  function editRemote(name = '', url = '') {
    question = {
      title: name ? t('Edit remote') : t('Add remote'),
      fields: [{ key: 'to', label: t('Name'), value: name || (refs?.remotes.length ? '' : 'origin'), hint: 'upstream', name: true }, { key: 'url', label: t('Link'), value: url, hint: `git@${account?.host ?? 'github.com'}:ann/shop.git`, name: true }],
      ok: name ? t('Save') : t('Add remote'),
      run: tried(({ to, url }) => ({ act: 'remote', name, to, url }), ({ to }) => t('{name} is ready.', { name: to })),
    }
  }
  const beside = (name: string) => repo.path.replace(/[^\\/]+$/, '') + name
  const folderOf = (branch: string) => `${repo.path.split(/[\\/]/).at(-1)}-${branch.replace(/[\\/]+/g, '-')}`
  /** Another folder of this repo, next to it. For a branch there is already, or a new one that starts from `at`. */
  function newTree(branch = '', at?: string) {
    question = {
      title: branch ? t('Open {name} in a new folder', { name: branch }) : t('New worktree'),
      note: t('One more folder of this repo, next to this one, so you can work on two branches at once. What git ignores, like .env, does not come along.'),
      fields: [...(branch ? [] : [{ key: 'name', label: t('Branch'), hint: 'feature/login', name: true }]), { key: 'folder', label: t('Folder'), value: branch && folderOf(branch), hint: folderOf('…'), name: true, optional: !branch }],
      toggle: { key: 'open', label: t('Open it here after that'), on: true },
      ok: t('Create folder'),
      run: async ({ name = branch, folder }, on) => {
        const path = beside(folder || folderOf(name))
        const old = refs?.branches.some((b) => b.name === name)
        const error = await tried(() => ({ act: 'tree', path, branch: name, at: old ? undefined : (at ?? 'HEAD') }), () => t('{name} is ready.', { name: folder || folderOf(name) }))({}, on)
        if (!error && on) onvisit(path, false)
        return error
      },
    }
  }
  async function sweep() {
    play.tap()
    swept = [...new Set([...gone, ...swept])].slice(0, 500)
    localStorage.setItem('swept', JSON.stringify(swept))
    const all = await api.finished(repo.path).catch((e) => void fail(e, sweep))
    if (all?.length) done = all
    else if (all) say(t('Every branch here still has something to do.'), undefined, 'ask')
  }
  const rest = () => (play.tap(), far(() => api.unshallow(repo.path), t('Every commit is here now.')))
  const update = (only?: string) => far(() => api.modules(repo.path, only), only ? t('{name} is as this repo wants it.', { name: only }) : t('All submodules are as this repo wants them.'))
  const adds: Record<What, () => void> = { branch: () => newBranch('HEAD'), sweep, tag: () => newTag('HEAD'), stash: () => newStash(), remote: () => editRemote(), tree: () => newTree(), modules: () => (play.tap(), update()), lock: () => (play.tap(), files('HEAD', work?.branch || 'HEAD')) }

  const copy = async (text: string, said = t('Copied {text}.', { text })) => {
    await navigator.clipboard.writeText(text)
    say(said)
  }
  const sure = (text: string, title: string, okLabel: string) => ask(text, { title, kind: 'warning', okLabel })

  /** Something that needs the host, but isn't about the branch you are on. */
  async function far(task: () => Promise<void>, said: string) {
    if (busy) return
    busy = true
    try {
      await task()
      play.success()
      say(said)
    } catch (e) {
      fail(e, () => far(task, said))
    }
    await reading
    await read()
    busy = false
  }

  async function drop(name: string) {
    const only = await api.alone(repo.path, name).catch(() => 0)
    if (only && !(await sure(t('Only {name} has {commits}. Delete it anyway?', { name, commits: commitCount(only) }), t('Delete branch'), t('Delete')))) return
    act({ act: 'drop-ref', name: `refs/heads/${name}` }, t('Deleted {name}.', { name }))
  }
  async function unsend(remote: string, name: string, ref: string) {
    const host = repo.remote?.split('/')[0] ?? remote
    if (await sure(t('Delete {name} on {host}? It is gone there for everyone.', { name, host: hostName(host) }), t('Delete on the host'), t('Delete')))
      far(() => api.unsend(repo.path, remote, ref), t('Deleted {name} on {host}.', { name, host: hostName(host) }))
  }

  const other = (on: boolean, choice: Choice) => (on ? [choice] : [])
  function choices(thing: Thing): Choice[] {
    const now = work?.branch ?? ''
    if (thing.sort === 'remote') {
      const { name, url } = thing.it
      return [
        { icon: 'rename', label: t('Edit'), run: () => editRemote(name, url) },
        { icon: 'copy', label: t('Copy the link'), run: () => copy(url) },
        { icon: 'add', label: t('Add another remote'), run: () => editRemote() },
        { icon: 'trash', gap: true, bad: true, label: t('Remove'), run: async () => (await sure(t('Remove {name} from this repo? Nothing changes on the host.', { name }), t('Remove remote'), t('Remove'))) && act({ act: 'drop-remote', name }, t('Removed {name}.', { name })) },
      ]
    }
    if (thing.sort === 'stash') {
      const { id } = thing.it
      return [
        { icon: 'stash', label: t('Pop: put it back and drop it'), run: () => act({ act: 'unstash', id, pop: true }, t('Your changes are back.')) },
        { icon: 'done', label: t('Apply: put it back and keep it'), run: () => act({ act: 'unstash', id, pop: false }, t('Your changes are back.')) },
        { icon: 'trash', gap: true, bad: true, label: t('Drop'), run: () => act({ act: 'drop-stash', id }, t('Dropped that stash.')) },
      ]
    }
    if (thing.sort === 'tree') {
      const { path, branch, main, here, gone } = thing.it
      const name = path.split(/[\\/]/).at(-1)!
      const remove = async () => {
        const text = gone ? t('The folder {name} is gone. Take it out of git too? Its branch stays.', { name }) : t('{name} goes to the trash, with everything in it. Its branch stays.', { name })
        if (await sure(text, t('Remove folder'), t('Remove'))) act({ act: 'drop-tree', path }, t('Removed {name}.', { name }))
      }
      return [
        ...other(!here && !gone, { icon: 'open', label: t('Open it here'), run: () => onvisit(path, false) }),
        ...other(!gone, { icon: 'folder', label: t('Show the folder'), run: () => onreveal(path) }),
        { icon: 'copy', label: t('Copy the path'), run: () => copy(path) },
        ...other(!!branch, { icon: 'copy', label: t('Copy the name of the branch'), run: () => copy(branch) }),
        ...other(!here && !main, { icon: 'trash', gap: true, bad: true, label: t('Remove folder'), run: remove }),
      ]
    }
    if (thing.sort === 'module') {
      const { path, state } = thing.it
      const full = `${repo.path}/${path}`
      return [
        ...other(state === 'missing' || state === 'other', { icon: 'pull', label: state === 'missing' ? t('Get its files') : t('Go to the commit this repo wants'), run: () => update(path) }),
        ...other(state !== 'missing', { icon: 'open', label: t('Open it here'), run: () => onvisit(full, true) }),
        ...other(state !== 'missing', { icon: 'folder', label: t('Show the folder'), run: () => onreveal(full) }),
        { icon: 'copy', label: t('Copy the path'), run: () => copy(path) },
      ]
    }
    if (thing.sort === 'lock') {
      const { path, mine } = thing.it
      return [
        { icon: 'unlock', label: t('Unlock'), bad: !mine, run: () => lock(path, thing.it) },
        { icon: 'history', label: t('History of this file'), run: () => ((tab = 'history'), (goal = { file: path })) },
        { icon: 'copy', label: t('Copy the path'), run: () => copy(path) },
      ]
    }
    const { name } = thing.it
    const tree = thing.sort === 'branch' && thing.it.elsewhere ? refs?.trees.find((other) => other.branch === name) : undefined
    const full = thing.sort === 'branch' ? `refs/heads/${name}` : thing.sort === 'tag' ? `refs/tags/${name}` : `refs/remotes/${thing.remote}/${name}`
    const shown = thing.sort === 'far' ? `${thing.remote}/${name}` : name
    const away = thing.sort !== 'branch' || name !== now
    const branch = thing.sort === 'branch' ? thing.it : undefined
    const { upstream = '', gone = false } = branch ?? {}
    const same = refs?.remotes.find((r) => r.branches.some((b) => b.name === name))
    const [remote, there] = [upstream.split('/')[0], upstream.split('/').slice(1).join('/')]
    const site = t('Open on {host}', { host: hostName(web.split('/')[0]) })
    const twice = t('Double click')
    // What you come for is on top, and what takes something away is by itself at the end.
    return groups(
      [
        ...other(!!tree, { icon: 'open', label: t('Open its folder here'), note: twice, run: () => onvisit(tree!.path, false) }),
        ...other(away && !tree && thing.sort !== 'tag', { icon: 'branch', label: t('Switch to it'), note: twice, run: () => go(thing) }),
        ...other(!!branch && !away, { icon: 'tidy', label: t('Tidy up commits'), run: () => tidy() }),
        ...other(!!branch && !away && !!upstream && !gone && !!account, { icon: 'force', label: t('Force push…'), run: () => (forcing = true) }),
        ...other(thing.sort === 'tag' && !!home && !!account, { icon: 'push', label: t('Push to {name}', { name: home?.name ?? '' }), run: () => far(() => api.send(repo.path, home!.name, full), t('Pushed {name}.', { name })) }),
      ],
      [
        ...other(away && !!now, { icon: 'merge', label: t('Merge into {name}…', { name: now }), run: () => merge(full, shown) }),
        ...other(away && !!now && thing.sort !== 'tag', { icon: 'rebase', label: t('Rebase {now} onto it', { now }), run: () => act({ act: 'rebase', name: full }, t('Rebased {now} onto {name}.', { now, name: shown })) }),
        ...other(away && !!work?.head, { icon: 'compare', label: t('Compare with {name}', { name: now || 'HEAD' }), run: () => compare({ from: { ref: 'HEAD', name: now || 'HEAD' }, to: { ref: full, name: shown }, apart: true }) }),
      ],
      [
        { icon: 'add', label: t('New branch from it'), run: () => newBranch(full, shown) },
        { icon: 'file', label: t('All files at this point'), run: () => files(full, shown) },
        ...other(away && !tree && thing.sort !== 'tag', { icon: 'tree', label: t('Open it in a new folder'), run: () => newTree(name, thing.sort === 'far' ? full : undefined) }),
      ],
      [
        ...other(!!branch && !!web && !!upstream && !gone, { icon: 'open', label: site, run: () => onopen(page(web, 'branch', there, account?.runs)) }),
        ...other(!!branch && !!web && !!upstream && !gone, { icon: 'open', label: t('New pull request'), run: () => onopen(page(web, 'request', there, account?.runs)) }),
        ...other(thing.sort === 'far' && !!web && thing.remote === home?.name, { icon: 'open', label: site, run: () => onopen(page(web, 'branch', name, account?.runs)) }),
        { icon: 'copy', label: t('Copy the name'), run: () => copy(shown) },
      ],
      [
        ...other(!!branch, { icon: 'rename', label: t('Rename'), run: () => (question = { title: t('Rename {name}', { name }), fields: [{ key: 'to', label: t('Name'), value: name, name: true }], ok: t('Rename'), run: tried(({ to }) => ({ act: 'rename', name, to }), ({ to }) => t('It is {name} now.', { name: to })) }) }),
        ...other(!!branch && !upstream && !!same, { icon: 'remote', label: t('Follow {name}', { name: `${same?.name}/${name}` }), run: () => act({ act: 'follow', name, upstream: `${same!.name}/${name}` }, t('{name} follows {upstream}.', { name, upstream: `${same!.name}/${name}` })) }),
        ...other(!!upstream, { icon: 'remote', label: t('Stop following {name}', { name: upstream }), run: () => act({ act: 'follow', name, upstream: '' }, t('{name} follows nothing now.', { name })) }),
      ],
      [
        ...other(!!branch && away && !tree, { icon: 'trash', bad: true, label: t('Delete'), run: () => drop(name) }),
        ...other(thing.sort === 'tag', { icon: 'trash', bad: true, label: t('Delete'), run: () => act({ act: 'drop-ref', name: full }, t('Deleted {name}.', { name })) }),
        ...other(!!branch && away && !!upstream && !gone && !!refs?.remotes.some((r) => r.name === remote), { icon: 'trash', bad: true, label: t('Delete on the host'), run: () => unsend(remote, there, `refs/heads/${there}`) }),
        ...other(thing.sort === 'far', { icon: 'trash', bad: true, label: t('Delete on the host'), run: () => unsend((thing as { remote: string }).remote, name, `refs/heads/${name}`) }),
        ...other(thing.sort === 'tag' && !!home && !!account, { icon: 'trash', bad: true, label: t('Delete on the host'), run: () => unsend(home!.name, name, full) }),
      ],
    )
  }

  function onCommit(commit: Commit, inside: boolean): Choice[] {
    const { id, subject } = commit
    return groups(
      [
        ...branchesAt(commit).map((thing): Choice => ({ icon: 'branch', label: t('Switch to {name}', { name: thing.it.name }), note: t('Double click'), run: () => go(thing) })).slice(0, 3),
        ...other(id !== work?.head, { icon: 'commit', label: t('Switch to this commit'), run: () => detach(commit) }),
        { icon: 'add', label: t('New branch here'), run: () => newBranch(id, subject) },
        { icon: 'tag', label: t('New tag here'), run: () => newTag(id, subject) },
      ],
      [
        ...other(!inside && !!work?.head, { icon: 'pick', label: t('Cherry-pick'), run: () => act({ act: 'pick', ids: [id] }, t('Picked “{name}”.', { name: subject })) }),
        ...other(inside, { icon: 'undo', label: t('Revert'), run: () => act({ act: 'revert', id }, t('Reverted “{name}”.', { name: subject })) }),
        ...other(inside && id !== work?.head && !!work?.branch, { icon: 'history', label: t('Reset to here…'), run: () => reset(commit) }),
      ],
      [
        ...other(inside && commit.parents.length < 2 && !!work?.branch && !!changes && !work.halfway, { icon: 'into', label: work?.staged.length ? t('Put what is staged in it') : t('Put your changes in it'), run: () => into(id, subject) }),
        ...other(inside && commit.parents.length < 2 && !!work?.branch, { icon: 'rename', label: t('Change the message'), run: () => tidy({ id, how: 'edit' }) }),
        ...other(inside && commit.parents.length === 1 && !!work?.branch, { icon: 'join', label: t('Put it in the one before'), run: () => tidy({ id, how: 'join' }) }),
      ],
      [
        { icon: 'file', label: t('All files at this point'), run: () => files(id, subject) },
        ...other(id !== work?.head && !!work?.head, { icon: 'compare', label: t('Compare with {name}', { name: work?.branch || 'HEAD' }), run: () => compare({ from: { ref: id, name: subject }, to: { ref: 'HEAD', name: work?.branch || 'HEAD' }, apart: false }) }),
        ...other(inside && id !== work?.head && !work?.halfway, { icon: 'hunt', label: t('Bisect: find what broke it after this'), run: () => hunt(id, work!.head) }),
      ],
      [
        ...other(!!web && commit.refs !== undefined, { icon: 'open', label: t('Open on {host}', { host: hostName(web.split('/')[0]) }), run: () => onopen(page(web, 'commit', id, account?.runs)) }),
        ...other(commit.parents.length < 2, { icon: 'patch', label: t('Save as a patch…'), run: () => savePatch([id]) }),
        { icon: 'copy', label: t('Copy the commit ID'), run: () => copy(id) },
      ],
      other(inside && commit.parents.length === 1 && !!work?.branch, { icon: 'trash', bad: true, label: t('Leave it out'), run: () => tidy({ id, how: 'drop' }) }),
    )
  }

  const detach = ({ id }: Commit) => act({ act: 'detach', id }, t('You are on this commit, without a branch.'))
  /** The branches that end at a commit and that you can switch to, yours first. */
  const branchesAt = ({ id }: Commit): Extract<Thing, { sort: 'branch' | 'far' }>[] => [
    ...(refs?.branches ?? []).filter((it) => it.id === id && it.name !== work?.branch).map((it) => ({ sort: 'branch' as const, it })),
    ...(refs?.remotes ?? []).flatMap((r) => r.branches.filter((it) => it.id === id && !refs!.branches.some((b) => b.name === it.name)).map((it) => ({ sort: 'far' as const, it, remote: r.name }))),
  ]
  /** A double click in the graph: on the name of a branch, or on the commit it ends at. Without one there it gives what you can do. */
  function onswitch(commit: Commit, ref?: Ref): Choice[] {
    const all = branchesAt(commit)
    const thing = ref ? all.find((one) => (one.sort === 'far' ? `${one.remote}/${one.it.name}` : one.it.name) === ref.name) : all[0]
    if (thing) go(thing)
    else if (commit.id !== work?.head)
      return [
        { icon: 'commit', label: t('Switch to this commit'), run: () => detach(commit) },
        { icon: 'branch', label: t('New branch here'), run: () => newBranch(commit.id, commit.subject) },
      ]
    return []
  }

  async function merge(full: string, name: string) {
    try {
      merging = { full, name, coming: await api.coming(repo.path, full) }
    } catch (e) {
      fail(e, () => merge(full, name))
    }
  }

  /** What is staged goes into this commit. Without anything staged it is all of it, as with a new commit. */
  async function into(id: string, subject: string) {
    const files = work!.changed.filter((it) => !it.repo || !it.path.endsWith('/')).map((it) => it.path)
    if (work!.staged.length || (await act({ act: 'stage', files }))) act({ act: 'into', id }, t('It is part of “{subject}” now.', { subject }))
  }
  async function older() {
    play.tap()
    try {
      const all = (await api.drafts(repo.path)).map((draft) => ({ ...draft, kind: [draft.near && t('Same files'), draft.pushed && t('On {host}', { host: there })].filter(Boolean).join(' · ') }))
      olders = [...all.filter((d) => d.near), ...all.filter((d) => !d.near)].map(({ id, subject, kind, near }): Way => ({ icon: near ? 'into' : 'commit', label: subject, kind, run: () => into(id, subject) }))
    } catch (e) {
      fail(e, older)
    }
  }

  async function reset(commit: Commit) {
    try {
      const [count, pushed] = await api.after(repo.path, commit.id)
      resetting = { commit, count, pushed }
    } catch (e) {
      fail(e, () => reset(commit))
    }
  }

  function onCommits(all: Commit[], inside: boolean): Choice[] {
    const [commits, end] = [commitCount(all.length), (c: Commit) => ({ ref: c.id, name: c.subject })]
    return [
      ...other(all.length === 2, { icon: 'compare', label: t('Compare the two'), run: () => compare({ from: end(all[1]), to: end(all[0]), apart: false }) }),
      ...other(!inside && !!work?.head, { icon: 'pick', label: t('Cherry-pick {commits}', { commits }), run: () => act({ act: 'pick', ids: all.map((c) => c.id).reverse() }, t('Picked {commits}.', { commits })) }),
      ...other(all.length === 2 && !work?.halfway, { icon: 'hunt', label: t('Bisect: find what broke it in between'), run: () => hunt(all[1].id, all[0].id) }),
      ...other(all.every((c) => c.parents.length < 2), { icon: 'patch', label: t('Save as a patch…'), run: () => savePatch(all.map((c) => c.id).reverse()) }),
      { icon: 'copy', label: t('Copy their IDs'), run: () => copy(all.map((c) => c.id).join('\n'), t('Copied the IDs of {commits}.', { commits })) },
    ]
  }

  const kinds = [{ name: 'Patch', extensions: ['patch', 'diff'] }]
  /** Commits from old to new, or without any what changed in these files. */
  async function savePatch(ids: string[], files: string[] = []) {
    try {
      const name = ids.length ? await api.patchName(repo.path, ids[0]) : repo.name
      const to = await save({ defaultPath: `${name || 'changes'}${ids.length > 1 ? `-${ids.length}` : ''}.patch`, filters: kinds })
      if (!to) return
      await api.savePatch(repo.path, ids, files, to)
      play.success()
      say(t('Saved {name}.', { name: to.split(/[\\/]/).at(-1)! }), { label: t('Show it'), run: () => onreveal(to) })
    } catch (e) {
      fail(e, () => savePatch(ids, files))
    }
  }
  async function receive() {
    const file = await open({ filters: [{ name: 'Patch', extensions: ['patch', 'diff', 'mbox', 'eml', 'txt'] }] })
    if (typeof file === 'string') act({ act: 'receive', file }, t('Took in {name}.', { name: file.split(/[\\/]/).at(-1)! }))
  }
  async function hunt(good: string, bad: string) {
    if (await act({ act: 'bisect', good, bad })) tab = 'changes'
  }
  const terminal = () => api.terminal(repo.path).catch((e) => fail(e, terminal))
  const tools = $derived<Choice[]>([
    ...other(small, { icon: 'find', label: t('Find a command'), run: onfind }),
    ...other(slim, { icon: 'terminal', label: t('Open in the terminal'), run: terminal }),
    ...other(slim, { icon: 'folder', label: t('Show the folder'), run: () => onreveal(repo.path) }),
    ...other(!!work?.head, { icon: 'file', label: t('All files'), run: () => files('HEAD', work?.branch || 'HEAD') }),
    ...other(!!work?.head, { icon: 'places', label: t('Where you were'), run: () => (tab = 'places') }),
    ...other(!!changes && !!work?.head, { icon: 'patch', label: t('Save the changes as a patch…'), run: () => savePatch([]) }),
    { icon: 'pull', label: t('Take in a patch…'), run: receive },
    ...other(!!refs?.short && !!account, { icon: 'history', label: t('Get the older commits'), run: rest }),
    { icon: 'ignore', label: t('What stays out of git…'), run: () => (ruling = true) },
    ...other(!!work?.head, { icon: 'folders', label: t('Folders on this computer…'), note: refs?.only ? t('Not all') : undefined, run: () => (fewer = true) }),
  ])
  const onPlace = ({ id, subject, lost }: Been): Choice[] => [
    { icon: 'branch', label: t('New branch here'), run: () => newBranch(id, subject) },
    ...other(id !== work?.head && !!work?.branch, { icon: 'undo', label: t('Move {name} back here', { name: work?.branch ?? '' }), run: () => act({ act: 'return', id }, t('{name} is back at “{subject}”.', { name: work!.branch, subject })) }),
    ...other(id !== work?.head, { icon: 'compare', label: t('What changed since then'), run: () => compare({ from: { ref: id, name: subject }, to: { ref: 'HEAD', name: work?.branch || 'HEAD' }, apart: false }) }),
    ...other(!lost, { icon: 'commit', label: t('Show it in the history'), run: () => ((tab = 'history'), (goal = { id })) }),
    { icon: 'copy', label: t('Copy the commit ID'), run: () => copy(id) },
  ]

  /** To a branch. One of a remote gets a branch of the same name here. */
  function go(thing: Thing) {
    if (thing.sort === 'branch') {
      const tree = refs?.trees.find((other) => other.branch === thing.it.name && !other.here)
      if (tree) onvisit(tree.path, false)
      else if (thing.it.name !== work?.branch) act({ act: 'switch', name: thing.it.name }, t('You are on {name}.', { name: thing.it.name }))
    } else if (thing.sort === 'far') {
      const { name } = thing.it
      if (refs?.branches.some((b) => b.name === name)) return void act({ act: 'switch', name }, t('You are on {name}.', { name }))
      act({ act: 'branch', name, at: `refs/remotes/${thing.remote}/${name}`, switch: true }, t('You are on {name}.', { name }))
    }
  }

  /** All of it by name, for the window to find a command in. */
  export function ways(): Way[] {
    if (!refs || !work) return []
    const own = (list: Choice[], kind: string) => list.map((choice) => ({ ...choice, kind }))
    const now = refs.branches.find((b) => b.name === work!.branch)
    const host = (what: Sync, label: string) => ({ icon: what, label, run: () => void sync(what) })
    const names = new Set(refs.branches.map((b) => b.name))
    const to = (thing: Thing, label: string, kind: string, icon: Choice['icon'], run: () => void = () => go(thing)) => ({ icon, label, kind, run })
    return [
      ...own(
        [
          ...(repo.remote && account ? [host('fetch', t('Fetch')), host('pull', repo.behind ? t('Pull {commits}', { commits: commitCount(repo.behind) }) : t('Pull')), host('push', repo.ahead ? t('Push {commits}', { commits: commitCount(repo.ahead) }) : t('Push'))] : other(!!account, { icon: 'publish', label: t('Publish repository'), run: onpublish })),
          { icon: 'compare', label: t('Changes'), run: () => (tab = 'changes') },
          { icon: 'history', label: t('History'), run: () => (tab = 'history') },
          ...other(!!changes, { icon: 'stash', label: t('Stash changes'), run: () => newStash() }),
          ...other(!!changes && !!work.last && !!work.branch && !work.halfway, { icon: 'into', label: t('Put it in an older commit'), run: older }),
          { icon: 'edit', label: t('Open in your editor'), run: () => edit() },
          { icon: 'folder', label: t('Show the folder'), run: () => onreveal(repo.path) },
          { icon: 'terminal', label: t('Open in the terminal'), run: terminal },
          ...tools.filter((tool) => !['find', 'folder', 'terminal'].includes(tool.icon)),
          { icon: 'add', label: t('New branch'), run: adds.branch },
          { icon: 'sweep', label: t('Clean up branches'), run: sweep },
          { icon: 'tag', label: t('New tag'), run: adds.tag },
          { icon: 'tree', label: t('New worktree'), run: adds.tree },
          { icon: 'remote', label: t('Add remote'), run: adds.remote },
          ...other(!!refs.modules.length, { icon: 'module', label: t('Update all submodules'), run: adds.modules }),
        ],
        repo.name,
      ),
      ...(now ? own(choices({ sort: 'branch', it: now }), now.name) : []),
      ...refs.branches.filter((b) => b !== now).map((it) => to({ sort: 'branch', it }, it.name, t('Branch'), 'branch')),
      ...refs.remotes.flatMap((r) => r.branches.filter((b) => !names.has(b.name)).map((it) => to({ sort: 'far', it, remote: r.name }, it.name, r.name, 'remote'))),
      ...refs.tags.map((it) => to({ sort: 'tag', it }, it.name, t('Tag'), 'tag', () => choose({ sort: 'tag', it }))),
      ...refs.stashes.map((it) => to({ sort: 'stash', it }, it.message, t('Stash'), 'stash', () => choose({ sort: 'stash', it }))),
      ...refs.trees.filter((it) => !it.here && !it.gone).map((it) => to({ sort: 'tree', it }, it.path.split(/[\\/]/).at(-1)!, t('Worktree'), 'tree', () => onvisit(it.path, false))),
      ...refs.modules.filter((it) => it.state !== 'missing').map((it) => to({ sort: 'module', it }, it.path, t('Submodule'), 'module', () => onvisit(`${repo.path}/${it.path}`, true))),
    ]
  }

  function choose(thing: Thing) {
    play.tap()
    aside = false
    if (thing.sort === 'stash') {
      kept = thing.it
      tab = 'stash'
    } else if (thing.sort !== 'remote' && thing.sort !== 'tree' && thing.sort !== 'module' && thing.sort !== 'lock') {
      tab = 'history'
      goal = { id: thing.it.id }
    }
  }

  async function sync(what: Sync) {
    await calm()
    // A push would only be turned away, so it shows what is different there. The numbers of the list can be a moment old.
    const { ahead, behind } = refs?.branches.find((b) => b.name === work?.branch && b.upstream && !b.gone) ?? repo
    if (what === 'push' && ahead && behind) return void (play.tap(), (forcing = true))
    await onsync(what)
    await reading
    await read()
    if (work?.clash.length) tab = 'changes'
  }
  const edit = (file = '') =>
    api.edit(repo.path, file).catch((e) => (kindOf(e) === 'editor' ? (picking = { file, why: answer(String(e)) }) : fail(e, () => edit(file))))
  let picking = $state.raw<{ file: string; why: string }>() // which editor, for this file
</script>

{#snippet name(text: string)}
  <!-- No label around them: a menu that opens from the key is in there too, and a click in that would press the key. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <small aria-hidden="true" onclick={(e) => e.currentTarget.parentElement?.querySelector('button')?.click()}>{text}</small>
{/snippet}

<div class={['repo', { slim, small, waiting: !ready }]} bind:this={whole} bind:clientWidth={width}>
  <div class="bar">
    {#key placed}
      <Segments
        label={t('View')}
        options={[
          { name: changes ? t('Changes {n}', { n: changes }) : t('Changes'), value: 'changes' },
          { name: t('History'), value: 'history' },
        ]}
        value={under}
        onpick={(next) => (tab = next)}
        onagain={() => (tab = under)}
      />
    {/key}
    <button class={['branch', { down: aside }]} disabled={!slim} aria-expanded={slim ? aside : undefined} title={work?.upstream ? t('Follows {name}', { name: work.upstream }) : ''} onclick={() => (play.tap(), (aside = !aside))}>
      <Stroke name={work && !work.branch ? 'commit' : 'branch'} size={18} />
      {#key work?.branch}<span class="swap">{work ? work.branch || t('No branch, on {id}', { id: work.head.slice(0, 7) }) : ''}</span>{/key}
    </button>
    <!-- The name of each key is printed under it, and pressing that is pressing the key. -->
    <div class="keys">
      {#if repo.remote && account}
        <div><Key icon="fetch" label={t('Fetch')} on={syncing === 'fetch'} disabled={busy || !!syncing} onclick={() => sync('fetch')} />{@render name(t('Fetch'))}</div>
        <div>
          <span class="duo">
            <Key icon="pull" label={repo.behind ? t('Pull {commits}', { commits: commitCount(repo.behind) }) : t('Pull')} count={repo.behind} tone={repo.behind ? 'main' : ''} on={syncing === 'pull'} disabled={busy || !!syncing} onclick={() => sync('pull')} />
            <Picker options={[{ value: 'merge', label: t('Merge: both lines come together') }, { value: 'rebase', label: t('Rebase: yours goes on top') }]} value={refs?.rebases ? 'rebase' : 'merge'} label={t('When both sides have new commits')} wide={270} disabled={busy || !refs} onpick={(how) => act({ act: 'pulls', rebase: how === 'rebase' }, how === 'rebase' ? t('A pull puts your commits on top of the new ones now.') : t('A pull merges the new commits with yours now.'))}>
              {#snippet mark(option)}<Stroke name={option.value === 'rebase' ? 'rebase' : 'merge'} size={18} />{/snippet}
              <span class="how" title={t('When both sides have new commits')}><svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M2.5 4L5 6.5 7.5 4" /></svg></span>
            </Picker>
          </span>
          {@render name(t('Pull'))}
        </div>
        <div><Key icon="push" label={repo.ahead ? t('Push {commits}', { commits: commitCount(repo.ahead) }) : t('Push')} count={repo.ahead} tone={repo.ahead && !repo.behind ? 'main' : ''} on={syncing === 'push'} disabled={busy || !!syncing} onclick={() => sync('push')} />{@render name(t('Push'))}</div>
      {:else if account}
        <div><Key icon="publish" label={t('Publish repository')} tone="main" onclick={onpublish} />{@render name(t('Publish'))}</div>
      {/if}
      <div><Key icon="stash" label={t('Stash changes')} disabled={busy || !changes} onclick={() => newStash()} />{@render name(t('Stash'))}</div>
      <div class="apart"><Key icon="edit" label={t('Open in your editor')} onclick={() => edit()} />{@render name(t('Editor'))}</div>
      {#if !slim}
        <div><Key icon="terminal" label={t('Open in the terminal')} onclick={terminal} />{@render name(t('Terminal'))}</div>
        <div><Key icon="folder" label={t('Show the folder')} onclick={() => onreveal(repo.path)} />{@render name(t('Folder'))}</div>
      {/if}
      <div><Menu choices={tools} label={t('More to do with this repo')} key />{@render name(t('More'))}</div>
    </div>
  </div>

  <div class={['room', { slim, aside }]}>
    <div class="refs" inert={slim && !aside}>
      {#if refs && work}
        <RefsList {refs} {locks} {work} {busy} done={gone.some((id) => !swept.includes(id))} chosen={tab === 'stash' ? (kept?.id ?? '') : tab === 'history' ? (goal?.id ?? '') : ''} {choices} onchoose={choose} onswitch={go} onadd={(what) => adds[what]()} />
      {/if}
    </div>
    <!-- Each one stays as you left it. -->
    <div class="pane">
      {#if error && !work}<p class="wrong">{error}</p>{/if}
      {#if been.changes && work}
        <div class="tab" hidden={tab !== 'changes'}>
          <Changes {repo} {work} stamp={work} {beat} {accounts} {mine} {busy} {narrow} {guard} {locks} onlock={lock} onact={act} onpush={() => sync('push')} onolder={older} {onassign} onedit={edit} onhistory={(file) => ((tab = 'history'), (goal = { file }))} onblame={blame} onstash={newStash} onpatch={(files) => savePatch([], files)} onrules={() => (ruling = true)} onshow={(id) => ((tab = 'history'), (goal = { id }))} {onopen} />
        </div>
      {/if}
      {#if been.history}
        <div class="tab" hidden={tab !== 'history'}>
          {#key begun}<History {repo} day={goto?.day ?? day} wrong={goto?.wrong ?? wrong} {goal} {stamp} {accounts} {mine} {onswitch} remotes={refs?.remotes ?? []} choices={onCommit} several={onCommits} onact={act} ontidy={work?.branch ? () => tidy() : undefined} onolder={refs?.short && account ? rest : undefined} onsay={say} onfail={fail} onedit={edit} onblame={blame} {onfixed} />{/key}
        </div>
      {/if}
      {#if tab === 'tidy' && work}
        <div class="tab page"><TidyView path={repo.path} onsay={say} branch={work.branch} host={there} head={work.head} start={tidying} {mine} {busy} onapply={tidied} onclose={() => (tab = 'history')} /></div>
      {/if}
      {#if tab === 'blame' && work}
        <div class="tab page"><BlameView path={repo.path} file={blaming.file} commit={blaming.commit} head={work.head} {accounts} {mine} onshow={(id) => ((tab = 'history'), (goal = { id }))} onclose={() => (tab = blaming.from)} /></div>
      {/if}
      {#if looking && work}
        <!-- It is still there after you looked who wrote a file. -->
        <div class="tab page" hidden={tab !== 'files'}>{#key looking}<FilesView path={repo.path} at={looking} head={work.head} {stamp} {locks} onlock={lock} onblame={(file, id) => blame(file, id, 'files')} onback={(file, id) => act({ act: 'restore', file, id, before: false }, t('{file} is as it was then. You find it under Changes.', { file }))} oncopy={(text, name) => copy(text, t('Copied {text}.', { text: name }))} onclose={() => ((looking = undefined), (tab = 'history'))} />{/key}</div>
      {/if}
      {#if tab === 'compare' && ends}
        <div class="tab page">{#key ends}<CompareView path={repo.path} {ends} stamp={stamp} onclose={() => (tab = 'history')} />{/key}</div>
      {/if}
      {#if tab === 'places' && work}
        <div class="tab page"><PlacesView path={repo.path} head={work.head} choices={onPlace} onchoose={(place) => onPlace(place).find((c) => c.icon === (place.lost ? 'compare' : 'commit'))?.run()} onclose={() => (tab = 'history')} /></div>
      {/if}
      {#if tab === 'stash' && kept}
        {const { id } = $derived(kept)}
        <div class="tab page"><StashView path={repo.path} stash={kept} {busy} onapply={(pop) => act({ act: 'unstash', id, pop }, t('Your changes are back.'))} ondrop={() => act({ act: 'drop-stash', id }, t('Dropped that stash.'))} onclose={() => (tab = 'changes')} /></div>
      {/if}
    </div>
  </div>
</div>

{#if forcing}<ForceDialog path={repo.path} host={there} {mine} onpull={() => sync('pull')} ondone={replaced} onfail={(e) => fail(e, () => (forcing = true))} onclose={() => (forcing = false)} />{/if}
{#if ruling}<IgnoreDialog path={repo.path} onsave={(deed) => act(deed, t('Saved {name}.', { name: '.gitignore' }))} onclose={() => (ruling = false)} />{/if}
{#if fewer && refs}<OnlyDialog path={repo.path} only={refs.only} onset={(folders) => act({ act: 'only', folders }, folders ? t('Only the folders you chose are here now.') : t('Every folder is here again.'))} onclose={() => (fewer = false)} />{/if}
{#if done}<CleanDialog branches={done} onclean={(names) => act({ act: 'drop-branches', names }, names.length === 1 ? t('Deleted {name}.', { name: names[0] }) : t('Deleted {n} branches.', { n: names.length }))} onclose={() => (done = undefined)} />{/if}
{#if resetting}
  {const { commit, count, pushed } = $derived(resetting)}
  <ResetDialog subject={commit.subject} branch={work?.branch ?? ''} host={there} {count} {pushed} files={new Set([...(work?.staged ?? []), ...(work?.changed ?? [])].filter((it) => it.kind !== '?' && !it.repo).map((it) => it.path)).size} onclose={() => (resetting = undefined)} onreset={(how) => {
    const deed: Deed = { act: 'reset', id: commit.id, how }
    act(pushed ? { act: 'anyway', deed } : deed, how === 'soft' ? t('What the commits changed is staged now.') : how === 'mixed' ? t('The commits after it are changes again.') : t('Your files are as they were at “{name}”.', { name: commit.subject }))
  }} />
{/if}
{#if olders}<Palette ways={olders} label={t('Which commit?')} ask={t('Into which commit?')} onclose={() => (olders = undefined)} />{/if}
{#if merging}
  {const { full, name, coming } = $derived(merging)}
  <MergeDialog {name} branch={work?.branch ?? ''} path={repo.path} {coming} {mine} onclose={() => (merging = undefined)} onmerge={(how, message) => act({ act: 'merge', name: full, how, message }, t('Merged {name} into {now}.', { name, now: work?.branch ?? '' }))} />
{/if}
{#if question}<NameDialog {question} onclose={() => (question = undefined)} />{/if}
{#if picking}{const { file, why } = $derived(picking)}<EditorDialog {why} onchosen={() => edit(file)} onclose={() => (picking = undefined)} />{/if}

<style>
  .repo {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100%;
    padding: 13px 16px 16px;
    overflow: hidden;
  }

  .wrong {
    color: var(--quiet);
  }

  .bar {
    display: flex;
    gap: 12px;
    align-items: center;
  }

  .keys {
    display: flex;
    gap: 4px;
    align-items: flex-start;
    margin-left: auto;
  }

  .keys > div {
    display: grid;
    gap: 3px;
    justify-items: center;
    min-width: 54px;
  }

  .keys small {
    color: var(--quiet);
    font-size: 11.5px;
    line-height: 15px;
    transition: color 140ms ease;
  }

  .keys > div:has(:enabled):hover small {
    color: var(--ink);
  }

  /* What is about the host, and what is about this computer. */
  .keys .apart {
    margin-left: 14px;
  }

  /* Room for a count, so nothing moves when it comes or goes. */
  .bar > :global(.group > label) {
    min-width: 112px;
  }

  .branch {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    height: 34px;
    padding: 0 12px 0 8px;
    border: 0;
    border-radius: 11px;
    background: none;
    font-weight: 500;
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  .branch:enabled {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  .branch.down,
  .branch:active:enabled {
    box-shadow: var(--pressed);
  }

  .branch span {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .room {
    position: relative;
    display: grid;
    flex: 1;
    grid-template-columns: 224px minmax(0, 1fr);
    gap: 16px;
    min-height: 0;
  }

  .refs,
  .pane {
    min-width: 0;
    min-height: 0;
  }

  .tab {
    height: 100%;
  }

  .tab[hidden] {
    display: none;
  }

  .tab:not([hidden]) {
    animation: come 200ms var(--ease-out);
  }

  /* One you go into from the other two. */
  .tab.page {
    animation: enter 300ms var(--ease-out);
  }

  @keyframes enter {
    from {
      opacity: 0.01;
      transform: translateX(18px);
    }
  }

  @keyframes come {
    from {
      opacity: 0.01;
    }
  }

  .wrong {
    display: grid;
    place-items: center;
    height: 100%;
  }

  /* No room beside it, so the branches come in from the side. */
  .slim {
    grid-template-columns: minmax(0, 1fr);
  }

  .slim .refs {
    position: absolute;
    inset: -4px auto -10px -10px;
    z-index: 4;
    width: min(290px, 86%);
    padding: 12px;
    visibility: hidden;
    border-radius: 18px;
    background: var(--card) var(--sheet);
    box-shadow: var(--float);
    transform: translateX(-108%);
    transition: transform 320ms var(--ease-out), visibility 0s 320ms;
  }

  .slim.aside .refs {
    visibility: visible;
    transform: none;
    transition: transform 320ms var(--ease-out);
  }

  .slim .keys .apart {
    margin-left: 0;
  }

  /* The keys get a row of their own. */
  .small {
    gap: 10px;
    padding: 11px 12px 12px;
  }

  .small .bar {
    flex-wrap: wrap;
    gap: 9px 12px;
  }

  .small .branch {
    flex: 1;
  }

  .small .keys {
    justify-content: space-between;
    width: 100%;
    margin: 0;
  }

  .small .keys > div {
    min-width: 46px;
  }

  /* In a low window the files and commits need the room. */
  @media (max-height: 620px) {
    .keys small {
      display: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .slim .refs,
    .tab {
      animation: none;
      transition: none;
    }
  }
</style>
