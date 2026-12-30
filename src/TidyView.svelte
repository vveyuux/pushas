<script lang="ts" module>
  /** Where to begin: the commit, and what to do with it already. */
  export type Start = { id?: string; how?: 'edit' | 'join' | 'drop' }

  /** The cards of each repo as you left them. */
  const left: Record<string, { drafts: Draft[]; all: Pile[]; open: boolean; sent: boolean }> = {}
</script>

<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte'
  import { flip } from 'svelte/animate'
  import { prefersReducedMotion } from 'svelte/motion'
  import { scale, slide } from 'svelte/transition'
  import { api, type Act, type Draft, type Step, type Tone } from './api'
  import { ask } from './ask.svelte'
  import { answer, commitCount, language, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { letter } from './keys'
  import { arrive, smooth } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'
  import { changed, join, move, part, piles, resume, steps, words, type Pile, type Slip } from './tidy'

  /** The last commits as cards. You change their order and what they say, and put some together. Git hears of it at the end. */
  let {
    path,
    branch,
    host,
    head,
    start,
    mine,
    busy,
    onsay,
    onapply,
    onclose,
  }: {
    path: string
    branch: string
    host: string
    /** The commit you are on. Another one reads them again. */
    head: string
    start: Start
    mine: Set<string>
    busy: boolean
    onsay: (text: string, act?: Act, tone?: Tone) => void
    /** `sure` when commits on the host change too. True when all of it is done, undefined when it waits for you to choose lines. */
    onapply: (steps: Step[], sure: boolean, was: number, now: number) => Promise<boolean | undefined>
    onclose: () => void
  } = $props()

  let drafts = $state.raw<Draft[]>()
  let all = $state.raw<Pile[]>([])
  let error = $state('')
  let at = $state(0) // the card that is chosen
  let writing = $state(-1) // the one with its message open
  let open = $state(false) // those on the host can change too
  let sent = $state(false) // git has it, so other commits are no surprise
  let list = $state<HTMLElement>()

  const loose = $derived(drafts?.filter((d) => !d.pushed).length ?? 0)
  // The locked ones are the last cards. Only what is above them moves.
  const free = $derived(all.filter((p) => open || !p.head.pushed).length)
  const now = $derived(all.slice(0, free).filter((p) => !p.dropped).length)
  const was = $derived(open ? (drafts?.length ?? 0) : loose)
  const told = $derived(changed(all.slice(0, free), (drafts ?? []).slice(0, was)))
  const empty = $derived(all.some((p) => !p.dropped && !words(p).subject.trim()))
  const rooted = (i: number) => !!all[i]?.head.root
  const last = $derived(free - (rooted(free - 1) ? 2 : 1)) // the lowest place a card can go to

  const tip = $derived(head) // or every look at the files would read the commits again
  let begun: Start | undefined
  $effect(() => {
    void tip
    const [repo, first] = [path, start]
    api.drafts(repo).then(
      async (next) => {
        const old = drafts ? { drafts, all, open, sent } : left[repo]
        const same = old && resume(old.all, old.drafts, next)
        const edited = old && !old.sent && changed(old.all, old.drafts)
        if (!same || !drafts) at = 0
        if (same) {
          const above = same.length - old.all.length
          if (drafts) at += above
          if (writing >= 0) writing += above
          ;[all, open] = [same, old.open]
        } else {
          ;[all, open, writing] = [piles(next), false, -1]
          if (edited) onsay(t('These commits changed in the meantime, so the cards begin again.'), undefined, 'bad')
        }
        ;[drafts, error] = [next, '']
        if (first === begun) return
        begun = first
        const { id, how } = first
        if (!id) return
        const from = all.findIndex((p) => p.head.id === id || p.joined.some((d) => d.id === id))
        at = Math.max(0, from)
        if (from < 0) return void (error = t('This commit is too far back, or behind a merge. It stays as it is.'))
        if (all[from].head.pushed && !open && !(await unlock())) return
        // One that you put in another already only shows where it is.
        if (all[from].head.id !== id) writing = -1
        else if (how === 'edit') writing !== at && write(at)
        else if (how === 'join') tuck(at)
        else if (how === 'drop') all[at].dropped || toss(at)
        await tick()
        list?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest' })
      },
      (e) => (error = answer(String(e))),
    )
  })
  $effect(() => {
    if (drafts) left[path] = { drafts, all, open, sent }
  })

  async function unlock() {
    const text = t('These commits are on {host} already, and others may have them. After this you have to force push, and everyone who has them has to get yours. PushAs shows you what goes before that.', { host })
    open = await ask(text, { title: t('Change commits on {host}?', { host }), kind: 'warning', okLabel: t('Change them') })
    if (open) play.flip(true)
    return open
  }

  const date = (at: number) => new Date(at * 1000).toLocaleDateString(language.now, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

  function choose(i: number) {
    if (i !== at) play.tick(i % 11)
    at = i
  }
  function shift(from: number, to: number) {
    if (from === to || from > last || to > last || to < 0) return
    play.slide()
    all = move(all, from, to)
    if (writing === from) writing = to
    at = to
  }
  function tuck(i: number) {
    if (i >= free - 1 || all[i].dropped) return
    play.folder(true)
    writing = -1
    all = join(all, i)
    if (all[i].dropped) all = all.with(i, { ...all[i], dropped: false })
    at = i
  }
  function pull(i: number, id: string) {
    play.folder(false)
    writing = -1
    all = part(all, i, id)
  }
  /** Its words for the whole pile. */
  function lend(i: number, slip: Slip) {
    const { subject, body } = slip.message ?? slip
    play.stamp()
    all = all.with(i, { ...all[i], message: { subject, body } })
  }
  function toss(i: number) {
    if (rooted(i) || i >= free) return
    const dropped = !all[i].dropped
    play.flip(!dropped)
    if (writing === i) writing = -1
    all = all.with(i, { ...all[i], dropped })
  }
  async function write(i: number) {
    if (i >= free || all[i].dropped) return
    play.tap()
    writing = writing === i ? -1 : i
    at = i
    await tick()
    if (writing === i) list?.querySelector<HTMLInputElement>('.words input')?.select()
    else list?.focus({ preventScroll: true })
  }
  const say = (i: number, message: { subject: string; body: string }) => (all = all.with(i, { ...all[i], message }))
  function again() {
    play.roll()
    ;[all, writing] = [piles(drafts!), -1]
  }
  async function apply() {
    const repo = path
    sent = true
    const done = await onapply(steps(all.slice(0, free)), open && all.slice(0, free).some((p) => p.head.pushed), was, now)
    if (done) delete left[repo]
    else if (done === false) sent = false
  }

  // ---- Dragging. The others make room as the card goes past the middle of them.

  let drag = $state.raw<{ from: number; to: number; by: number; tall: number }>()
  let stop: (() => void) | undefined
  onDestroy(() => stop?.())
  function grab(event: PointerEvent, from: number) {
    if (event.button || busy || from > last || writing === from || (event.target as Element).closest('button, input, textarea')) return
    const box = list!
    const cards = [...box.querySelectorAll<HTMLElement>('.card')].map((e) => ({ top: e.offsetTop, tall: e.offsetHeight }))
    const [down, scrolled] = [event.clientY, box.scrollTop]
    let y = down
    let frame = 0
    const place = () => {
      const by = y - down + box.scrollTop - scrolled
      if (!drag && Math.abs(by) < 5) return
      if (!drag) play.tap()
      const middle = cards[from].top + cards[from].tall / 2 + by
      let to = from
      while (to < last && middle > cards[to + 1].top + cards[to + 1].tall / 2) to++
      while (to > 0 && middle < cards[to - 1].top + cards[to - 1].tall / 2) to--
      if (drag && to !== drag.to) play.tick(to % 11)
      drag = { from, to, by, tall: cards[from].tall + 8 }
    }
    // Near an edge the list goes along.
    const run = () => {
      const edges = box.getBoundingClientRect()
      const pull = Math.min(0, y - edges.top - 36) + Math.max(0, y - edges.bottom + 36)
      if (drag && pull) (box.scrollTop += pull / 5), place()
      frame = requestAnimationFrame(run)
    }
    const go = (e: PointerEvent) => ((y = e.clientY), place())
    const end = () => {
      stop?.()
      const done = drag
      drag = undefined
      if (done && done.to !== done.from) shift(done.from, done.to)
      else if (!done) choose(from)
    }
    const quit = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || !drag) return
      e.preventDefault()
      e.stopPropagation()
      stop?.()
      drag = undefined
    }
    stop = () => {
      cancelAnimationFrame(frame)
      window.removeEventListener('pointermove', go)
      window.removeEventListener('pointerup', end)
      window.removeEventListener('pointercancel', end)
      window.removeEventListener('keydown', quit, true)
      stop = undefined
    }
    window.addEventListener('pointermove', go)
    window.addEventListener('pointerup', end)
    window.addEventListener('pointercancel', end)
    window.addEventListener('keydown', quit, true)
    frame = requestAnimationFrame(run)
  }
  let before = 0 // how many cards there were
  $effect(() => {
    const now = all.length
    return () => void (before = now)
  })
  /** A card that goes into another, or comes out of it. Not while the list itself comes. */
  const turns = (node: HTMLElement, alone: () => boolean) => scale(node, { duration: alone() && !prefersReducedMotion.current ? 180 : 0, start: 0.96 })
  const off = (i: number) => {
    if (!drag) return ''
    const { from, to, by, tall } = drag
    const y = i === from ? by : i > from && i <= to ? -tall : i < from && i >= to ? tall : 0
    return `translateY(${y}px)${i === from ? ' scale(1.015)' : ''}`
  }

  async function onkeydown(event: KeyboardEvent) {
    if (event.target !== list) return
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (by && event.altKey) shift(at, at + by)
    else if (by && all[at + by]) choose(at + by)
    else if (event.key === 'Enter' || event.key === 'F2') write(at)
    else if (event.key === 'Backspace' || event.key === 'Delete') toss(at)
    else if (letter(event) === 's' && !event.metaKey && !event.ctrlKey) tuck(at)
    else if (!by) return
    event.preventDefault()
    await tick()
    list?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest' })
  }
</script>

<div class="tidy">
  <header>
    <Key icon="back" label={t('Back to the history')} onclick={onclose} />
    <div class="title">
      <h3>{t('Tidy up {name}', { name: branch })}</h3>
      <p>{t('The newest is on top. Drag a card to move it. Your commits only change when you press the button below.')}</p>
    </div>
  </header>

  <!-- The list keeps the focus and handles the keys. -->
  <div class={['list', { dragging: drag }]} role="listbox" tabindex="0" aria-label={t('Commits')} aria-activedescendant="card-{at}" bind:this={list} {onkeydown} {@attach drafts && arrive}>
    {#if drafts && !all.length}<p class="none">{t('There are no commits to tidy up. The last one is a merge.')}</p>{/if}
    {#if drafts && all.length && !free}<p class="hint">{t('All of these are on {host} already.', { host })}</p>{/if}
    {#each all as pile, i (pile.head.id)}
      {const { head, joined, dropped } = $derived(pile)}
      {const { subject, body } = $derived(words(pile))}
      {const locked = $derived(i >= free)}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div
        id="card-{i}"
        class={['card', { dropped, locked, held: drag?.from === i, first: locked && i === free }]}
        role="option"
        aria-selected={i === at}
        style:transform={off(i)}
        animate:flip={{ duration: prefersReducedMotion.current ? 0 : 240 }}
        in:turns={() => before > 0}
        out:turns={() => all.length > 0}
        onpointerdown={(e) => grab(e, i)}
      >
        {#if locked && i === free}
          <div class="shelf">
            <Stroke name="remote" size={16} /><span>{t('On {host} already', { host })}</span>
            <button class="button" disabled={busy} onclick={unlock}>{t('Change these too')}</button>
          </div>
        {/if}
        <div class="plate">
          <span class={['grip', { off: locked || i > last }]}><Stroke name="grip" size={18} /></span>
          <div class="says">
            <strong>{subject || t('No message')}</strong>
            <span>{mine.has(head.email.toLowerCase()) ? '' : `${head.name} · `}{date(head.at)}{joined.length ? ` · ${t('{n} in one', { n: joined.length + 1 })}` : body ? ` · ${body.split('\n')[0]}` : ''}</span>
          </div>
          {#if !locked}
            <div class="keys">
              <span class={['two', { idle: dropped }]} inert={dropped}>
                <Key icon="rename" label={t('Change the message')} tone="plain" small on={false} onclick={() => write(i)} />
                <Key icon="join" label={t('Put it in the one below')} tone="plain" small disabled={i >= free - 1} onclick={() => tuck(i)} />
              </span>
              <Key icon={dropped ? 'undo' : 'trash'} label={dropped ? t('Keep it after all') : t('Leave it out')} tone={dropped ? '' : 'plain'} small disabled={!dropped && rooted(i)} onclick={() => toss(i)} />
            </div>
          {/if}
        </div>
        {#if writing === i}
          <div class="words" transition:slide={smooth}>
            <input class="field" aria-label={t('What does this commit do?')} placeholder={t('What does this commit do?')} value={subject} oninput={(e) => say(i, { subject: e.currentTarget.value, body })} onkeydown={(e) => (e.key === 'Enter' && !e.isComposing) || e.key === 'Escape' ? (e.preventDefault(), e.stopPropagation(), write(i)) : 0} />
            <textarea class="field" rows="3" aria-label={t('Description')} placeholder={t('Why, if it needs saying')} value={body} oninput={(e) => say(i, { subject, body: e.currentTarget.value })} onkeydown={(e) => (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) || e.key === 'Escape' ? (e.preventDefault(), e.stopPropagation(), write(i)) : 0}></textarea>
            <button class="button" onclick={() => write(i)}>{t('Done')}</button>
          </div>
        {/if}
        {#each joined as slip (slip.id)}
          <div class="slip" transition:slide={smooth}>
            <span>{(slip.message ?? slip).subject}</span>
            {#if !locked && !dropped}
              <div class="keys">
                <Key icon="rename" label={t('Use this message for all of it')} tone="plain" small onclick={() => lend(i, slip)} />
                <Key icon="undo" label={t('Take it out again')} tone="plain" small onclick={() => pull(i, slip.id)} />
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/each}
  </div>

  <footer>
    <div class="screen" role="status" aria-label={t('{was} become {now}', { was: commitCount(was), now })}>
      {#each `${was}` as digit, i (i)}<Letter label={digit} color="var(--quiet)" size={16} />{/each}
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M2.5 8h10M9 4.5L12.5 8 9 11.5" /></svg>
      {#each `${now}` as digit, i (i)}<Letter label={digit} color={told ? 'var(--lamp)' : 'var(--quiet)'} size={16} />{/each}
    </div>
    {#if error}<p class="bad" role="alert">{error}</p>{/if}
    <span class="gap"></span>
    <button class="button" disabled={!told || busy} onclick={again}>{t('Start over')}</button>
    <button class="button main" disabled={!told || busy || empty} onclick={apply}>{t('Tidy up')}</button>
  </footer>
</div>

<style>
  .tidy {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100%;
    min-height: 0;
  }

  .two {
    display: flex;
    gap: inherit;
    transition: opacity 160ms ease;
  }

  header,
  footer {
    display: flex;
    flex-shrink: 0;
    gap: 10px;
    align-items: center;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  h3 {
    margin: 0;
    overflow: hidden;
    font-size: 16px;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    color: var(--quiet);
    font-size: 13px;
    text-wrap: pretty;
  }

  .list {
    position: relative;
    flex: 1;
    min-height: 0;
    padding: 10px 0 2px 10px;
    overflow: hidden auto;
    scrollbar-gutter: stable;
    border-radius: 16px;
    outline-offset: -2px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .none,
  .hint {
    padding: 22px;
    text-align: center;
  }

  .card {
    position: relative;
    margin-bottom: 8px;
    touch-action: pan-y;
  }

  .dragging .card:not(.held) {
    transition: transform 220ms var(--ease-out);
  }

  .held {
    z-index: 2;
  }

  .plate {
    position: relative;
    z-index: 1;
    display: flex;
    gap: 10px;
    align-items: center;
    min-height: 50px;
    padding: 5px 8px 5px 6px;
    border-radius: 13px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: background-color 180ms ease, box-shadow 180ms ease, opacity 180ms ease;
  }

  .plate:hover {
    background-color: var(--tile-hover);
  }

  .held .plate {
    box-shadow: var(--float);
  }

  .card[aria-selected='true'] .plate {
    box-shadow: var(--key), inset 3px 0 0 var(--lamp);
  }

  .held[aria-selected='true'] .plate {
    box-shadow: var(--float), inset 3px 0 0 var(--lamp);
  }

  .grip {
    color: var(--quiet);
    cursor: grab;
  }

  .grip.off {
    opacity: 0.25;
    cursor: default;
  }

  .dragging,
  .dragging .grip {
    cursor: grabbing;
  }

  .grip :global(path) {
    stroke-width: 2.2;
  }

  .says {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 19px;
  }

  .says > *,
  .slip > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .says strong {
    font-weight: 500;
  }

  .says span {
    color: var(--quiet);
    font-size: 12.5px;
  }

  .keys {
    display: flex;
    flex-shrink: 0;
    gap: 2px;
  }

  /* Taken out: it lies in the well instead of on it. */
  .dropped .plate {
    background: transparent;
    box-shadow: var(--pressed);
  }

  .dropped strong {
    text-decoration: line-through;
  }

  .dropped :is(.says, .slip, .grip) {
    opacity: 0.55;
  }

  /* What went into it lies under it, a bit further in. */
  .slip {
    display: flex;
    gap: 10px;
    align-items: center;
    height: 36px;
    margin: -5px 12px 0;
    padding: 5px 6px 0 26px;
    overflow: hidden;
    border-radius: 0 0 11px 11px;
    background: color-mix(in oklab, var(--tile) 62%, var(--well)) var(--sheen);
    box-shadow: inset 0 7px 6px -5px var(--dusk), 0 0 0 1px var(--rim), 0 2px 2px var(--rim);
    color: var(--quiet);
    font-size: 13px;
  }

  .slip > span {
    flex: 1;
  }

  .words {
    display: grid;
    gap: 8px;
    justify-items: end;
    margin: -5px 12px 0;
    padding: 15px 10px 10px;
    border-radius: 0 0 13px 13px;
    background: color-mix(in oklab, var(--tile) 62%, var(--well));
    box-shadow: inset 0 7px 6px -5px var(--dusk), 0 0 0 1px var(--rim), 0 2px 2px var(--rim);
  }

  textarea {
    color: inherit;
    font: inherit;
    resize: none;
  }

  .shelf {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 12px 4px 9px 8px;
    color: var(--quiet);
    font-size: 13px;
    font-weight: 500;
  }

  .shelf span {
    flex: 1;
    min-width: 0;
  }

  .shelf .button {
    padding: 3px 12px;
    font-size: 13px;
  }

  .locked .plate {
    background: transparent;
    box-shadow: inset 0 0 0 1px var(--rim);
  }

  .locked .says {
    opacity: 0.7;
  }

  .screen {
    display: flex;
    flex-shrink: 0;
    gap: 3px;
    align-items: center;
    height: 34px;
    padding: 0 11px;
  }

  .screen svg {
    fill: none;
    stroke: var(--quiet);
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.6;
  }

  .screen > svg:not(:has(.bulbs)) {
    margin: 0 5px;
  }

  .gap {
    flex: 1;
  }

  .bad {
    min-width: 0;
    color: var(--alert-text);
  }

  .bad + .gap {
    display: none;
  }

  .bad {
    flex: 1;
  }

  @media (prefers-reduced-motion: reduce) {
    .dragging .card:not(.held) {
      transition: none;
    }
  }
</style>
