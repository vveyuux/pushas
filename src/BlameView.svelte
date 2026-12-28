<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { api, type Account, type Blame } from './api'
  import { hues, paint, read } from './color'
  import { columns } from './diff'
  import { answer, language, t, whose } from './i18n.svelte'
  import Key from './Key.svelte'
  import { play } from './sound.svelte'
  import { pieces, reads } from './syntax'

  /** Who wrote each line of a file, and why. From any line you go to its commit, or to the file as it was before that. */
  let {
    path,
    file,
    commit,
    head,
    accounts,
    mine,
    onshow,
    onclose,
  }: {
    path: string
    file: string
    /** The file as it was then. Without it, as it is now. */
    commit?: string
    /** The commit you are on. Another one reads the file again. */
    head: string
    accounts: Account[]
    mine: Set<string>
    onshow: (id: string) => void
    onclose: () => void
  } = $props()

  const ROW = 20
  type Stop = { file: string; commit?: string; subject?: string; top: number }
  // svelte-ignore state_referenced_locally
  let trail = $state.raw<Stop[]>([{ file, commit, top: 0 }]) // from now to back then
  const now = $derived(trail[trail.length - 1])
  let shown = $state.raw<{ stop: Stop; blame?: Blame; error?: string }>()
  let picked = $state(-1) // the stretch
  let hot = $state(-1) // the source under the pointer
  let view = $state<HTMLElement>()
  let top = $state(0)
  let height = $state(0)
  let width = $state(0)

  let turn = 0
  $effect(() => {
    void head
    const [repo, stop] = [path, now]
    const mine = ++turn
    api.blame(repo, stop.file, stop.commit).then(
      (blame) => [blame, ''] as const,
      (e) => [undefined, answer(String(e))] as const,
    ).then(async ([blame, error]) => {
      if (mine !== turn) return
      const same = untrack(() => shown)?.stop === stop
      shown = { stop, blame, error }
      if (same) return
      const line = stop.top + Math.floor(height / ROW / 3)
      await tick()
      view?.scrollTo(0, (top = stop.top * ROW))
      picked = blame?.stretches.length ? of[Math.min(line, of.length - 1)] : -1
    })
  })

  const lines = $derived.by(() => {
    const all = shown?.blame?.text.replaceAll('\r\n', '\n').split('\n') ?? []
    if (all.at(-1) === '') all.pop()
    return all
  })
  const sources = $derived(shown?.blame?.sources ?? [])
  const stretches = $derived(shown?.blame?.stretches ?? [])
  const starts = $derived.by(() => {
    let at = 0
    return stretches.map((s) => (at += s.lines) - s.lines)
  })
  const of = $derived(stretches.flatMap((s, i) => Array<number>(s.lines).fill(i))) // the stretch of a line
  const wide = $derived(lines.reduce((most, line) => Math.max(most, columns(line)), 0))
  const first = $derived(Math.max(0, Math.floor(top / ROW) - 8))
  const seen = $derived(lines.slice(first, Math.ceil((top + height) / ROW) + 8).map((text, i) => ({ text, at: first + i })))
  const lang = $derived(reads(now.file))
  const cut = $derived(now.file.lastIndexOf('/') + 1)
  const chosen = $derived(sources[stretches[picked]?.source])
  const note = $derived.by(() => {
    if (!shown) return ''
    if (!shown.blame) return shown.error
    if (shown.blame.kind === 'binary') return t('This file is no text, so there are no lines to show.')
    if (shown.blame.kind === 'big') return t('This file is too big to show here.')
    return lines.length ? '' : t('This file is empty.')
  })

  /** Yours have the color of the account. Everybody else gets one of their own, but no orange, as that means a wrong one. */
  const colors = $derived.by(() => {
    const own = new Map(accounts.map((a) => [a.email.toLowerCase(), a.color]))
    const all = new Map<string, string>()
    let free = hues.filter((hue) => ![...own.values()].some((color) => read(color).hue === hue))
    if (!free.length) free = hues
    for (const { email } of sources) if (!all.has(email)) all.set(email, own.get(email) ?? paint(free[[...all.keys()].filter((e) => !own.has(e)).length % free.length], 4))
    return all
  })
  const color = (email: string) => colors.get(email) ?? 'var(--ring)'
  const day = (at: number) => {
    const date = new Date(at * 1000)
    return date.toLocaleDateString(language.now, { day: 'numeric', month: 'short', year: date.getFullYear() === new Date().getFullYear() ? undefined : 'numeric' })
  }

  function choose(stretch: number) {
    if (stretch !== picked) play.tick(stretch % 11)
    picked = stretch
  }
  function before() {
    const { before, subject } = chosen
    if (!before || !view) return
    play.folder(true)
    const line = starts[picked]
    trail = [...trail.slice(0, -1), { ...now, top: Math.round(view.scrollTop / ROW) }, { file: before[1], commit: before[0], subject, top: Math.max(0, stretches[picked].from - 1 - line + Math.round(view.scrollTop / ROW)) }]
  }
  function after() {
    play.folder(false)
    trail = trail.slice(0, -1)
  }

  function onkeydown(event: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (by && stretches[picked + by]) {
      choose(picked + by)
      const y = starts[picked] * ROW
      if (y < view!.scrollTop + ROW) view!.scrollTop = y - ROW
      else if (y > view!.scrollTop + height - ROW * 4) view!.scrollTop = y - height / 2
    } else if (event.key === 'Enter' && chosen?.id) onshow(chosen.id)
    else if (event.key === 'ArrowLeft' && chosen?.before && !view!.scrollLeft) before()
    else if (event.key === 'ArrowRight' && trail.length > 1 && event.altKey) after()
    else if (!by) return
    event.preventDefault()
  }
</script>

<div class="blame">
  <header>
    <div class="name" title={now.file}>
      <strong>{now.file.slice(cut)}</strong>
      <span>{trail.length > 1 ? t('As it was before “{name}”', { name: now.subject ?? '' }) : now.commit ? t('As it was at {id}', { id: now.commit.slice(0, 7) }) : now.file.slice(0, cut)}</span>
    </div>
    {#if trail.length > 1}<Key icon="undo" label={t('Back to the newer version')} onclick={after} />{/if}
    <Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />
  </header>
  <div class="glass screen">
    {#if note}
      <p class={{ bad: shown?.error }}>{note}</p>
    {:else if !shown}
      <p class="wait">{t('Reading who wrote it…')}</p>
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="view" role="region" aria-label={now.file} tabindex="0" bind:this={view} bind:clientHeight={height} bind:clientWidth={width} onscroll={() => (top = view!.scrollTop)} onpointerleave={() => (hot = -1)} {onkeydown}>
        <div class="all" style:height="{lines.length * ROW}px" style:min-width="calc(var(--by) + {wide + `${lines.length}`.length}ch + 48px)" style:--digits="{`${lines.length}`.length}ch">
          {#each seen as { text, at } (at)}
            {const stretch = $derived(of[at] ?? 0)}
            {const source = $derived(sources[stretches[stretch]?.source] ?? sources[0])}
            {const row = $derived(at - starts[stretch])}
            <!-- The arrows do the same, see onkeydown. -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div
              class={['line', { starts: !row, ends: row === stretches[stretch].lines - 1, chosen: stretch === picked, hot: stretches[stretch].source === hot, kin: source === chosen }]}
              style:top="{at * ROW}px"
              style:--tone={source.id ? color(source.email) : 'var(--quiet)'}
              onpointermove={() => (hot = stretches[stretch].source)}
              onclick={() => choose(stretch)}
            >
              <span class="by" title={source.id ? `${source.subject}\n${source.name}` : ''}>
                <span class="who">{#if !row}<b>{source.id ? source.subject : t('Not in a commit yet')}</b>{#if source.id}<time>{day(source.at)}</time>{/if}{:else if row === 1 && source.id}<small>{whose(source, mine, accounts)}</small>{/if}</span>
                <i>{at + 1}</i>
              </span><code>{#each pieces(text, lang) as piece, i (i)}{#if piece.kind}<span class={piece.kind}>{piece.text}</span>{:else}{piece.text}{/if}{/each}</code>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
  <footer>
    {#if chosen}
      {#key picked}
        <div class="source" style:--tone={chosen.id ? color(chosen.email) : 'var(--ring)'}>
          <strong>{chosen.id ? chosen.subject : t('Not in a commit yet')}</strong>
          <span>{chosen.id ? `${whose(chosen, mine, accounts)} · ${new Date(chosen.at * 1000).toLocaleDateString(language.now, { day: 'numeric', month: 'long', year: 'numeric' })} · ${chosen.id.slice(0, 7)}` : t('You changed this here.')}</span>
        </div>
      {/key}
      <Key icon="back" label={t('See the file before this change')} disabled={!chosen.before} onclick={before} />
      <Key icon="commit" label={t('Show this commit')} disabled={!chosen.id} onclick={() => onshow(chosen.id)} />
    {/if}
  </footer>
</div>

<style>
  .blame {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    height: 100%;
  }

  header,
  footer {
    display: flex;
    flex-shrink: 0;
    gap: 8px;
    align-items: center;
    height: 38px;
  }

  .name,
  .source {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 18px;
  }

  :is(.name, .source) > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    font-weight: 500;
  }

  :is(.name, .source) span {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  .source {
    position: relative;
    padding-left: 16px;
    animation: come 200ms var(--ease-out);
  }

  .source::before {
    content: '';
    position: absolute;
    inset: 3px auto 3px 3px;
    width: 4px;
    border-radius: 999px;
    background: var(--tone);
    box-shadow: var(--led);
  }

  @keyframes come {
    from {
      opacity: 0;
    }
  }

  .glass {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: 14px;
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

  /* Most files answer before anyone could read this. */
  .wait {
    animation: come 300ms ease 350ms backwards;
  }

  .view {
    --by: 292px;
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
    height: 20px;
    cursor: pointer;
    white-space: pre;
  }

  .starts:not(:first-child)::before {
    content: '';
    position: absolute;
    inset: 0 0 auto;
    z-index: 2;
    height: 1px;
    background: rgb(255 255 255 / 0.07);
    pointer-events: none;
  }

  /* Who it is from, beside the lines. Code that is wider goes under it. */
  .by {
    position: sticky;
    left: 0;
    z-index: 1;
    display: flex;
    flex-shrink: 0;
    gap: 10px;
    justify-content: space-between;
    width: var(--by);
    padding: 0 10px 0 16px;
    background: linear-gradient(90deg, color-mix(in oklab, var(--tone) var(--wash, 9%), transparent), transparent 70%) var(--screen);
    font-family: 'Anuphan', system-ui, sans-serif;
    transition: none;
    user-select: none;
    -webkit-user-select: none;
  }

  .by::before {
    content: '';
    position: absolute;
    inset: 0 auto 0 6px;
    width: 3px;
    background: var(--tone);
    opacity: 0.7;
  }

  .starts .by::before {
    top: 2px;
    border-radius: 3px 3px 0 0;
  }

  .ends .by::before {
    bottom: 2px;
    border-radius: 0 0 3px 3px;
  }

  .starts.ends .by::before {
    border-radius: 3px;
  }

  .who {
    display: flex;
    flex: 1;
    gap: 10px;
    justify-content: space-between;
    min-width: 0;
  }

  b,
  small {
    overflow: hidden;
    font-size: 12.5px;
    font-weight: 400;
    text-overflow: ellipsis;
  }

  small,
  time {
    color: var(--quiet);
  }

  time {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  i {
    flex-shrink: 0;
    width: var(--digits);
    color: #7d7d88;
    font: 12.5px/20px ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, monospace;
    text-align: right;
  }

  code {
    padding: 0 16px 0 4px;
    font: inherit;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }

  /* All lines of one commit light up together. */
  .kin {
    --wash: 20%;
  }

  .hot {
    --wash: 26%;
  }

  :is(.hot, .kin) .by::before {
    opacity: 1;
  }

  .chosen {
    --wash: 34%;
    background: linear-gradient(90deg, color-mix(in oklab, var(--tone) 16%, transparent), color-mix(in oklab, var(--tone) 7%, transparent) 700px);
  }

  .chosen i {
    color: var(--ink);
  }

  @container (max-width: 700px) {
    .view {
      --by: 176px;
    }

    time {
      display: none;
    }
  }

  @container (max-width: 480px) {
    .view {
      --by: 116px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .source {
      animation: none;
    }
  }
</style>
