<script lang="ts">
  import { untrack } from 'svelte'
  import { ask } from './ask.svelte'
  import Above from './Above.svelte'
  import { tone } from './activity'
  import { api, type Account, type Act, type Commit, type Deed, type Refs, type Repo, type Stash, type Work } from './api'
  import Changes from './Changes.svelte'
  import EditorDialog from './EditorDialog.svelte'
  import History from './History.svelte'
  import { hostName, page } from './hosts'
  import { answer, commitCount, fileCount, kindOf, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { leave } from './leave'
  import Letter from './Letter.svelte'
  import type { Choice } from './Menu.svelte'
  import NameDialog, { type Question } from './NameDialog.svelte'
  import RefsList, { type Thing } from './Refs.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'
  import StashView from './StashView.svelte'
  import Stroke from './Stroke.svelte'

  type Sync = 'fetch' | 'pull' | 'push'
  /** All of one repo: what you changed, its history, and its branches, tags and stashes beside that. */
  let {
    repo,
    tab: start = 'history',
    day,
    wrong = 0,
    stamp,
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
    onfixed,
    onclose,
  }: {
    repo: Repo
    tab?: 'changes' | 'history'
    day?: string
    wrong?: number
    stamp: string
    accounts: Account[]
    mine: Set<string>
    guard: boolean
    syncing?: Sync
    /** Settles when it is over, however it went. */
    onsync: (what: Sync) => Promise<unknown>
    onsay: (text: string, act?: Act) => void
    onfail: (error: unknown, again: () => void) => void
    onassign: (id: string | null) => void
    onpublish: () => void
    onopen: (url: string) => void
    onreveal: () => void
    onfixed: () => void
    onclose: () => void
  } = $props()

  // svelte-ignore state_referenced_locally
  let tab = $state<'changes' | 'history' | 'stash'>(start)
  let work = $state.raw<Work>()
  let refs = $state.raw<Refs>()
  let error = $state('')
  let busy = $state(false)
  let beat = $state(0) // how often it looked at the files
  let goal = $state.raw<{ id?: string; file?: string }>()
  let kept = $state.raw<Stash>()
  let question = $state.raw<Question>()
  let width = $state(0)
  let aside = $state(false) // the branches, over the rest in a small window
  // svelte-ignore state_referenced_locally
  let been = $state({ changes: start === 'changes', history: start === 'history' }) // the tabs that are made already

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const narrow = $derived(width > 0 && width < 760)
  const slim = $derived(width > 0 && width < 940)
  const changes = $derived(work ? new Set([...work.staged, ...work.changed, ...work.clash].map((i) => i.path)).size : 0)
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
      } catch (e) {
        error = answer(String(e))
      }
    })().finally(() => (reading = undefined)))

  // Nothing tells when someone types in an editor, so it looks again and again. Less often in a repo that takes long.
  $effect(() => {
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
  $effect(() => {
    if (kept && refs && !refs.stashes.some((s) => s.id === kept!.id)) {
      if (tab === 'stash') tab = 'changes'
      kept = undefined
    }
  })
  $effect(() => {
    if (tab !== 'stash') been[tab] = true
  })

  async function act(deed: Deed, said = ''): Promise<boolean> {
    if (busy) return false
    busy = true
    let done = false
    try {
      const { undo, clash } = await api.act(repo.path, deed)
      done = true
      if (clash) {
        tab = 'changes'
        play.fail()
        onsay(t('Both sides changed the same lines. Choose what stays.'))
      } else if (said) {
        play.success()
        onsay(said, undo ? { label: t('Undo'), run: () => act(undo, t('It is back.')) } : undefined)
      }
    } catch (e) {
      trouble(e, deed, said)
    }
    await reading
    await read()
    busy = false
    return done
  }

  function trouble(e: unknown, deed: Deed, said: string) {
    const kind = kindOf(e)
    const tell = (label: string, run: () => void) => (play.fail(), onsay(answer(String(e)), { label, run }))
    if (kind === 'dirty') return tell(t('Stash and try again'), async () => (await act({ act: 'stash', message: '' })) && act(deed, said))
    if (kind === 'loose') return tell(t('New branch'), () => newBranch('HEAD'))
    if (kind === 'halfway' || kind === 'marks') return tell(t('Show it'), () => (tab = 'changes'))
    onfail(e, () => act(deed, said))
  }

  /** A window that asks for something shows what went wrong itself. */
  const tried = (deed: (values: Record<string, string>, on: boolean) => Deed, said: (values: Record<string, string>) => string) => async (values: Record<string, string>, on: boolean) => {
    try {
      const { undo } = await api.act(repo.path, deed(values, on))
      play.success()
      onsay(said(values), undo ? { label: t('Undo'), run: () => act(undo, t('It is back.')) } : undefined)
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
  function newStash() {
    if (!changes) return onsay(t('There is nothing to stash.'))
    question = {
      title: t('Stash {files}', { files: fileCount(changes) }),
      note: t('Puts everything you changed aside, new files too. You get it back from Stashes.'),
      fields: [{ key: 'message', label: t('Message'), optional: true }],
      ok: t('Stash'),
      run: tried(({ message }) => ({ act: 'stash', message }), () => t('Your changes are in the stash.')),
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
  const adds = { branch: () => newBranch('HEAD'), tag: () => newTag('HEAD'), stash: newStash, remote: () => editRemote() }

  const copy = async (text: string) => {
    await navigator.clipboard.writeText(text)
    onsay(t('Copied {text}.', { text }))
  }
  const sure = (text: string, title: string, okLabel: string) => ask(text, { title, kind: 'warning', okLabel })

  /** Something that needs the host, but isn't about the branch you are on. */
  async function far(task: () => Promise<void>, said: string) {
    if (busy) return
    busy = true
    try {
      await task()
      play.success()
      onsay(said)
    } catch (e) {
      onfail(e, () => far(task, said))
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
        { icon: 'trash', label: t('Remove'), run: async () => (await sure(t('Remove {name} from this repo? Nothing changes on the host.', { name }), t('Remove remote'), t('Remove'))) && act({ act: 'drop-remote', name }, t('Removed {name}.', { name })) },
      ]
    }
    if (thing.sort === 'stash') {
      const { id } = thing.it
      return [
        { icon: 'stash', label: t('Pop: put it back and drop it'), run: () => act({ act: 'unstash', id, pop: true }, t('Your changes are back.')) },
        { icon: 'done', label: t('Apply: put it back and keep it'), run: () => act({ act: 'unstash', id, pop: false }, t('Your changes are back.')) },
        { icon: 'trash', label: t('Drop'), run: () => act({ act: 'drop-stash', id }, t('Dropped that stash.')) },
      ]
    }
    const { name } = thing.it
    const full = thing.sort === 'branch' ? `refs/heads/${name}` : thing.sort === 'tag' ? `refs/tags/${name}` : `refs/remotes/${thing.remote}/${name}`
    const shown = thing.sort === 'far' ? `${thing.remote}/${name}` : name
    const away = thing.sort !== 'branch' || name !== now
    const list: Choice[] = [
      ...other(away && thing.sort !== 'tag', { icon: 'branch', label: t('Switch to it'), run: () => go(thing) }),
      ...other(away && !!now, { icon: 'merge', label: t('Merge into {name}', { name: now }), run: () => act({ act: 'merge', name: full }, t('Merged {name} into {now}.', { name: shown, now })) }),
      ...other(away && !!now && thing.sort !== 'tag', { icon: 'rebase', label: t('Rebase {now} onto it', { now }), run: () => act({ act: 'rebase', name: full }, t('Rebased {now} onto {name}.', { now, name: shown })) }),
      { icon: 'add', label: t('New branch from it'), run: () => newBranch(full, shown) },
      { icon: 'copy', label: t('Copy the name'), run: () => copy(shown) },
    ]
    if (thing.sort === 'branch') {
      const { upstream, gone } = thing.it
      const same = refs?.remotes.find((r) => r.branches.some((b) => b.name === name))
      const [remote, there] = [upstream.split('/')[0], upstream.split('/').slice(1).join('/')]
      list.push({ icon: 'rename', label: t('Rename'), run: () => (question = { title: t('Rename {name}', { name }), fields: [{ key: 'to', label: t('Name'), value: name, name: true }], ok: t('Rename'), run: tried(({ to }) => ({ act: 'rename', name, to }), ({ to }) => t('It is {name} now.', { name: to })) }) })
      if (!upstream && same) list.push({ icon: 'remote', label: t('Follow {name}', { name: `${same.name}/${name}` }), run: () => act({ act: 'follow', name, upstream: `${same.name}/${name}` }, t('{name} follows {upstream}.', { name, upstream: `${same.name}/${name}` })) })
      if (upstream) list.push({ icon: 'remote', label: t('Stop following {name}', { name: upstream }), run: () => act({ act: 'follow', name, upstream: '' }, t('{name} follows nothing now.', { name })) })
      if (web && upstream && !gone) list.push({ icon: 'open', label: t('Open on {host}', { host: hostName(web.split('/')[0]) }), run: () => onopen(page(web, 'branch', there, account?.runs)) }, { icon: 'open', label: t('New pull request'), run: () => onopen(page(web, 'request', there, account?.runs)) })
      if (away) list.push({ icon: 'trash', label: t('Delete'), run: () => drop(name) })
      if (away && upstream && !gone && refs?.remotes.some((r) => r.name === remote)) list.push({ icon: 'trash', label: t('Delete on the host'), run: () => unsend(remote, there, `refs/heads/${there}`) })
    } else if (thing.sort === 'far') {
      if (web && thing.remote === home?.name) list.push({ icon: 'open', label: t('Open on {host}', { host: hostName(web.split('/')[0]) }), run: () => onopen(page(web, 'branch', name, account?.runs)) })
      list.push({ icon: 'trash', label: t('Delete on the host'), run: () => unsend(thing.remote, name, `refs/heads/${name}`) })
    } else {
      if (home && account) list.push({ icon: 'push', label: t('Push to {name}', { name: home.name }), run: () => far(() => api.send(repo.path, home.name, full), t('Pushed {name}.', { name })) })
      list.push({ icon: 'trash', label: t('Delete'), run: () => act({ act: 'drop-ref', name: full }, t('Deleted {name}.', { name })) })
      if (home && account) list.push({ icon: 'trash', label: t('Delete on the host'), run: () => unsend(home.name, name, full) })
    }
    return list
  }

  function onCommit(commit: Commit, inside: boolean): Choice[] {
    const { id, subject } = commit
    return [
      { icon: 'branch', label: t('New branch here'), run: () => newBranch(id, subject) },
      { icon: 'tag', label: t('New tag here'), run: () => newTag(id, subject) },
      ...other(id !== work?.head, { icon: 'commit', label: t('Switch to this commit'), run: () => act({ act: 'detach', id }, t('You are on this commit, without a branch.')) }),
      ...other(!inside && !!work?.head, { icon: 'pick', label: t('Cherry-pick'), run: () => act({ act: 'pick', id }, t('Picked “{name}”.', { name: subject })) }),
      ...other(inside, { icon: 'undo', label: t('Revert'), run: () => act({ act: 'revert', id }, t('Reverted “{name}”.', { name: subject })) }),
      ...other(inside && id !== work?.head, { icon: 'history', label: t('Reset to here, keep the changes'), run: () => act({ act: 'reset', id, soft: false }, t('The commits after it are changes again.')) }),
      { icon: 'copy', label: t('Copy the commit ID'), run: () => copy(id) },
      ...other(!!web && commit.refs !== undefined, { icon: 'open', label: t('Open on {host}', { host: hostName(web.split('/')[0]) }), run: () => onopen(page(web, 'commit', id, account?.runs)) }),
    ]
  }

  /** To a branch. One of a remote gets a branch of the same name here. */
  function go(thing: Thing) {
    if (thing.sort === 'branch') {
      if (thing.it.name !== work?.branch) act({ act: 'switch', name: thing.it.name }, t('You are on {name}.', { name: thing.it.name }))
    } else if (thing.sort === 'far') {
      const { name } = thing.it
      if (refs?.branches.some((b) => b.name === name)) return void act({ act: 'switch', name }, t('You are on {name}.', { name }))
      act({ act: 'branch', name, at: `refs/remotes/${thing.remote}/${name}`, switch: true }, t('You are on {name}.', { name }))
    }
  }

  function choose(thing: Thing) {
    play.tap()
    aside = false
    if (thing.sort === 'stash') {
      kept = thing.it
      tab = 'stash'
    } else if (thing.sort !== 'remote') {
      tab = 'history'
      goal = { id: thing.it.id }
    }
  }

  async function sync(what: Sync) {
    if (busy) return
    await onsync(what)
    await reading
    await read()
    if (work?.clash.length) tab = 'changes'
  }
  const edit = (file = '') =>
    api.edit(repo.path, file).catch((e) => (kindOf(e) === 'editor' ? (picking = { file, why: answer(String(e)) }) : onfail(e, () => edit(file))))
  let picking = $state.raw<{ file: string; why: string }>() // which editor, for this file
</script>

<dialog {@attach (node) => node.showModal()} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), aside ? (aside = false) : onclose())} aria-labelledby="graph-title" bind:clientWidth={width}>
  <header>
    <Letter label={repo.name} color={tone(account?.id ?? 'none', accounts)} size={42} />
    <div class="title">
      <h2 id="graph-title">{repo.name}</h2>
      <p>{repo.remote ?? repo.path}</p>
    </div>
    <div class="keys">
      {#if repo.remote && account}
        <Key icon="fetch" label={t('Fetch')} on={syncing === 'fetch'} disabled={busy || !!syncing} onclick={() => sync('fetch')} />
        <Key icon="pull" label={repo.behind ? t('Pull {commits}', { commits: commitCount(repo.behind) }) : t('Pull')} count={repo.behind} tone={repo.behind ? 'main' : ''} on={syncing === 'pull'} disabled={busy || !!syncing} onclick={() => sync('pull')} />
        <Key icon="push" label={repo.ahead ? t('Push {commits}', { commits: commitCount(repo.ahead) }) : t('Push')} count={repo.ahead} tone={repo.ahead && !repo.behind ? 'main' : ''} on={syncing === 'push'} disabled={busy || !!syncing} onclick={() => sync('push')} />
      {:else if account}
        <Key icon="publish" label={t('Publish repository')} tone="main" onclick={onpublish} />
      {/if}
      <Key icon="stash" label={t('Stash changes')} disabled={busy || !changes} onclick={newStash} />
      <Key icon="edit" label={t('Open in your editor')} onclick={() => edit()} />
      <Key icon="folder" label={t('Show the folder')} onclick={onreveal} />
      <Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />
    </div>
  </header>

  <div class="bar">
    <Segments
      label={t('View')}
      options={[
        { name: changes ? t('Changes {n}', { n: changes }) : t('Changes'), value: 'changes' },
        { name: t('History'), value: 'history' },
      ]}
      value={tab === 'stash' ? 'changes' : tab}
      onpick={(next) => (tab = next as typeof tab)}
    />
    <button class={['branch', { down: aside }]} disabled={!slim} aria-expanded={slim ? aside : undefined} title={work?.upstream ? t('Follows {name}', { name: work.upstream }) : ''} onclick={() => (play.tap(), (aside = !aside))}>
      <Stroke name={work && !work.branch ? 'commit' : 'branch'} size={18} />
      {#key work?.branch}<span class="swap">{work ? work.branch || t('No branch, on {id}', { id: work.head.slice(0, 7) }) : ''}</span>{/key}
    </button>
  </div>

  <div class={['room', { slim, aside }]}>
    <div class="refs" inert={slim && !aside}>
      {#if refs && work}
        <RefsList {refs} {work} {busy} chosen={tab === 'stash' ? (kept?.id ?? '') : tab === 'history' ? (goal?.id ?? '') : ''} {choices} onchoose={choose} onswitch={go} onadd={(what) => adds[what]()} />
      {/if}
    </div>
    <!-- Each one stays as you left it. -->
    <div class="pane">
      {#if error && !work}<p class="wrong">{error}</p>{/if}
      {#if been.changes && work}
        <div class="tab" hidden={tab !== 'changes'}>
          <Changes {repo} {work} stamp={work} {beat} {accounts} {busy} {narrow} {guard} onact={act} onpush={() => sync('push')} {onassign} onedit={edit} onhistory={(file) => ((tab = 'history'), (goal = { file }))} />
        </div>
      {/if}
      {#if been.history}
        <div class="tab" hidden={tab !== 'history'}>
          <History {repo} {day} {wrong} {goal} {stamp} {accounts} {mine} choices={onCommit} {onsay} {onfail} onedit={edit} {onfixed} />
        </div>
      {/if}
      {#if tab === 'stash' && kept}
        {const { id } = $derived(kept)}
        <div class="tab"><StashView path={repo.path} stash={kept} {busy} onapply={(pop) => act({ act: 'unstash', id, pop }, t('Your changes are back.'))} ondrop={() => act({ act: 'drop-stash', id }, t('Dropped that stash.'))} onclose={() => (tab = 'changes')} /></div>
      {/if}
    </div>
  </div>
  <Above />
</dialog>

{#if question}<NameDialog {question} onclose={() => (question = undefined)} />{/if}
{#if picking}{const { file, why } = $derived(picking)}<EditorDialog {why} onchosen={() => edit(file)} onclose={() => (picking = undefined)} />{/if}

<style>
  dialog {
    width: min(1280px, calc(100vw - 24px));
    max-width: none;
    height: min(900px, calc(100vh - 48px));
    max-height: none;
    padding: 18px 20px 20px;
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  header,
  .bar,
  .keys {
    display: flex;
    align-items: center;
  }

  header {
    gap: 14px;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  h2,
  .title p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title p,
  .wrong {
    color: var(--quiet);
  }

  .keys {
    gap: 7px;
  }

  .bar {
    gap: 12px;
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

  @keyframes come {
    from {
      opacity: 0;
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

  @media (max-width: 620px) {
    dialog {
      padding: 12px;
    }

    dialog[open] {
      gap: 11px;
    }

    header {
      flex-wrap: wrap;
      gap: 10px;
    }

    .title {
      min-width: 160px;
    }

    .keys {
      gap: 6px;
      width: 100%;
    }

    .keys > :global(.close) {
      margin-left: auto;
    }
  }

  /* In a low window the files and commits need the room. */
  @media (max-height: 620px) {
    dialog {
      height: calc(100vh - 16px);
    }
  }

  @media (max-height: 620px) and (max-width: 620px) {
    .title p,
    header > :global(svg) {
      display: none;
    }

    h2 {
      font-size: 18px;
      line-height: 24px;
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
