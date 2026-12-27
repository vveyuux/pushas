<script lang="ts">
  import { untrack, type Snippet } from 'svelte'
  import { api, type Deed, type Diff, type Of } from './api'
  import { changed, columns, lines, type Line } from './diff'
  import { answer, t } from './i18n.svelte'
  import Key from './Key.svelte'

  /** What changed in a file, on a glass screen. Only the lines in sight are on the page. */
  let {
    path,
    of,
    stamp,
    beat = 0,
    busy = false,
    empty,
    onact,
    keys,
  }: {
    path: string
    of?: Of
    /** Another one means that the file can have changed. */
    stamp: unknown
    /** Another one asks again for the lines, as nothing tells when someone types in an editor. */
    beat?: number
    busy?: boolean
    /** What it says without a file. */
    empty: string
    /** Without it the hunks have no keys. */
    onact?: (deed: Deed, said: string) => void
    /** The keys for the whole file. */
    keys?: Snippet<[Of]>
  } = $props()

  const ROW = 20
  let shown = $state.raw<{ of: Of; diff?: Diff; error?: string; before?: string; after?: string }>()
  let view = $state<HTMLElement>()
  let top = $state(0)
  let height = $state(0)
  let width = $state(0)

  const id = (of?: Of) => of && JSON.stringify([of.file, of.staged, of.commit])
  const types: Record<string, string> = { svg: 'image/svg+xml', ico: 'image/x-icon' }

  // The old one stays until the new one is here, so nothing goes dark in between.
  let turn = 0
  let read: unknown // the stamp of what is shown
  $effect(() => {
    void beat
    const [now, repo, mark] = [of, path, stamp]
    const mine = ++turn
    if (!now) return void (shown = undefined)
    if (mark === read && id(untrack(() => shown)?.of) === id(now) && untrack(() => shown)?.diff?.kind === 'image') return
    load(repo, now).then((next) => {
      if (mine !== turn) return next.free?.()
      read = mark
      const same = id(shown?.of) === id(now)
      if (same && !next.free && JSON.stringify([next.diff, next.error]) === JSON.stringify([shown?.diff, shown?.error])) return
      free?.()
      free = next.free
      shown = next
      if (!same) view?.scrollTo(0, (top = 0))
    })
  })
  let free: (() => void) | undefined
  $effect(() => () => free?.())

  async function load(path: string, of: Of) {
    try {
      const diff = await api.diff(path, of)
      if (diff.kind !== 'image') return { of, diff }
      const end = of.file.split('.').pop()!.toLowerCase()
      const url = (after: boolean) =>
        api.picture(path, of, after).then((bytes) => URL.createObjectURL(new Blob([bytes], { type: types[end] ?? `image/${end}` })), () => undefined)
      const [before, after] = await Promise.all([of.new ? undefined : url(false), url(true)])
      return { of, diff, before, after, free: () => [before, after].forEach((url) => url && URL.revokeObjectURL(url)) }
    } catch (e) {
      return { of, error: answer(String(e)) }
    }
  }

  // The heading of a hunk is as tall as two lines.
  const rows = $derived(lines(shown?.diff?.hunks ?? []).flatMap((line) => (line.sort === '@' ? [line, { ...line, key: `${line.key}+`, sort: '' }] : [line])))
  const wide = $derived(rows.reduce((most, line) => Math.max(most, columns(line.text)), 0))
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 8))
  const seen = $derived(rows.slice(first, Math.ceil((top + height) / ROW) + 8).map((line, i) => ({ line, at: first + i })))
  const digits = $derived(`${rows.reduce((most, line) => Math.max(most, line.old ?? 0, line.new ?? 0), 0)}`.length)
  const sum = (sign: string) => rows.filter((line) => line.sort === sign).length
  const note = $derived.by(() => {
    if (!shown?.diff) return shown?.error ?? empty
    const { kind, mode } = shown.diff
    if (kind === 'binary') return t('This file is no text, so there are no lines to show.')
    if (kind === 'big') return t('This change is too big to show here.')
    if (kind === 'repo') return t('This is a repo of its own. Its changes show up when you add it to the list.')
    if (kind === 'text' && !rows.length) return mode ? t('Only what the file is allowed to do changed. It is {mode} now.', { mode }) : t('This file is empty.')
    return ''
  })

  const at = (of: Of) => of.file.lastIndexOf('/') + 1
  function hunk(line: Line, how: 'stage' | 'unstage' | 'discard') {
    const { of, diff } = shown!
    const said = { stage: t('Staged that part.'), unstage: t('Unstaged that part.'), discard: t('Discarded that part.') }[how]
    onact!({ act: 'hunks', file: of.file, ids: [diff!.hunks[line.hunk].id], how }, how === 'discard' ? said : '')
  }
</script>

{#snippet code(line: Line)}
  {const part = $derived(line.mate === undefined ? null : changed(line.text, line.mate))}
  {#if part}{line.text.slice(0, part[0])}<mark>{line.text.slice(...part)}</mark>{line.text.slice(part[1])}{:else}{line.text}{/if}
{/snippet}

<div class={['diff', { bare: !of && empty }]}>
  <header>
    {#if of}
      <div class="name" title={of.from ? `${of.from} → ${of.file}` : of.file}>
        <strong>{of.file.slice(at(of))}</strong>
        <span>{of.from ? t('was {name}', { name: of.from }) : of.file.slice(0, at(of))}</span>
      </div>
      {#if rows.length}<span class="sum"><b class="add">+{sum('+')}</b><b class="del">−{sum('-')}</b></span>{/if}
      {@render keys?.(of)}
    {/if}
  </header>
  <div class="glass screen">
    {#if note}
      <p class={{ bad: shown?.error }}>{note}</p>
    {:else if shown?.diff?.kind === 'image'}
      <div class="pictures">
        {#if shown.before}<figure><img src={shown.before} alt={t('Before')} /><figcaption>{t('Before')}</figcaption></figure>{/if}
        {#if shown.after}<figure><img src={shown.after} alt={t('After')} /><figcaption>{t('After')}</figcaption></figure>{/if}
      </div>
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="view" role="region" aria-label={of?.file} tabindex="0" bind:this={view} bind:clientHeight={height} bind:clientWidth={width} onscroll={() => (top = view!.scrollTop)}>
        <div class="all" style:height="{rows.length * ROW}px" style:min-width="calc({wide}ch + {digits * 2}ch + 64px)" style:--digits="{digits}ch" style:--row="{ROW}px">
          {#each seen as { line, at } (line.key)}
            {#if line.sort === '@'}
              <div class="line head" style:transform="translateY({at * ROW}px)">
                <div class="bar" style:width="{width}px">
                  <span class="at">{t('Line {n}', { n: line.new || line.old || 1 })}</span>
                  <span class="title">{line.text}</span>
                  {#if shown?.diff?.parts && onact}
                    {#if shown.of.staged}
                      <Key icon="less" label={t('Unstage this part')} tone="plain" small disabled={busy} onclick={() => hunk(line, 'unstage')} />
                    {:else}
                      <Key icon="undo" label={t('Discard this part')} tone="plain" small disabled={busy} onclick={() => hunk(line, 'discard')} />
                      <Key icon="add" label={t('Stage this part')} tone="plain" small disabled={busy} onclick={() => hunk(line, 'stage')} />
                    {/if}
                  {/if}
                </div>
              </div>
            {:else if line.sort}
              <div class={['line', { add: line.sort === '+', del: line.sort === '-', end: line.sort === '\\' }]} style:transform="translateY({at * ROW}px)">
                <span class="gutter" aria-hidden="true"><i>{line.old ?? ''}</i><i>{line.new ?? ''}</i><b>{line.sort === '-' ? '−' : line.sort === '+' ? '+' : ''}</b></span><code>{@render code(line)}</code>
              </div>
            {/if}
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .diff {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    height: 100%;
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

  .name strong {
    font-weight: 500;
  }

  .name span {
    color: var(--quiet);
    font-size: 12.5px;
  }

  .sum {
    display: flex;
    gap: 7px;
    margin-right: 4px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
    --add: light-dark(#12804f, #4fd69c);
    --del: light-dark(#b3264a, #ff8ba5);
  }

  .add {
    color: var(--add);
  }

  .del {
    color: var(--del);
  }

  .glass {
    --add: #5fe0a8;
    --del: #ff8fa8;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: 14px;
    transition: margin-top 400ms cubic-bezier(0.4, 0, 0.2, 1);
  }

  /* Without a file nothing stands over the screen, so it takes that place too. */
  .bare .glass {
    margin-top: -48px;
  }

  @media (prefers-reduced-motion: reduce) {
    .glass {
      transition: none;
    }
  }

  p {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 24px;
    color: var(--quiet);
    text-align: center;
    text-wrap: balance;
  }

  .bad {
    color: #ffae85;
  }

  .view {
    height: 100%;
    overflow: auto;
    outline-offset: -3px;
    border-radius: inherit;
  }

  .all {
    position: relative;
    margin: 8px 0;
    font: 12.5px/20px ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, 'Anuphan', monospace;
    tab-size: 4;
  }

  .line {
    position: absolute;
    display: flex;
    width: 100%;
    height: var(--row);
    white-space: pre;
  }

  .line:is(.add, .del) {
    --wash: color-mix(in srgb, var(--tone) 24%, transparent);
    background: linear-gradient(90deg, var(--wash) 80px, color-mix(in srgb, var(--tone) 12%, transparent) 220px);
    color: inherit;
  }

  .line.add {
    --tone: rgb(52 199 149);
  }

  .line.del {
    --tone: rgb(255 92 128);
  }

  .end {
    color: var(--quiet);
    font-style: italic;
  }

  .gutter {
    position: sticky;
    left: 0;
    display: flex;
    flex-shrink: 0;
    gap: 8px;
    padding: 0 8px 0 10px;
    /* Lines that are wider go under it. */
    background: linear-gradient(var(--wash, transparent), var(--wash, transparent)) var(--screen);
    color: #7d7d88;
    user-select: none;
    -webkit-user-select: none;
  }

  .gutter i {
    width: var(--digits);
    font-style: normal;
    text-align: right;
  }

  .gutter b {
    width: 1ch;
    font-weight: 600;
  }

  .add .gutter b {
    color: var(--add);
  }

  .del .gutter b {
    color: var(--del);
  }

  code {
    padding-right: 16px;
    font: inherit;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }

  mark {
    border-radius: 3px;
    background: rgb(52 199 149 / 0.42);
    color: #fff;
  }

  .del mark {
    background: rgb(255 92 128 / 0.42);
  }

  .head {
    z-index: 1;
  }

  .bar {
    position: sticky;
    left: 0;
    display: flex;
    gap: 6px;
    align-items: center;
    height: calc(var(--row) * 2);
    padding: 0 10px 0 12px;
    font: 12.5px/20px 'Anuphan', system-ui, sans-serif;
  }

  .at {
    padding: 0 8px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.1);
    font-variant-numeric: tabular-nums;
  }

  .title {
    flex: 1;
    overflow: hidden;
    color: var(--quiet);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pictures {
    display: flex;
    flex-wrap: wrap;
    gap: 18px;
    align-content: center;
    align-items: center;
    justify-content: center;
    height: 100%;
    padding: 20px;
    overflow: auto;
  }

  figure {
    display: grid;
    gap: 8px;
    justify-items: center;
    min-width: 0;
  }

  img {
    max-width: 100%;
    max-height: 340px;
    border-radius: 8px;
    background: repeating-conic-gradient(#3a3b42 0 25%, #2b2c32 0 50%) 0 0 / 16px 16px;
  }

  figcaption {
    color: var(--quiet);
    font-size: 13px;
  }

  /* When a part goes, the others move up to where it was. */
  @media (prefers-reduced-motion: no-preference) {
    .line {
      transition: transform 240ms cubic-bezier(0.4, 0, 0.2, 1);
    }
  }
</style>
