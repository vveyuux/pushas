<script lang="ts">
  import { listen } from '@tauri-apps/api/event'
  import { open } from '@tauri-apps/plugin-dialog'
  import { onDestroy, untrack } from 'svelte'
  import { api, type Account, type Act, type Progress } from './api'
  import { hostName, readLink, reposPage } from './hosts'
  import { answer, kindOf, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import { logos } from './logos'
  import Route from './Route.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Tag from './Tag.svelte'

  /** Gets a repo from its host with the right account. The lights run from there to the new folder. */
  let {
    accounts,
    folders,
    near,
    onchange,
    onopen,
    onshow,
    onnext,
    onjoin,
    onadd,
    onclose,
  }: {
    accounts: Account[]
    /** Folders with an account of their own, and that account. */
    folders: Record<string, string>
    /** The folder most repos of an account are in, or of all. */
    near: (account?: string) => string
    onchange: () => Promise<void>
    onopen: (url: string) => void
    onshow: (path: string) => void
    onnext: (error: unknown, link: string, again: (account?: string) => void, account?: Account) => Promise<Act | undefined>
    /** Something with that name is there already: connect it to the repo, or list it. */
    onjoin: (path: string, link: string, account: string) => void
    onadd: (path: string) => void
    onclose: () => void
  } = $props()

  const home = (id?: string) => Object.keys(folders).find((folder) => folders[folder] === id) ?? near(id)

  let text = $state('')
  let id = $state<string | null>(untrack(() => (accounts.length === 1 ? accounts[0].id : null)))
  let chosen = $state(false) // the account, by hand
  let into = $state(untrack(() => home(accounts.length === 1 ? accounts[0].id : undefined)))
  let moved = $state(false) // the folder, by hand
  let stage = $state<'ask' | 'done'>('ask')
  let progress = $state<Progress>()
  let whole = $state(true)
  let busy = $state(false)
  let error = $state('')
  let act = $state<Act>()

  const account = $derived(accounts.find((a) => a.id === id))
  const read = $derived(readLink(text, account?.host ?? 'github.com'))
  const host = $derived(read?.host ?? account?.host ?? 'github.com')
  const name = $derived(read?.path.split('/').pop() ?? '')
  const join = (folder: string, name: string) => `${folder}${folder.includes('\\') ? '\\' : '/'}${name}`
  const target = $derived(into && name ? join(into, name) : '')
  const link = $derived(read ? `${read.host}/${read.path}` : text)

  const quiet = listen<Progress>('clone', ({ payload }) => {
    if (busy) progress = payload
  })
  onDestroy(() => quiet.then((stop) => stop(), () => {}))

  function pick(next: string | null) {
    id = next
    chosen = true
    if (!moved) into = home(next ?? undefined)
    play.assign(accounts.findIndex((a) => a.id === next))
  }

  /** The account of that host, and the one that owns the repo when there are more. */
  function guess() {
    error = ''
    act = undefined
    if (chosen || !read) return
    const there = accounts.filter((a) => a.host === read.host)
    const owner = there.find((a) => a.username?.toLowerCase() === read.path.split('/')[0].toLowerCase())
    const best = owner ?? there.find((a) => folders[into] === a.id) ?? (there.length === 1 ? there[0] : undefined)
    if (!best || best.id === id) return
    id = best.id
    if (!moved) into = home(best.id)
  }

  async function move() {
    play.tap()
    const next = await open({ directory: true, defaultPath: into || undefined, title: t('Where should it go?') })
    if (!next) return
    into = next
    moved = true
    if (!chosen && folders[next]) id = folders[next]
  }

  let tries = 0
  async function submit() {
    if (stage === 'done') return onclose()
    if (busy || !account || !target) return
    const turn = ++tries
    play.tap()
    busy = true
    error = ''
    act = undefined
    progress = undefined
    try {
      whole = await api.clone(link, account.id, target)
      stage = 'done'
      play.success()
      await onchange()
      busy = false
    } catch (e) {
      const kind = kindOf(e)
      busy = false
      if (kind === 'stopped') return
      error = answer(String(e))
      play.fail()
      if (kind === 'exists') act = { label: t('Connect that folder instead'), run: () => onjoin(target, link, account.id) }
      else if (kind === 'there') act = { label: t('Add to the list'), run: () => onadd(target) }
      else {
        const next = await onnext(e, link, (other) => {
          if (other) id = other
          submit()
        }, account)
        if (turn === tries) act = next // it can take seconds, and they may have pressed Clone again
      }
    }
  }
</script>

<Sheet step={stage} {error} {act} {busy} onsubmit={submit} {onclose}>
  {#snippet screen()}
    <Route
      name={name || t('Your folder')}
      papers={stage === 'done' ? undefined : [' ']}
      color={account?.color ?? '#74747e'}
      open={stage === 'done'}
      git={stage === 'done' ? 'commit' : busy ? 'on' : 'off'}
      end={hostName(host)}
      lit={!!read || busy || stage === 'done'}
      back
      way={[stage === 'done', busy || stage === 'done']}
      share={busy ? (progress?.share ?? 0) : undefined}
    >
      {#if logos[host]}<svg viewBox="0 0 24 24" width="26" height="26" fill="currentColor"><path d={logos[host].path} /></svg>
      {:else}<Letter label={host} color="currentColor" size={26} />{/if}
    </Route>
  {/snippet}

  {#if stage === 'ask'}
    <h2 id="sheet-title">{t('Clone a repo')}</h2>
    <div class="row">
      <label class="text">
        <strong>{t('Link of the repo')}</strong>
        <input class="field" bind:value={text} oninput={guess} {@attach (node) => node.focus()} disabled={busy} placeholder="{host}/name/repo" required autocapitalize="off" autocomplete="off" spellcheck="false" />
      </label>
      <button type="button" class="button low" onclick={() => (play.tap(), onopen(reposPage(host, account?.username)))}>{t('Open {host}', { host: hostName(host) })}</button>
    </div>
    <div class="row">
      <div class="text">
        <strong>{t('Account')}</strong>
        <span>{t('It gets the repo, and commits and pushes there later.')}</span>
      </div>
      <Tag repo={name} {accounts} {account} onpick={pick} />
    </div>
    <div class="row">
      <div class="text">
        <strong>{t('Goes in')}</strong>
        <span class="path" title={target || into}>{target || into || t('Choose a folder first')}</span>
      </div>
      <button type="button" class="button" disabled={busy} onclick={move}>{into ? t('Change') : t('Choose')}</button>
    </div>
  {:else}
    <h2 id="sheet-title">{t('{name} is here', { name })}</h2>
    <p>{t('It is in the list, and uses {label} from now on.', { label: account?.label ?? '' })}</p>
    {#if !whole}<p>{t("Some submodules in it didn't come. They may need another account.")}</p>{/if}
  {/if}

  {#snippet footer()}
    {#if stage === 'done'}
      <button type="button" class="button" onclick={() => (play.tap(), onshow(target))}>{t('Show the folder')}</button>
      <button class="button main">{t('Done')}</button>
    {:else if busy}
      <span class="far" role="status">{progress ? (progress.unpacking ? t('Writing files…') : progress.size) : t('Connecting…')}</span>
      <button type="button" class="button" onclick={() => (play.tap(), api.stopClone())}>{t('Stop')}</button>
    {:else}
      <button type="button" class="button" onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={!account || !target}>{t('Clone')}</button>
    {/if}
  {/snippet}
</Sheet>

<style>
  .field {
    margin-top: 5px;
  }

  .low {
    align-self: flex-end;
    margin-bottom: 3px;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .far {
    margin-right: auto;
    align-self: center;
    color: var(--quiet);
    font-variant-numeric: tabular-nums;
  }
</style>
