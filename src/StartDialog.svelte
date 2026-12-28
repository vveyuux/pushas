<script lang="ts">
  import { untrack } from 'svelte'
  import { api, type Account, type Act, type Fresh, type Joined, type Repo } from './api'
  import { createPage, hostName, readLink, reposPage, slug, usual, web } from './hosts'
  import { answer, bytes, commitCount, kindOf, t } from './i18n.svelte'
  import IgnoreDialog from './IgnoreDialog.svelte'
  import Letter from './Letter.svelte'
  import { logos } from './logos'
  import Route from './Route.svelte'
  import Segments from './Segments.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'
  import Tag from './Tag.svelte'

  /** From a folder without git to a repo on its host, a new one or one that is there already. The lights on the screen show how far it got. */
  let {
    path,
    fresh,
    there = '',
    repo,
    accounts,
    onchange,
    onopen,
    onnext,
    onresolve,
    onbrowse,
    onaccount,
    onclose,
  }: {
    path: string
    /** Only while the folder has no git. */
    fresh?: Fresh
    /** The link of a repo to connect it to. */
    there?: string
    repo?: Repo
    accounts: Account[]
    onchange: () => Promise<void>
    onopen: (url: string) => void
    /** What to press for an error of this repo. */
    onnext: (error: unknown, link: string, again: (account?: string) => void, account?: Account) => Promise<Act | undefined>
    /** Pulls, and stops where both sides changed the same lines. */
    onresolve: () => void
    /** To choose a folder inside this one instead. */
    onbrowse?: () => void
    /** Adds an account, for a host that has none here yet. */
    onaccount: (next: (id: string) => void) => void
    onclose: () => void
  } = $props()

  /** `ready` is git without a commit, and `joined` is connected to what was there. */
  let stage = $state<'fresh' | 'ready' | 'push' | 'joined' | 'done'>(untrack(() => (fresh ? 'fresh' : 'push')))
  let from = $state<'new' | 'there'>(untrack(() => (there ? 'there' : 'new')))
  let id = $state(untrack(() => repo?.account ?? fresh?.account ?? (accounts.length === 1 ? accounts[0].id : null)))
  let commit = $state(false)
  let first = $state<Fresh | null>(null) // what the first commit would have, when there is none yet
  let link = $state(untrack(() => there))
  let joined = $state<Joined>()
  let busy = $state(false)
  let error = $state('')
  let act = $state<Act>()
  let note = $state('')
  let ruling = $state(false) // the lines of .gitignore

  const name = $derived(path.split(/[\\/]/).pop() || path)
  const account = $derived(accounts.find((a) => a.id === id))
  const host = $derived(account?.host ?? usual(accounts))
  /** Before you chose an account it could be any. */
  const place = $derived(account ? hostName(host) : t('any git host'))
  const user = $derived(account?.username ?? account?.label ?? '')
  const color = $derived(account?.color ?? '#74747e')
  const started = $derived(stage !== 'fresh')
  const joining = $derived((stage === 'fresh' || stage === 'push') && from === 'there')
  const read = $derived(readLink(link, host))
  const step = $derived(joining ? 'there' : stage)
  const SHOWN = 6

  const guess = () => (account?.username ? `${host}/${account.username}/${slug(name)}` : '')
  untrack(() => (link ||= guess()))
  const see = () => api.first(path).then((all) => (first = all), () => {})
  if (untrack(() => stage === 'push')) see()

  async function pick(next: string | null) {
    if (started) {
      // It is a repo by now, so git has to know too.
      try {
        await api.assign([path], next)
      } catch (e) {
        error = answer(String(e))
        return play.fail()
      }
      void onchange()
    }
    if (link === guess() || !link) {
      id = next
      link = guess()
    } else id = next
    play.assign(accounts.findIndex((a) => a.id === next))
  }

  /** The link says which host it is on, so an account from there goes with it. */
  function paste() {
    if (repo?.account || !read || read.host === host) return
    const fits = accounts.filter((a) => a.host === read.host)
    if (fits.length) id = fits[0].id
  }

  function turn(next: 'new' | 'there') {
    from = next
    error = note = ''
  }

  let tries = 0
  async function run(task: () => Promise<void>) {
    if (busy) return
    const turn = ++tries
    busy = true
    error = note = ''
    act = undefined
    try {
      await task()
      play.success()
    } catch (e) {
      const kind = kindOf(e)
      if (kind === 'taken') {
        from = 'there'
        note = t('{path} has files in it already. Connect this folder to it, and yours stay as they are.', { path: read?.path ?? link })
        play.slide()
      } else if (kind === 'empty') {
        from = 'new'
        commit = true
        note = t('{path} is still empty. Start here, then push to it.', { path: read?.path ?? link })
        play.slide()
      } else {
        error = answer(String(e))
        play.fail()
        busy = false
        const next = await onnext(e, address(), (other) => {
          if (other) id = other
          submit()
        }, account)
        if (turn === tries) act = next // it can take seconds, and they may have pressed it again
        return
      }
    }
    busy = false
  }

  /** Clean for Rust, which says what is wrong with the rest. */
  const address = () => (read ? `${read.host}/${read.path}` : link)

  const begin = () =>
    run(async () => {
      await api.begin(path, id!, commit)
      stage = commit ? 'push' : 'ready'
      first = commit ? null : fresh!
      await onchange()
    })

  const publish = () =>
    run(async () => {
      await api.publish(path, address(), !!first)
      stage = 'done'
      await onchange()
    })

  const join = () =>
    run(async () => {
      joined = await api.join(path, id!, address())
      stage = 'joined'
      await onchange()
    })

  const push = () =>
    run(async () => {
      await api.push(path)
      stage = 'done'
      await onchange()
    })

  function submit() {
    if (joining) join()
    else if (stage === 'fresh') begin()
    else if (stage === 'ready') (play.tap(), (stage = 'push'))
    else if (stage === 'push') publish()
    else if (stage === 'joined' && joined?.how === 'apart') onresolve()
    else if (stage === 'joined' && joined?.ahead) push()
    else onclose()
  }

  const files = (list: string[]) => list.slice(0, 3).join(', ') + (list.length > 3 ? ` +${list.length - 3}` : '')
  const news = $derived.by(() => {
    if (!joined) return []
    const { how, came, both, ahead, left } = joined
    const lines = [
      how === 'files' || how === 'mixed'
        ? came && (came === 1 ? t('1 file came in that you did not have') : t('{n} files came in that you did not have', { n: came.toLocaleString('en') }))
        : came && how !== 'apart' && t('{commits} came in', { commits: commitCount(came) }),
      how === 'same' && t('You had everything that is there'),
      both.length && how !== 'apart' && t('Yours stayed where both have one: {files}', { files: files(both) }),
      left.length && t('Stays out of git: {files}', { files: files(left) }),
      ahead && how !== 'apart' && t("{commits} of yours aren't there yet", { commits: commitCount(ahead) }),
    ]
    return lines.filter((line) => typeof line === 'string')
  })
</script>

{#snippet choose()}
  <div class="from">
    <Segments
      label={t('Where it goes')}
      options={[
        { name: t('New repository'), value: 'new' },
        { name: t('Already on {host}', { host: place }), value: 'there' },
      ]}
      value={from}
      onpick={turn}
    />
  </div>
{/snippet}

{#snippet who(says: string)}
  <div class="row">
    <div class="text">
      <strong>{t('Account')}</strong>
      <span>{says} <button type="button" class="more" onclick={() => (play.tap(), onaccount(pick))}>{t('Another host')}</button></span>
    </div>
    <Tag repo={name} {accounts} {account} hosts onpick={pick} />
  </div>
{/snippet}

{#snippet saved(what: Fresh)}
  <span>{what.files === 1 ? t('1 file is the first version') : t('{n} files, {size}, are the first version', { n: what.files.toLocaleString('en'), size: bytes(what.bytes) })}</span>
{/snippet}

{#snippet out(left: string[])}
  {#if left.length}
    <ul title={left.join('\n')}>
      {#each left.slice(0, SHOWN) as file (file)}<li>{file}</li>{/each}
      {#if left.length > SHOWN}<li>+{left.length - SHOWN}</li>{/if}
    </ul>
  {/if}
{/snippet}

<Sheet {step} {error} {act} {busy} onsubmit={submit} {onclose}>
  {#snippet screen()}
    <Route
      {name}
      papers={fresh?.names}
      {color}
      open={!started && !!account}
      git={stage === 'joined' || stage === 'done' || (stage === 'push' && !first) ? 'commit' : started ? 'on' : 'off'}
      end={account ? hostName(host) : t('Any host')}
      lit={stage === 'done' || stage === 'joined' || joining}
      back={stage === 'joined' || joining}
      way={joining ? [false, false] : undefined}
    >
      {#key account && host}
        <span class="sign">
          {#if !account}<Stroke name="remote" size={26} />
          {:else if logos[host]}<svg viewBox="0 0 24 24" width="26" height="26" fill="currentColor"><path d={logos[host].path} /></svg>
          {:else}<Letter label={host} color="currentColor" size={26} />{/if}
        </span>
      {/key}
    </Route>
  {/snippet}

  {#if joining}
    <h2 id="sheet-title">{t('Connect {name} to a remote', { name })}</h2>
    <p>{note || t('For a repo that has files on {host} already. What you miss comes in, and your files stay as they are.', { host: place })}</p>
    {@render choose()}
    {@render who(t('Commits and pushes here will use it.'))}
    <div class="row">
      <label class="text">
        <strong>{t('Link of the repo')}</strong>
        <input class="field" bind:value={link} oninput={paste} placeholder="{host}/name/repo" required autocapitalize="off" autocomplete="off" spellcheck="false" />
      </label>
      <button type="button" class="button low" onclick={() => (play.tap(), onopen(reposPage(host, account?.username)))}>{t('Open {host}', { host: hostName(host) })}</button>
    </div>
  {:else if stage === 'fresh' && fresh}
    <h2 id="sheet-title">{t('Initialize git in {name}', { name })}</h2>
    <p>
      {note || t("This folder isn't a git repo yet. PushAs can make it one, and your files stay as they are.")}
      {#if onbrowse && !note}<button type="button" class="more" onclick={() => (play.tap(), onbrowse())}>{t('Choose a folder inside')}</button>{/if}
    </p>
    {@render choose()}
    {@render who(t('Commits and pushes here will use it.'))}
    <div class="row">
      <div class="text">
        <strong>{t('Make the first commit')}</strong>
        <span>{fresh.files === 1 ? t('Saves 1 file as the first version. Or do it yourself later.') : t('Saves {n} files, {size}, as the first version. Or do it yourself later.', { n: fresh.files.toLocaleString('en'), size: bytes(fresh.bytes) })}</span>
      </div>
      <button
        type="button"
        class="toggle"
        role="switch"
        aria-checked={commit}
        aria-label={t('Make the first commit')}
        onclick={() => ((commit = !commit), play.flip(commit))}
      ></button>
    </div>
    <div class="row">
      <div class="text">
        <strong>{t('Stays out of git')}</strong>
        {@render out(fresh.left)}
        <span>{t('Files named like passwords and keys, and what can be installed or built again. They are listed in .gitignore.')}</span>
      </div>
    </div>
  {:else if stage === 'ready'}
    <h2 id="sheet-title">{t('Git is ready in {name}', { name })}</h2>
    <p>{t('Commits here are made as {label} from now on. Publish it to {host} now, or later from the list.', { label: account?.label ?? '', host: hostName(host) })}</p>
  {:else if stage === 'push'}
    <h2 id="sheet-title">{t('Publish {name} to {host}', { name, host: hostName(host) })}</h2>
    {#if note}<p>{note}</p>{/if}
    {@render choose()}
    {@render who(account ? t('{label} is on {host}, so the repo goes there.', { label: account.label, host: hostName(host) }) : t('The repo goes to the host of the account you choose.'))}
    <div class="row">
      <b class="number">1</b>
      <div class="text">
        <strong>{t('Make an empty repo there')}</strong>
        <span>{t('Signed in as {user}, and without a README.', { user })}</span>
      </div>
      <button type="button" class="button" onclick={() => (play.tap(), onopen(createPage(host, name, account?.username)))}>{t('Open {host}', { host: hostName(host) })}</button>
    </div>
    <div class="row">
      <b class="number">2</b>
      <label class="text">
        <strong>{t('Check its link, then push')}</strong>
        <input class="field" bind:value={link} placeholder="{host}/name/repo" required autocapitalize="off" autocomplete="off" spellcheck="false" />
      </label>
    </div>
    {#if first}
      <div class="row">
        <b class="number">3</b>
        <div class="text">
          <strong>{t('It gets its first commit')}</strong>
          {@render saved(first)}
          {#if first.left.length}{@render out(first.left)}<span>{t('These stay out of git.')}</span>{/if}
        </div>
        <button type="button" class="button" onclick={() => (play.tap(), (ruling = true))}>{t('Choose what stays out')}</button>
      </div>
    {/if}
  {:else if stage === 'joined' && joined}
    <h2 id="sheet-title">{t('{name} is connected', { name })}</h2>
    {#if joined.how === 'apart'}
      <p>{t('You and someone else changed the same lines in {files}. Nothing changed here yet. You can choose which lines stay.', { files: files(joined.both) })}</p>
    {:else}
      <ul class="news" style:--color={color}>{#each news as line, n (line)}<li style:--n={n}>{line}</li>{/each}</ul>
      {#if joined.how === 'files' && joined.both.length}<p>{t('What is different in yours shows up as changes, to commit when you like.')}</p>
      {:else if joined.how === 'mixed' && joined.both.length}<p>{t('Theirs is still in the history.')}</p>{/if}
    {/if}
  {:else}
    <h2 id="sheet-title">{t('{name} is on {host}', { name, host: hostName(host) })}</h2>
    <p>{t('Push the way you always do. It goes out as {user}, from any terminal or editor.', { user })}</p>
  {/if}

  {#snippet footer()}
    {#if joining}
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={busy || !account}>{busy ? t('Connecting…') : t('Connect')}</button>
    {:else if stage === 'fresh'}
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={busy || !account}>{busy ? t('Initializing…') : t('Initialize')}</button>
    {:else if stage === 'ready'}
      <button type="button" class="button" onclick={onclose}>{t('Not now')}</button>
      <button class="button main">{t('Publish to {host}', { host: hostName(host) })}</button>
    {:else if stage === 'push'}
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Not now')}</button>
      <button class="button main" disabled={busy || !account}>{busy ? t('Pushing…') : first ? t('Commit and push') : t('Push')}</button>
    {:else if stage === 'joined' && joined?.how === 'apart'}
      <button type="button" class="button" onclick={onclose}>{t('Not now')}</button>
      <button class="button main">{t('Resolve it here')}</button>
    {:else if stage === 'joined' && joined?.ahead}
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Not now')}</button>
      <button class="button main" disabled={busy}>{busy ? t('Pushing…') : t('Push {commits}', { commits: commitCount(joined.ahead) })}</button>
    {:else}
      {#if repo?.remote}
        <button type="button" class="button" onclick={() => (play.tap(), onopen(web(repo.remote!)))}>{t('Open {host}', { host: hostName(host) })}</button>
      {/if}
      <button class="button main">{t('Done')}</button>
    {/if}
  {/snippet}
</Sheet>

{#if ruling}<IgnoreDialog {path} filled onsave={async (deed) => (await api.act(path, deed), play.success(), await see(), true)} onclose={() => (ruling = false)} />{/if}

<style>
  /* The sign of another host comes up in place. */
  .sign {
    display: grid;
    place-items: center;
    animation: swap 380ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }

  @keyframes swap {
    from {
      opacity: 0;
      transform: scale(0.4) rotate(-14deg);
    }
  }

  .field {
    margin-top: 5px;
  }

  .from {
    display: flex;
    margin-top: 16px;
  }

  /* Beside the field, not beside its name. */
  .low {
    align-self: flex-end;
    margin-bottom: 3px;
  }

  .more {
    padding: 0;
    border: 0;
    background: none;
    color: var(--ink);
    font-weight: 600;
    text-decoration: underline;
    text-decoration-color: color-mix(in srgb, currentColor 40%, transparent);
    text-underline-offset: 3px;
  }

  .more:hover {
    text-decoration-color: currentColor;
  }

  .number {
    align-self: flex-start;
    width: 24px;
    border-radius: 50%;
    background: var(--well);
    box-shadow: var(--well-shadow);
    font-size: 13px;
    font-weight: 600;
    line-height: 24px;
    text-align: center;
  }

  .text ul {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 5px 0 4px;
    padding: 0;
    list-style: none;
  }

  .text li {
    max-width: 180px;
    padding: 2px 9px;
    overflow: hidden;
    border-radius: 999px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* One light per line, as they came in. */
  .news {
    display: grid;
    gap: 7px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }

  .news li {
    position: relative;
    padding-left: 20px;
    overflow-wrap: anywhere;
    animation: come 360ms var(--ease-out) calc(420ms + var(--n) * 90ms) backwards;
  }

  .news li::before {
    content: '';
    position: absolute;
    top: 6px;
    left: 2px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--color);
    box-shadow: var(--led), 0 0 7px var(--color);
  }

  .news + p {
    margin-top: 12px;
  }

  @keyframes come {
    from {
      opacity: 0;
      transform: translateX(10px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .sign,
    .news li {
      animation: none;
    }
  }
</style>
