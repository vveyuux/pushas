<script lang="ts" module>
  /** How you like to read a change, everywhere there is one. `blind` leaves out what only changed in spaces. */
  const look = $state<{ split: boolean; blind: boolean }>({ split: false, blind: false, ...JSON.parse(localStorage.getItem('diff') ?? '{}') })
</script>

<script lang="ts">
  import { untrack, type Snippet } from 'svelte'
  import { api, type Deed, type Diff, type Of } from './api'
  import { changed, columns, lines, pairs, type Line, type Pair } from './diff'
  import { answer, bytes, lineCount, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import Menu, { type Choice } from './Menu.svelte'
  import { play } from './sound.svelte'
  import { pieces, reads } from './syntax'

  /** What changed in a file, on a glass screen. Only the lines in sight are on the page. */
  let {
    path,
    of,
    stamp,
    beat = 0,
    busy = false,
    empty,
    onact,
    more,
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
    /** What else there is to do with the file, in the menu. */
    more?: (of: Of) => Choice[]
    /** The keys for the whole file. */
    keys?: Snippet<[Of]>
  } = $props()

  const ROW = 20
  let shown = $state.raw<{ of: Of; diff?: Diff; error?: string; before?: string; after?: string }>()
  let view = $state<HTMLElement>()
  let top = $state(0)
  let left = $state(0)
  let height = $state(0)
  let width = $state(0)

  const id = (of?: Of) => of && JSON.stringify([of.file, of.staged, of.commit])
  const types: Record<string, string> = { svg: 'image/svg+xml', ico: 'image/x-icon' }

  // The old one stays until the new one is here, so nothing goes dark in between.
  let turn = 0
  let read: unknown // the stamp of what is shown
  $effect(() => {
    void beat
    const [now, repo, mark] = [of && { ...of, blind: look.blind }, path, stamp]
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

  const all = $derived(lines(shown?.diff?.hunks ?? []))
  const roomy = $derived(width >= 460) // for two sides
  const split = $derived(look.split && roomy)
  // The heading of a hunk is as tall as two lines.
  const rows = $derived((split ? pairs(all) : all.map((one): Pair & { one?: Line } => ({ key: one.key, sort: one.sort, one }))).flatMap((row) => (row.sort === '@' ? [row, { key: `${row.key}+`, sort: '' }] : [row])))
  const wide = $derived(all.reduce((most, line) => Math.max(most, columns(line.text)), 0))
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 8))
  const seen = $derived(rows.slice(first, Math.ceil((top + height) / ROW) + 8).map((row, i) => ({ row: row as Pair & { one?: Line }, at: first + i })))
  const digits = $derived(`${all.reduce((most, line) => Math.max(most, line.old ?? 0, line.new ?? 0), 0)}`.length)
  const lang = $derived(reads(shown?.of.file ?? ''))
  const sum = (sign: string) => all.filter((line) => line.sort === sign).length
  const note = $derived.by(() => {
    if (!shown?.diff) return shown?.error ?? empty
    const { kind, mode, lfs } = shown.diff
    if (kind === 'lfs' && lfs) {
      const [was, now] = lfs.map((n) => (n === null ? '' : bytes(n)))
      return was && now ? t('Git LFS keeps this file. It was {was} and is {now} now.', { was, now }) : now ? t('Git LFS keeps this file. It is {now}.', { now }) : t('Git LFS keeps this file. It was {was}.', { was })
    }
    if (kind === 'binary') return t('This file is no text, so there are no lines to show.')
    if (kind === 'big') return t('This change is too big to show here.')
    if (kind === 'repo') return t('This is a repo of its own. Its changes show up when you add it to the list.')
    if (kind === 'text' && !rows.length && look.blind) return t('Only spaces changed. They are hidden now.')
    if (kind === 'text' && !rows.length) return mode ? t('Only what the file is allowed to do changed. It is {mode} now.', { mode }) : t('This file is empty.')
    return ''
  })

  const signs = (line?: Line) => ({ add: line?.sort === '+', del: line?.sort === '-', end: line?.sort === '\\' })
  const at = (of: Of) => of.file.lastIndexOf('/') + 1
  // ---- Lines you choose, to stage only those

  const able = $derived(!!onact && !!shown?.diff?.parts)
  let chosen = $state.raw(new Set<string>()) // keys of lines
  let cursor = $state(-1) // the line the keys are at, in `all`
  let anchor = -1
  const loose = (line?: Line) => able && (line?.sort === '+' || line?.sort === '-')
  const taken = (hunk: number) => all.filter((line) => line.hunk === hunk && chosen.has(line.key))
  $effect(() => {
    const known = new Set(all.map((line) => line.key))
    untrack(() => {
      if ([...chosen].some((key) => !known.has(key))) chosen = new Set([...chosen].filter((key) => known.has(key)))
      if (cursor >= all.length) cursor = -1
    })
  })

  /** All from the one line to the other, on top of what was chosen before. */
  function range(from: number, to: number, on: boolean, before: Set<string>) {
    const next = new Set(before)
    for (const line of all.slice(Math.min(from, to), Math.max(from, to) + 1)) if (loose(line)) on ? next.add(line.key) : next.delete(line.key)
    if (next.size !== chosen.size) play.tick(next.size % 11)
    chosen = next
  }

  let stop: (() => void) | undefined
  $effect(() => () => stop?.())
  function press(event: PointerEvent, line: Line | undefined, side: 'one' | 'left' | 'right') {
    if (event.button || !line || !loose(line)) return
    event.preventDefault()
    view!.focus({ preventScroll: true })
    const at = all.indexOf(line)
    const on = event.shiftKey || !chosen.has(line.key)
    const before = chosen
    const from = event.shiftKey && anchor >= 0 ? anchor : at
    ;[anchor, cursor] = [from, at]
    range(from, at, on, before)
    let y = event.clientY
    let frame = 0
    const go = () => {
      const box = view!.getBoundingClientRect()
      const pull = Math.min(0, y - box.top - 20) + Math.max(0, y - box.bottom + 20)
      if (pull) view!.scrollTop += pull / 4
      const row = rows[Math.max(0, Math.min(rows.length - 1, Math.floor((y - box.top + view!.scrollTop - 8) / ROW)))] as (typeof rows)[number] & { one?: Line }
      const to = row[side] ? all.indexOf(row[side]) : -1
      if (to >= 0 && to !== cursor) range(from, (cursor = to), on, before)
      frame = requestAnimationFrame(go)
    }
    const move = (e: PointerEvent) => (y = e.clientY)
    stop = () => {
      cancelAnimationFrame(frame)
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop!)
      window.removeEventListener('pointercancel', stop!)
      stop = undefined
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
    window.addEventListener('pointercancel', stop)
    frame = requestAnimationFrame(go)
  }

  function onkeydown(event: KeyboardEvent) {
    if (!able || event.target !== view) return
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (by) {
      let next = cursor < 0 ? (by > 0 ? 0 : all.length - 1) : cursor + by
      while (all[next] && !loose(all[next])) next += by
      if (!all[next]) return
      if (event.shiftKey) range(anchor < 0 ? next : anchor, next, true, chosen)
      else anchor = next
      cursor = next
      const y = rows.findIndex((row) => row.key === all[next].key || (row as Pair).right?.key === all[next].key) * ROW
      if (y < view.scrollTop + ROW * 3) view.scrollTop = y - ROW * 3
      else if (y > view.scrollTop + height - ROW * 4) view.scrollTop = y - height + ROW * 4
    } else if (event.key === ' ' && all[cursor]) range(cursor, cursor, !chosen.has(all[cursor].key), chosen)
    else if (event.key === 'Enter' && all[cursor]) send(all[cursor].hunk, shown!.of.staged ? 'unstage' : 'stage')
    else if (event.key === 'Escape' && chosen.size) (chosen = new Set()), event.stopPropagation()
    else return
    event.preventDefault()
  }

  /** What is chosen in a part, or all of it. */
  function send(hunk: number, how: 'stage' | 'unstage' | 'discard') {
    const { of, diff } = shown!
    const id = diff!.hunks[hunk].id
    const some = taken(hunk)
    const gone = some.length ? t('Discarded {lines}.', { lines: lineCount(some.length) }) : t('Discarded that part.')
    play.file(how === 'stage')
    onact!(some.length ? { act: 'lines', file: of.file, picks: { [id]: some.map((line) => line.at) }, how } : { act: 'hunks', file: of.file, ids: [id], how }, how === 'discard' ? gone : '')
  }

  const ways = $derived<Choice[]>([
    ...(roomy ? [{ icon: 'split' as const, label: look.split ? t('One below the other') : t('Side by side'), run: () => set('split') }] : []),
    { icon: 'space', label: look.blind ? t('Show changes of spaces') : t('Hide changes of spaces'), run: () => set('blind') },
    ...((of && more?.(of)) ?? []),
  ])
  function set(what: 'split' | 'blind') {
    look[what] = !look[what]
    play.flip(look[what])
    localStorage.setItem('diff', JSON.stringify(look))
  }
</script>

{#snippet code(line: Line)}
  {#each pieces(line.text, lang, line.mate === undefined ? null : changed(line.text, line.mate)) as piece, i (i)}{#if piece.hit}<mark class={piece.kind}>{piece.text}</mark>{:else if piece.kind}<span class={piece.kind}>{piece.text}</span>{:else}{piece.text}{/if}{/each}
{/snippet}

{#snippet part(line: Line | undefined, side: 'one' | 'left' | 'right')}
  <!-- The keys do the same, see onkeydown. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span class={['gutter', { free: loose(line) }]} aria-hidden="true" onpointerdown={(e) => press(e, line, side)}>
    {#if side !== 'right'}<i>{line?.old ?? ''}</i>{/if}{#if side !== 'left'}<i>{line?.new ?? ''}</i>{/if}<b>{line?.sort === '-' ? '−' : line?.sort === '+' ? '+' : ''}</b>
  </span><code>{#if line}{@render code(line)}{/if}</code>
{/snippet}

<div class={['diff', { bare: !of && empty }]}>
  <header>
    {#if of}
      <div class="name" title={of.from ? `${of.from} → ${of.file}` : of.file}>
        <strong>{of.file.slice(at(of))}</strong>
        <span>{of.from ? t('was {name}', { name: of.from }) : of.file.slice(0, at(of))}</span>
      </div>
      {#if shown?.diff?.lfs}<span class="lfs" title={t('A big file, which git keeps beside the repo')}>LFS</span>{/if}
      {#if all.length}<span class="sum"><b class="add">+{sum('+')}</b><b class="del">−{sum('-')}</b></span>{/if}
      <Menu choices={ways} label={t('How to show it, and more')} key />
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
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="view" role="region" aria-label={of?.file} tabindex="0" bind:this={view} bind:clientHeight={height} bind:clientWidth={width} onscroll={() => ([top, left] = [view!.scrollTop, view!.scrollLeft])} {onkeydown}>
        <div class={['all', { split }]} style:height="{rows.length * ROW}px" style:min-width={split ? `calc(${width}px + max(0px, ${wide + digits}ch + 52px - ${width / 2}px))` : `calc(${wide + digits * 2}ch + 64px)`} style:--digits="{digits}ch" style:--row="{ROW}px" style:--left="{-left}px">
          {#each seen as { row, at } (row.key)}
            {#if row.sort === '@'}
              {const head = $derived(row.one ?? row.left!)}
              {const n = $derived(chosen.size ? taken(head.hunk).length : 0)}
              <div class="line head" style:transform="translateY({at * ROW}px)">
                <div class="bar" style:width="{width}px">
                  <span class="at">{t('Line {n}', { n: head.new || head.old || 1 })}</span>
                  <span class="title">{head.text}</span>
                  {#if able}
                    {const staged = $derived(!!shown?.of.staged)}
                    <span class={['key-of', { idle: staged }]} inert={staged}><Key icon="undo" label={n ? t('Discard {lines}', { lines: lineCount(n) }) : t('Discard this part')} count={staged ? 0 : n} tone="plain" small disabled={busy} onclick={() => send(head.hunk, 'discard')} /></span>
                    {#if staged}
                      <Key icon="less" label={n ? t('Unstage {lines}', { lines: lineCount(n) }) : t('Unstage this part')} count={n} tone="plain" small disabled={busy} onclick={() => send(head.hunk, 'unstage')} />
                    {:else}
                      <Key icon="add" label={n ? t('Stage {lines}', { lines: lineCount(n) }) : t('Stage this part')} count={n} tone="plain" small disabled={busy} onclick={() => send(head.hunk, 'stage')} />
                    {/if}
                  {/if}
                </div>
              </div>
            {:else if row.one}
              {const line = $derived(row.one)}
              <div class={['line', signs(line), { chosen: chosen.has(line.key), here: all[cursor] === line }]} style:transform="translateY({at * ROW}px)">{@render part(line, 'one')}</div>
            {:else if row.sort}
              <div class="line pair" style:transform="translateY({at * ROW}px)" style:width="{width}px">
                {#each [row.left, row.right] as line, i (i)}
                  <div class={['half', signs(line), { none: !line, chosen: line && chosen.has(line.key), here: line && all[cursor] === line }]}>{@render part(line, i ? 'right' : 'left')}</div>
                {/each}
              </div>
            {/if}
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .key-of {
    display: flex;
    transition: opacity 160ms ease;
  }

  .diff {
    container-type: inline-size;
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

  @container (max-width: 420px) {
    .sum {
      display: none;
    }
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

  :is(.line, .half):is(.add, .del) {
    --wash: color-mix(in srgb, var(--tone) 24%, transparent);
    background: linear-gradient(90deg, var(--wash) 80px, color-mix(in srgb, var(--tone) 12%, transparent) 220px);
    color: inherit;
  }

  :is(.line, .half).add {
    --tone: rgb(52 199 149);
  }

  :is(.line, .half).del {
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

  /* Side by side. Both halves move together, each under its own numbers. */
  .pair {
    position: sticky;
    left: 0;
    margin-bottom: calc(var(--row) * -1);
  }

  .half {
    display: flex;
    flex: 0 0 50%;
    min-width: 0;
    overflow: hidden;
  }

  .half + .half {
    box-shadow: -1px 0 0 rgb(255 255 255 / 0.09);
  }

  .half .gutter {
    position: relative;
    z-index: 1;
  }

  .half code {
    transform: translateX(var(--left));
  }

  .none {
    background: repeating-linear-gradient(135deg, rgb(255 255 255 / 0.035) 0 4px, transparent 4px 8px);
  }

  .none .gutter {
    background: none;
  }

  /* A line you chose is lit at its number, and the light comes on in place. */
  .free {
    cursor: pointer;
  }

  .free:hover {
    color: var(--ink);
  }

  .gutter::after {
    content: '';
    position: absolute;
    top: 6px;
    right: 7px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--lamp);
    box-shadow: var(--led), 0 0 8px var(--lamp);
    opacity: 0;
    transform: scale(0.3);
    transition: opacity 140ms ease, transform 200ms var(--ease-out);
  }

  .chosen .gutter::after {
    opacity: 1;
    transform: none;
  }

  .chosen .gutter {
    color: var(--ink);
  }

  .chosen .gutter b {
    opacity: 0;
  }

  .chosen:is(.line, .half) {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 34%, transparent), color-mix(in oklab, var(--lamp) 15%, transparent) 260px);
  }

  .view:focus-visible .here {
    outline: 1.5px solid var(--lamp);
    outline-offset: -1.5px;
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
    background: rgb(52 199 149 / 0.36);
  }

  mark:not(.note, .text, .number, .word, .call, .type) {
    color: #fff;
  }

  .del mark {
    background: rgb(255 92 128 / 0.36);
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

  .lfs {
    padding: 1px 8px;
    border-radius: 7px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    color: var(--quiet);
    font-size: 12px;
    font-weight: 600;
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
