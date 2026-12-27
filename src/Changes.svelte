<script lang="ts" module>
  /** What you wrote and didn't commit yet, by repo. It is still there when you open the window again. */
  const drafts: Record<string, { subject: string; body: string }> = {}
</script>

<script lang="ts">
  import { ask } from './ask.svelte'
  import type { Account, Deed, Item, Of, Repo, Work } from './api'
  import ClashView from './ClashView.svelte'
  import DiffView from './DiffView.svelte'
  import { t, fileCount } from './i18n.svelte'
  import Key from './Key.svelte'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'
  import Tag from './Tag.svelte'

  /** What isn't in a commit yet, what changed in it, and the box to commit it. */
  let {
    repo,
    work,
    stamp,
    beat,
    accounts,
    busy,
    narrow,
    guard,
    onact,
    onpush,
    onassign,
    onedit,
    onhistory,
  }: {
    repo: Repo
    work: Work
    stamp: unknown
    beat: number
    accounts: Account[]
    busy: boolean
    /** The change of a file lies over the list. */
    narrow: boolean
    /** Git refuses commits without an account. */
    guard: boolean
    /** True when it worked. */
    onact: (deed: Deed, said: string) => Promise<boolean>
    onpush: () => void
    onassign: (id: string | null) => void
    onedit: (file: string) => void
    onhistory: (file: string) => void
  } = $props()

  type Section = 'clash' | 'staged' | 'changed'
  type Row = { key: string; section: Section; item?: Item }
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

  const account = $derived(accounts.find((a) => a.id === repo.account))
  const staged = $derived(new Set(work.staged.map((i) => i.path)))
  const rows = $derived.by(() => {
    const some = (section: Section, items: Item[]): Row[] => [
      { key: `${section}\n`, section },
      // One that is only in one of the lists keeps its key, so it slides from one to the other.
      ...items.map((item) => ({ key: section === 'changed' && staged.has(item.path) ? `${item.path}\n2` : item.path, section, item })),
    ]
    return [...(work.clash.length ? some('clash', work.clash) : []), ...some('staged', work.staged), ...some('changed', work.changed)]
  })
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 4))
  // By key, and not from top to bottom: an element that gets another place on the page jumps there and doesn't slide.
  const seen = $derived(rows.slice(first, Math.ceil((top + height) / ROW) + 4).map((row, i) => ({ row, at: first + i })).sort((a, b) => (a.row.key < b.row.key ? -1 : 1)))
  const names = $derived({ clash: t('Conflicts'), staged: t('Staged'), changed: t('Changes') })
  const lists = $derived({ clash: work.clash, staged: work.staged, changed: work.changed })
  const files = (section: Section) => lists[section].filter((i) => !i.repo || !i.path.endsWith('/')).flatMap((i) => (i.from && section === 'staged' ? [i.from, i.path] : [i.path]))

  // The file you look at, also after it went to the other list. Else the first one.
  const at = $derived.by(() => {
    const same = rows.findIndex((r) => r.item && r.section === chosen?.section && r.item.path === chosen.path)
    const moved = same < 0 ? rows.findIndex((r) => r.item && r.item.path === chosen?.path) : same
    return moved < 0 ? rows.findIndex((r) => r.item) : moved
  })
  const now = $derived(rows[at])
  const of = $derived<Of | undefined>(now?.item && now.section !== 'clash' ? { file: now.item.path, from: now.item.from, staged: now.section === 'staged', new: now.item.kind === '?' } : undefined)
  $effect(() => {
    if (!now?.item) open = false
  })

  function choose(row: number, show = true) {
    const { section, item } = rows[row] ?? {}
    if (!section || !item) return
    if (row !== at) play.tick(row % 11)
    chosen = { section, path: item.path }
    if (show) open = true
  }

  function move(by: number) {
    let next = at + by
    while (rows[next] && !rows[next].item) next += by
    if (!rows[next]) return
    choose(next, false)
    const y = next * ROW
    if (list && y < list.scrollTop + ROW) list.scrollTop = y - ROW
    else if (list && y > list.scrollTop + height - ROW * 2) list.scrollTop = y - height + ROW * 2
  }

  /** Into the commit, or out of it again. */
  function toggle(row: Row | undefined) {
    if (busy || !row?.item || row.section === 'clash' || (row.item.repo && row.item.path.endsWith('/'))) return
    const { section, item } = row
    play.file(section === 'changed')
    onact({ act: section === 'staged' ? 'unstage' : 'stage', files: item.from && section === 'staged' ? [item.from, item.path] : [item.path] }, '')
  }

  function all(section: Section) {
    play.file(section === 'changed')
    onact({ act: section === 'staged' ? 'unstage' : 'stage', files: files(section) }, '')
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
    if (event.target !== list) return
    if (event.key === 'ArrowDown') move(1)
    else if (event.key === 'ArrowUp') move(-1)
    else if (event.key === ' ') toggle(now)
    else if (event.key === 'Enter') open = true
    else if ((event.key === 'Backspace' || event.key === 'Delete') && now?.section === 'changed') discard([now.item!])
    else return
    event.preventDefault()
  }

  // ---- The commit

  // svelte-ignore state_referenced_locally
  let draft = $state((drafts[repo.path] ??= { subject: '', body: '' }))
  let amend = $state(false)
  $effect(() => void (drafts[repo.path] = { ...draft }))
  const fixed = $derived(!work.last || work.last.pushed)
  $effect(() => {
    if (fixed) amend = false
  })

  function change(on: boolean) {
    play.flip(on)
    amend = on
    if (on && !draft.subject && !draft.body) draft = { subject: work.last!.subject, body: work.last!.body }
    else if (!on && draft.subject === work.last?.subject) draft = { subject: '', body: '' }
  }

  const count = $derived(work.staged.length || work.changed.length)
  const ready = $derived(!busy && !!draft.subject.trim() && (count > 0 || amend) && !(guard && !account))
  async function commit(push = false) {
    if (!ready) return
    // Without anything staged it takes all of it, and the button says so.
    if (!work.staged.length && work.changed.length && !amend && !(await onact({ act: 'stage', files: files('changed') }, ''))) return
    play.stamp()
    const message = [draft.subject.trim(), draft.body.trim()].filter(Boolean).join('\n\n')
    if (!(await onact({ act: 'commit', message, amend }, amend ? t('Changed the last commit.') : t('Committed “{subject}”.', { subject: draft.subject.trim() })))) return
    draft = { subject: '', body: '' }
    amend = false
    if (push) onpush()
  }

  const doing = $derived.by(() => {
    const h = work.halfway
    if (!h) return ''
    const names = { ours: h.ours, theirs: h.theirs }
    if (h.what === 'merge') return t('Merging {theirs} into {ours}', names)
    if (h.what === 'rebase') return t('Rebasing {theirs} onto {ours}', names)
    if (h.what === 'cherry-pick') return t('Cherry-picking “{theirs}”', names)
    if (h.what === 'revert') return t('Reverting “{theirs}”', names)
    if (h.what === 'stash') return t('The stash clashes with what is here')
    return h.what === 'bisect' ? t('A bisect is going on') : t('Patches are being applied')
  })
  async function abort() {
    const question = t('Go back to before it began? What you chose or changed since then is lost.')
    if (await ask(question, { title: t('Abort'), kind: 'warning', okLabel: t('Abort') })) onact({ act: 'abort' }, t('Everything is as it was before.'))
  }
</script>

{#snippet keys(of: Of)}
  <Key icon="history" label={t('History of this file')} tone="plain" onclick={() => onhistory(of.file)} />
  <Key icon="edit" label={t('Open in your editor')} tone="plain" onclick={() => onedit(of.file)} />
  {#if of.staged}
    <Key icon="less" label={t('Unstage')} disabled={busy} onclick={() => toggle(now)} />
  {:else}
    <Key icon="undo" label={t('Discard')} disabled={busy || now?.item?.repo} onclick={() => now?.item && discard([now.item])} />
    <Key icon="add" label={t('Stage')} disabled={busy || (now?.item?.repo && of.file.endsWith('/'))} onclick={() => toggle(now)} />
  {/if}
  {#if narrow}<Key icon="close" label={t('Back to the files')} tone="plain" onclick={() => (open = false)} />{/if}
{/snippet}

<div class={['changes', { narrow, open }]}>
  <section class="left" inert={narrow && open}>
    <!-- The list keeps the focus and handles the keys. -->
    <div class="list" role="listbox" tabindex="0" aria-label={t('Changes')} aria-activedescendant={now?.item ? `file-${at}` : undefined} bind:this={list} bind:clientHeight={height} onscroll={() => (top = list!.scrollTop)} onkeydown={onlist}>
      <div class="all" style:height="{rows.length * ROW}px" style:--row="{ROW}px">
        {#if now?.item}<span class="glow" style:transform="translateY({at * ROW}px)"></span>{/if}
        {#each seen as { row, at: n } (row.key)}
          {#if row.item}
            {const item = $derived(row.item)}
            {const [letter, color, name] = $derived(sign(item))}
            {const cut = $derived(item.path.replace(/\/$/, '').lastIndexOf('/') + 1)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
            <div id="file-{n}" class="file" role="option" aria-selected={n === at} title="{name} · {item.path}" style:transform="translateY({n * ROW}px)" onclick={() => choose(n)} ondblclick={() => toggle(row)}>
              <Letter label={letter} {color} size={15} />
              <span class="path"><strong>{item.path.slice(cut)}</strong><span>{item.path.slice(0, cut)}</span></span>
              <!-- Double clicks on these would do it twice. -->
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <span class="keys" onclick={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()}>
                {#if row.section === 'staged'}
                  <Key icon="less" label={t('Unstage {file}', { file: item.path })} tone="plain" small disabled={busy} onclick={() => toggle(row)} />
                {:else if row.section === 'changed' && !(item.repo && item.path.endsWith('/'))}
                  {#if !item.repo}<Key icon="undo" label={t('Discard {file}', { file: item.path })} tone="plain" small disabled={busy} onclick={() => discard([item])} />{/if}
                  <Key icon="add" label={t('Stage {file}', { file: item.path })} tone="plain" small disabled={busy} onclick={() => toggle(row)} />
                {/if}
              </span>
            </div>
          {:else}
            <div class={['head', row.section]} style:transform="translateY({n * ROW}px)">
              <h3>{names[row.section]}</h3><span class="many">{lists[row.section].length}</span>
              {#if row.section === 'staged' && work.staged.length}
                <Key icon="less" label={t('Unstage all')} tone="plain" small disabled={busy} onclick={() => all('staged')} />
              {:else if row.section === 'changed' && work.changed.length}
                <Key icon="undo" label={t('Discard all')} tone="plain" small disabled={busy} onclick={() => discard(work.changed)} />
                <Key icon="add" label={t('Stage all')} tone="plain" small disabled={busy} onclick={() => all('changed')} />
              {/if}
            </div>
          {/if}
        {/each}
      </div>
      {#if !work.staged.length && !work.changed.length && !work.clash.length}
        <p class="none">{work.head ? t('Everything is in a commit.') : t('No files here yet.')}</p>
      {/if}
    </div>

    <div class="box">
      {#if work.halfway}
        <strong class="doing">{doing}{#if work.halfway.of > 1}<span>{t('{done} of {total}', { done: work.halfway.at, total: work.halfway.of })}</span>{/if}</strong>
        <p>{work.clash.length
            ? work.clash.length === 1 ? t('1 file changed on both sides. Choose what stays in it.') : t('{n} files changed on both sides. Choose what stays in them.', { n: work.clash.length })
            : work.halfway.what === 'patch' || work.halfway.what === 'bisect' ? t('Finish it in a terminal, where it began.') : t('Every conflict is resolved. Go on to finish it.')}</p>
        <div class="row end">
          {#if work.halfway.abort}<button class="button" disabled={busy} onclick={abort}>{t('Abort')}</button>{/if}
          {#if work.halfway.what !== 'patch' && work.halfway.what !== 'bisect' && work.halfway.what !== 'stash'}
            <button class="button main" disabled={busy || work.clash.length > 0} onclick={() => onact({ act: 'continue' }, work.halfway!.what === 'merge' ? t('Merged.') : t('Done.'))}>{t('Continue')}</button>
          {/if}
        </div>
      {:else}
        <div class="row who">
          <Tag repo={repo.name} {accounts} {account} onpick={onassign} />
          <span title={work.halfway ? '' : repo.email}>{repo.email || t('No email yet')}</span>
        </div>
        <input class="field" placeholder={t('What does this commit do?')} aria-label={t('What does this commit do?')} autocomplete="off" bind:value={draft.subject} onkeydown={(e) => e.key === 'Enter' && !e.isComposing && (e.metaKey || e.ctrlKey ? commit() : e.currentTarget.nextElementSibling instanceof HTMLElement && e.currentTarget.nextElementSibling.focus())} />
        <textarea class="field" rows="2" placeholder={t('Why, if it needs saying')} aria-label={t('Description')} bind:value={draft.body} onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && (e.preventDefault(), commit())}></textarea>
        <div class="row amend" title={work.last?.pushed ? t('The last commit is on the host already, so it stays as it is.') : work.last?.subject}>
          <span id="amend">{t('Change the last commit')}<small>{!work.last ? t('There is none yet') : work.last.pushed ? t('It is pushed, so it stays') : work.last.subject}</small></span>
          <button class="toggle" role="switch" aria-checked={amend} aria-labelledby="amend" disabled={fixed} onclick={() => change(!amend)}></button>
        </div>
        <div class="row">
          <button class="button main go" disabled={!ready} onclick={() => commit()}>
            {amend ? t('Amend') : work.staged.length || !count ? t('Commit {files}', { files: fileCount(work.staged.length) }) : t('Stage all and commit')}
          </button>
          <Key icon="push" label={amend ? t('Amend and push') : t('Commit and push')} disabled={!ready || !repo.remote || !account} onclick={() => commit(true)} />
        </div>
      {/if}
    </div>
  </section>

  <section class="right" inert={narrow && !open}>
    {#if now?.section === 'clash' && work.halfway}
      <ClashView path={repo.path} file={now?.item?.path ?? ''} halfway={work.halfway} stamp={`${stamp} ${beat}`} {busy} {onact} onedit={() => now?.item && onedit(now.item.path)} onback={narrow ? () => (open = false) : undefined} />
    {:else}
      <DiffView path={repo.path} {of} {stamp} {beat} {busy} empty={count ? t('Choose a file to see what changed.') : t('What you change in your editor shows up here.')} {onact} {keys} />
    {/if}
  </section>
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

  .list {
    position: relative;
    flex: 1;
    min-height: 0;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 14px;
    outline-offset: -2px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .all {
    position: relative;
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
    padding: 0 6px 0 10px;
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

  .head {
    display: flex;
    gap: 7px;
    align-items: center;
    padding: 0 6px 0 10px;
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

  .row {
    display: flex;
    gap: 10px;
    align-items: center;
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
  .box p {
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

  @media (prefers-reduced-motion: no-preference) {
    .file,
    .head,
    .glow {
      transition: transform 240ms cubic-bezier(0.4, 0, 0.2, 1);
    }
  }

  @media (max-height: 620px) {
    .box {
      height: 178px;
    }

    textarea {
      display: none;
    }
  }
</style>
