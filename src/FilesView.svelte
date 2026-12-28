<script lang="ts">
  import { untrack } from 'svelte'
  import { api, type Content, type Lock } from './api'
  import { columns } from './diff'
  import { find, pieces as hits } from './find'
  import { leaves, nest } from './folders'
  import { answer, bytes, fileCount, holder, t } from './i18n.svelte'
  import Held from './Held.svelte'
  import Key from './Key.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'
  import { heavy, pieces, reads } from './syntax'

  /** Every file as it was at a commit, a branch or a tag, to look around in without switching to it. */
  let {
    path,
    at,
    head,
    stamp,
    locks,
    onlock,
    onblame,
    onback,
    oncopy,
    onclose,
  }: {
    path: string
    /** An ID or the full name of a branch or tag, and what to call it. */
    at: { ref: string; name: string }
    /** The commit you are on. */
    head: string
    /** Another one means that a branch can have moved. */
    stamp: unknown
    /** Undefined when nobody can lock files here. */
    locks?: Lock[]
    /** Locks a file, or takes that away again. */
    onlock: (file: string, lock?: Lock) => void
    onblame: (file: string, commit: string) => void
    /** Gets this version of a file back. */
    onback: (file: string, commit: string) => void
    oncopy: (text: string, name: string) => void
    onclose: () => void
  } = $props()

  const [ROW, LINE] = [30, 20]
  type It = { path: string; label: string; also: string }
  type Row = { key: string; depth: number; name: string; it?: It; shut?: boolean }

  let id = $state('')
  let all = $state.raw<It[]>()
  let error = $state('')
  let words = $state('')
  let open = $state<Record<string, boolean>>({}) // folders that show what is in them
  let opened = $state('') // the last one, whose rows come in
  let here = $state('') // the row, which can be a folder
  let file = $state('')
  let shown = $state.raw<{ file: string; content?: Content; url?: string; error?: string }>()
  let reading = $state(false) // the file, over the list in a small window
  let width = $state(0)

  let turn = 0
  $effect(() => {
    void stamp
    const [repo, ref, mine] = [path, at.ref, ++turn]
    api.files(repo, ref).then(
      (next) => {
        if (mine !== turn || next.id === untrack(() => id)) return
        all = next.files.map((path) => ({ path, label: path.replace(/\/$/, '').split('/').at(-1)!, also: path }))
        ;[id, error] = [next.id, '']
        if (!untrack(() => file)) file = here = all.find((it) => /^readme(\.\w+)?$/i.test(it.path))?.path ?? ''
      },
      (e) => mine === turn && (error = answer(String(e))),
    )
  })

  const root = $derived(nest(all ?? []))
  const found = $derived(words.trim() ? find(all ?? [], words) : undefined)
  const rows = $derived<Row[]>(
    found
      ? found.map((it) => ({ key: it.path, depth: 0, name: it.label, it }))
      : leaves(root, (folder) => !open[folder]).map((leaf) =>
          leaf.folder === undefined ? { key: leaf.item.path, depth: leaf.depth, name: leaf.item.label, it: leaf.item } : { key: `${leaf.folder}//`, depth: leaf.depth, name: leaf.name, shut: !open[leaf.folder] },
        ),
  )

  let list = $state<HTMLElement>()
  let top = $state(0)
  let height = $state(0)
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 6))
  const seen = $derived(rows.slice(first, Math.ceil((top + height) / ROW) + 6).map((row, i) => ({ row, n: first + i })))
  const spot = $derived(rows.findIndex((row) => row.key === here))
  const narrow = $derived(width > 0 && width < 620)

  function toggle(row: Row, to = !!row.shut) {
    const folder = row.key.slice(0, -2)
    if (open[folder] === to) return
    play.folder(to)
    open[folder] = to
    opened = to ? `${folder}/` : ''
  }
  function choose(n: number, look = true) {
    const row = rows[n]
    if (!row) return
    if (row.key !== here) play.tick(n % 11)
    here = row.key
    if (row.it) file = row.it.path
    if (look && row.it) reading = true
    else if (look) toggle(row)
  }
  function onkeydown(event: KeyboardEvent) {
    const row = rows[spot]
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (by) choose(Math.max(0, spot < 0 ? 0 : spot + by), false)
    else if (event.key === 'Enter') choose(Math.max(0, spot))
    else if (event.key === 'ArrowRight' && row && !row.it) row.shut ? toggle(row, true) : choose(spot + 1, false)
    else if (event.key === 'ArrowLeft' && row && !row.it && !row.shut) toggle(row, false)
    else if (event.key === 'ArrowLeft' && row && row.depth) choose(rows.findLastIndex((other, i) => i < spot && other.depth < row.depth), false)
    else if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
    event.preventDefault()
    requestAnimationFrame(() => {
      const y = spot * ROW
      if (!list || spot < 0) return
      if (y < list.scrollTop) list.scrollTop = y
      else if (y > list.scrollTop + height - ROW * 1.5) list.scrollTop = y - height + ROW * 1.5
    })
  }

  // ---- The file. The old one stays until the new one is here.

  const types: Record<string, string> = { svg: 'image/svg+xml', ico: 'image/x-icon' }
  let look = 0
  $effect(() => {
    const [repo, commit, name, mine] = [path, id, file, ++look]
    if (!commit || !name) return
    const read = async () => {
      if (name.endsWith('/')) return { file: name }
      const content = await api.content(repo, commit, name)
      if (content.kind !== 'image') return { file: name, content }
      const end = name.split('.').pop()!.toLowerCase()
      return { file: name, content, url: URL.createObjectURL(new Blob([await api.picture(repo, { file: name, commit }, true)], { type: types[end] ?? `image/${end}` })) }
    }
    read()
      .catch((e) => ({ file: name, error: answer(String(e)) }))
      .then((next: NonNullable<typeof shown>) => {
        if (mine !== look) return void (next.url && URL.revokeObjectURL(next.url))
        if (shown?.url) URL.revokeObjectURL(shown.url)
        shown = next
        view?.scrollTo(0, (down = 0))
      })
  })
  $effect(() => () => shown?.url && URL.revokeObjectURL(shown.url))

  let view = $state<HTMLElement>()
  let down = $state(0)
  let tall = $state(0)
  const lines = $derived.by(() => {
    const all = shown?.content?.text.replaceAll('\r\n', '\n').split('\n') ?? []
    if (all.at(-1) === '') all.pop()
    return all
  })
  const wide = $derived(lines.reduce((most, line) => Math.max(most, columns(line)), 0))
  const digits = $derived(`${lines.length}`.length)
  const begin = $derived(Math.max(0, Math.floor(down / LINE) - 8))
  const visible = $derived(lines.slice(begin, Math.ceil((down + tall) / LINE) + 8).map((text, i) => ({ text, n: begin + i })))
  const lang = $derived(reads(shown?.file ?? ''))
  const name = $derived(shown?.file.replace(/\/$/, '') ?? '')
  const cut = $derived(name.lastIndexOf('/') + 1)
  const kind = $derived(shown?.content?.kind)
  const held = $derived(new Map(locks?.map((lock) => [lock.path, lock])))
  const lock = $derived(held.get(name))
  const note = $derived.by(() => {
    if (!shown) return all && !file ? t('Choose a file to read it.') : ''
    if (shown.error) return shown.error
    if (!kind) return t('This is a repo of its own.')
    if (kind === 'binary') return t('This file is no text, so there are no lines to show.')
    if (kind === 'big') return t('This file is too big to show here.')
    if (kind === 'lfs') return t('Git LFS keeps this file. It is {now}.', { now: bytes(shown.content!.size) })
    return kind === 'text' && !lines.length ? t('This file is empty.') : ''
  })
</script>

<div class={['files', { narrow, reading }]} bind:clientWidth={width}>
  <section class="left" inert={narrow && reading}>
    <header>
      <div class="name" title={at.name}>
        <strong>{at.name}</strong>
        <span>{all ? `${fileCount(all.length)} · ${id.slice(0, 7)}` : t('Reading the files…')}</span>
      </div>
      <Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />
    </header>
    <div class="find">
      <Stroke name="find" size={17} />
      <input class="field" type="search" placeholder={t('Find a file')} aria-label={t('Find a file')} autocomplete="off" spellcheck="false" bind:value={() => words, (next) => ((words = next), (opened = ''), list?.scrollTo(0, 0), found?.[0] && (here = found[0].path))} onkeydown={(e) => (e.key === 'ArrowLeft' || e.key === 'ArrowRight' ? 0 : onkeydown(e))} />
    </div>
    <!-- The list keeps the focus and handles the keys. -->
    <div class="list" role="tree" tabindex="0" aria-label={t('All files')} aria-activedescendant={spot < 0 ? undefined : `all-${spot}`} bind:this={list} bind:clientHeight={height} onscroll={() => (top = list!.scrollTop)} {onkeydown}>
      <div class={['all', { opened }]} style:height="{rows.length * ROW}px">
        {#each seen as { row, n } (row.key)}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
          <div id="all-{n}" class={['row', { fresh: opened && row.key.startsWith(opened) }]} role="treeitem" aria-selected={n === spot} aria-expanded={row.it ? undefined : !row.shut} aria-level={row.depth + 1} title={row.key.replace(/\/+$/, '')} style:transform="translateY({n * ROW}px)" style:--depth={row.depth} onclick={() => choose(n)}>
            <i class={{ none: row.it, shut: row.shut }}></i>
            <Stroke name={!row.it ? 'folder' : row.key.endsWith('/') ? 'module' : 'file'} size={17} />
            <strong>{#each hits(row.name, words) as { part, hit }, i (i)}{#if hit}<b>{part}</b>{:else}{part}{/if}{/each}</strong>
            {#if found}<span>{row.key.slice(0, -row.name.length)}</span>{/if}
            {const lock = $derived(held.get(row.key))}
            {#if lock}<Held {lock} />{/if}
          </div>
        {/each}
      </div>
      {#if error}<p class="nothing">{error}</p>{:else if found && !found.length}<p class="nothing">{t('No file is called “{words}”.', { words: words.trim() })}</p>{/if}
    </div>
  </section>

  <section class="right" inert={narrow && !reading}>
    <header>
      <div class="name" title={name}>
        <strong>{name.slice(cut)}</strong>
        <span>{lock ? holder(lock) : name.slice(0, cut)}</span>
      </div>
      {#if kind === 'text'}
        <Key icon="copy" label={t('Copy all of it')} tone="plain" onclick={() => oncopy(shown!.content!.text, name.slice(cut))} />
        <Key icon="blame" label={t('Who wrote each line')} tone="plain" onclick={() => onblame(shown!.file, id)} />
      {/if}
      {#if locks && kind && (lock || heavy(name))}<Key icon={lock ? 'unlock' : 'lock'} label={lock ? t('Unlock') : t('Lock it, so everyone sees you work on it')} tone="plain" onclick={() => onlock(name, lock)} />{/if}
      {#if kind && id !== head}<Key icon="undo" label={t('Get this version back')} onclick={() => onback(shown!.file, id)} />{/if}
      {#if narrow}<Key icon="close" label={t('Back to the files')} tone="plain" onclick={() => (play.folder(false), (reading = false))} />{/if}
    </header>
    <div class="glass screen">
      {#if note}
        <p class={{ bad: shown?.error }}>{note}</p>
      {:else if shown?.url}
        <div class="picture"><img src={shown.url} alt={name.slice(cut)} /></div>
      {:else if kind === 'text'}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="view" role="region" aria-label={name} tabindex="0" bind:this={view} bind:clientHeight={tall} onscroll={() => (down = view!.scrollTop)}>
          <div class="code" style:height="{lines.length * LINE}px" style:min-width="{wide + digits + 6}ch" style:--digits="{digits}ch">
            {#each visible as { text, n } (n)}
              <div class="line" style:top="{n * LINE}px"><i>{n + 1}</i><code>{#each pieces(text, lang) as piece, i (i)}{#if piece.kind}<span class={piece.kind}>{piece.text}</span>{:else}{piece.text}{/if}{/each}</code></div>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </section>
</div>

<style>
  .files {
    position: relative;
    display: grid;
    grid-template-columns: minmax(230px, 320px) minmax(0, 1fr);
    gap: 14px;
    height: 100%;
    min-height: 0;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    min-height: 0;
  }

  header {
    display: flex;
    flex-shrink: 0;
    gap: 8px;
    align-items: center;
    height: 38px;
  }

  .name {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 18px;
  }

  .name > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    font-weight: 500;
  }

  .name span {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  .find {
    position: relative;
    display: flex;
    flex-shrink: 0;
    align-items: center;
    color: var(--quiet);
  }

  .find > :global(svg) {
    position: absolute;
    left: 11px;
    pointer-events: none;
  }

  .find input {
    width: 100%;
    padding-left: 36px;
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
    overflow: clip;
  }

  .row {
    position: absolute;
    display: flex;
    gap: 7px;
    align-items: center;
    width: 100%;
    height: 30px;
    padding: 0 10px 0 calc(8px + var(--depth) * 15px);
    isolation: isolate;
    white-space: nowrap;
  }

  .row > :global(svg) {
    flex-shrink: 0;
    color: var(--quiet);
  }

  .row strong {
    overflow: hidden;
    font-weight: 400;
    text-overflow: ellipsis;
  }

  .row[aria-expanded] strong {
    font-weight: 500;
  }

  .row b {
    color: var(--lamp);
    font-weight: 600;
  }

  .row span {
    flex: 1 9 0;
    overflow: hidden;
    color: var(--quiet);
    font-size: 12.5px;
    text-overflow: ellipsis;
  }

  /* It comes up in place. */
  .row::before {
    content: '';
    position: absolute;
    inset: 1px 0;
    z-index: -1;
    border-radius: 9px;
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 26%, transparent), color-mix(in oklab, var(--lamp) 9%, transparent) 80%);
    opacity: 0;
    transform: scale(0.97, 0.8);
    transition: opacity 90ms ease, transform 160ms var(--ease-out);
  }

  .row[aria-selected='true']::before {
    opacity: 1;
    transform: none;
  }

  .row:not([aria-selected='true']):hover::before {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
    opacity: 1;
    transform: none;
  }

  .row > i {
    flex-shrink: 0;
    width: 6px;
    height: 6px;
    margin: 0 3px 2px 1px;
    border: solid var(--quiet);
    border-width: 0 1.6px 1.6px 0;
    transform: rotate(45deg);
    transition: transform 200ms var(--ease-out);
  }

  .row > .shut {
    transform: rotate(-45deg);
  }

  .row > .none {
    border-color: transparent;
  }

  /* What was in it slides out from under it. */
  .opened .row {
    transition: transform 220ms var(--ease-out);
  }

  .fresh {
    animation: come 220ms var(--ease-out);
  }

  @keyframes come {
    from {
      opacity: 0;
    }
  }

  .nothing {
    padding: 24px;
    color: var(--quiet);
    text-align: center;
    text-wrap: balance;
  }

  .glass {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: 14px;
  }

  .glass p {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 24px;
    color: var(--quiet);
    text-align: center;
    text-wrap: balance;
  }

  .glass .bad {
    color: #ffae85;
  }

  .picture {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 20px;
    overflow: auto;
  }

  img {
    max-width: 100%;
    border-radius: 8px;
    background: repeating-conic-gradient(#3a3b42 0 25%, #2b2c32 0 50%) 0 0 / 16px 16px;
  }

  .view {
    height: 100%;
    overflow: auto;
    outline-offset: -3px;
    border-radius: inherit;
  }

  .code {
    position: relative;
    margin: 8px 0;
    font: 12.5px/20px ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, 'Anuphan', monospace;
    tab-size: 4;
  }

  .line {
    position: absolute;
    display: flex;
    height: 20px;
    white-space: pre;
  }

  .line i {
    position: sticky;
    left: 0;
    box-sizing: content-box;
    width: var(--digits);
    padding: 0 14px 0 16px;
    background: var(--screen);
    color: #7d7d88;
    font-style: normal;
    text-align: right;
    user-select: none;
    -webkit-user-select: none;
  }

  code {
    padding-right: 16px;
    font: inherit;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }

  /* The file slides over the list. */
  .narrow {
    display: block;
    overflow: hidden;
  }

  .narrow > section {
    position: absolute;
    inset: 0;
  }

  .narrow .right {
    visibility: hidden;
    background: var(--card);
    transform: translateX(102%);
    transition: transform 320ms var(--ease-out), visibility 0s 320ms;
  }

  .narrow.reading .right {
    visibility: visible;
    transform: none;
    transition: transform 320ms var(--ease-out);
  }

  @media (prefers-reduced-motion: reduce) {
    .row,
    .row::before,
    .row > i,
    .narrow .right {
      animation: none;
      transition: none;
    }
  }
</style>
