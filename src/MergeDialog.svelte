<script lang="ts">
  import { untrack } from 'svelte'
  import type { Coming, JoinHow } from './api'
  import { commitCount, t } from './i18n.svelte'
  import { apart, message, type Person } from './message'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Ways from './Ways.svelte'

  /** Takes another branch in, and asks how. The screen shows what the history looks like after that. */
  let {
    name,
    branch,
    path,
    coming,
    mine,
    onmerge,
    onclose,
  }: { name: string; /** The one you are on. */ branch: string; path: string; coming: Coming; /** Your own emails. */ mine: Set<string>; onmerge: (how: JoinHow, message: string) => void; onclose: () => void } = $props()

  const { own, count, always, commits } = untrack(() => coming)
  // How you did it in this repo the last time.
  const past: Record<string, JoinHow> = JSON.parse(localStorage.getItem('joins') ?? '{}')
  let how = $state<JoinHow>(untrack(() => past[path]) ?? (always ? 'commit' : 'plain'))
  const now = $derived(own && how === 'commit' ? 'plain' : how) // with commits on both sides the two are the same

  const first = untrack(() => (commits.length === 1 ? { subject: commits[0].subject, ...apart(commits[0].body) } : undefined))
  const spoken = untrack(() => name.split('/').at(-1)!.replace(/[-_]+/g, ' ').trim())
  let subject = $state(first?.subject ?? spoken.charAt(0).toUpperCase() + spoken.slice(1))
  let body = $state(first?.body ?? commits.map((c) => `- ${c.subject}`).join('\n'))
  const people = untrack(() => [...new Map([...commits, ...(first?.people ?? [])].filter((c) => !mine.has(c.email)).map(({ name, email }): [string, Person] => [email, { name, email }])).values()])

  const ways = $derived([
    ...(own
      ? [{ value: 'plain' as const, title: 'Merge commit', text: t('One more commit brings both lines together.') }]
      : [
          { value: 'plain' as const, title: 'Fast-forward', text: t('{branch} has no commits of its own, so it only moves ahead.', { branch }) },
          { value: 'commit' as const, title: 'Merge commit', text: t('One more commit on top, so you still see that this was a branch.') },
        ]),
    { value: 'squash' as const, title: 'Squash', text: count === 1 ? t('A new commit with the same changes. The branch itself stays as it is.') : t('All {commits} become one new commit. The branch itself stays as it is.', { commits: commitCount(count) }) },
  ])

  // ---- The picture: your line above, the other one below
  const STEP = 30
  const [UP, LOW] = [14, 62]
  const many = untrack(() => Math.min(count, 3))
  const x = (at: number) => 8 + at * STEP
  const end = 2 + many
  const curve = (from: number, a: number, to: number, b: number) => `M${x(from)} ${a}C${x(from) + 16} ${a} ${x(to) - 16} ${b} ${x(to)} ${b}`
  const joins = $derived(now === 'commit' || (own > 0 && now === 'plain'))
  const lines = $derived([
    { d: `M${x(0)} ${UP}H${x(own ? 2 : 1)}`, on: true },
    { d: `M${x(1)} ${UP}H${x(end - 1)}`, on: !joins && now === 'plain', tint: true },
    { d: `M${x(own ? 2 : 1)} ${UP}H${x(end)}`, on: joins || now === 'squash' },
    { d: `${curve(1, UP, 2, LOW)}H${x(end - 1)}`, on: joins || now === 'squash', tint: true, far: now === 'squash' },
    { d: curve(end - 1, LOW, end, UP), on: joins, tint: true },
  ])
  const dots = $derived<{ at: number; y: number; on: boolean; mine?: boolean; ring?: boolean; big?: boolean }[]>([
    ...[0, 1, ...(own ? [2] : [])].map((at) => ({ at, y: UP, on: true, mine: true })),
    ...(own ? [] : Array.from({ length: many }, (_, i) => ({ at: 2 + i, y: UP, on: now === 'plain' }))),
    ...Array.from({ length: many }, (_, i) => ({ at: 2 + i, y: LOW, on: joins, ring: now === 'squash' })),
    { at: end, y: UP, on: joins || now === 'squash', big: true },
  ])

  function submit() {
    localStorage.setItem('joins', JSON.stringify({ ...past, [path]: how }))
    onmerge(now, now === 'squash' ? message(subject, body, people) : '')
    onclose()
  }
</script>

<Sheet step="choose" error="" busy={false} onsubmit={submit} {onclose}>
  {#snippet screen()}
    <div class={['lines', 'screen', now]} aria-hidden="true">
      <div class="names"><b>{branch}</b><b class="far">{name}</b></div>
      <div class="map" style:width="{x(end) + 9}px">
        <svg width={x(end) + 9} height="76">{#each lines as { d, on, tint, far }, i (i)}<path {d} class={{ on, tint, far }} />{/each}</svg>
        {#each dots as { at, y, on, mine, ring, big }, i (i)}<i class={{ on, mine, ring, big }} style:left="{x(at)}px" style:top="{y}px" style:--n={at}></i>{/each}
      </div>
    </div>
  {/snippet}

  <h2 id="sheet-title">{t('Merge {name}', { name })}</h2>
  <p>{t('This brings {commits} into {branch}.', { commits: commitCount(count), branch })}</p>
  <Ways {ways} value={now} onpick={(next) => (how = next)} />
  {#if now === 'squash'}
    <div class="says">
      <input class="field" aria-label={t('What does this commit do?')} placeholder={t('What does this commit do?')} autocomplete="off" bind:value={subject} />
      <textarea class="field" rows="3" aria-label={t('Description')} placeholder={t('Why, if it needs saying')} bind:value={body}></textarea>
    </div>
  {/if}

  {#snippet footer()}
    <button type="button" class="button" onclick={() => (play.tap(), onclose())}>{t('Cancel')}</button>
    <button class="button main" disabled={now === 'squash' && !subject.trim()}>{now === 'squash' ? t('Squash and merge') : t('Merge')}</button>
  {/snippet}
</Sheet>

<style>
  .lines {
    display: flex;
    gap: 18px;
    align-items: center;
    justify-content: center;
    height: 132px;
    padding: 0 16px;
    overflow: hidden;
    border-radius: 14px;
  }

  .names {
    display: grid;
    flex: 0 1 auto;
    grid-template-rows: 28px 28px;
    gap: 20px;
    align-items: center;
    min-width: 0;
    max-width: 190px;
    text-align: right;
  }

  b {
    overflow: hidden;
    font-size: 13px;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .far {
    color: var(--lamp);
    transition: opacity 180ms ease;
  }

  /* Then it is all one line. */
  .plain.lines:not(:has(.big.on)) .far {
    opacity: 0.45;
  }

  .map {
    position: relative;
    flex-shrink: 0;
    height: 76px;
  }

  svg {
    position: absolute;
    inset: 0;
    fill: none;
    stroke: rgb(255 255 255 / 0.32);
    stroke-width: 2;
    stroke-linecap: round;
  }

  path {
    opacity: 0;
    transition: opacity 180ms ease;
  }

  path.on {
    opacity: 1;
  }

  path.tint {
    stroke: color-mix(in oklab, var(--tint) 75%, #1b1b1e);
  }

  /* What stays behind. */
  path.far.on {
    opacity: 0.35;
  }

  i {
    position: absolute;
    width: 12px;
    height: 12px;
    margin: -6px;
  }

  i::before,
  i::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    opacity: 0;
    transform: scale(0.4);
    transition: transform 0s 120ms, opacity 120ms ease;
  }

  /* It hides the line behind it. */
  i::before {
    inset: 0.5px;
    border: 1.5px solid color-mix(in oklab, var(--tint) 60%, #1b1b1e);
    background: var(--screen);
  }

  i::after {
    background: var(--bead), var(--tint);
  }

  .mine::after {
    background: var(--bead), #a9a9b2;
  }

  .big {
    width: 16px;
    height: 16px;
    margin: -8px;
  }

  .big.on::after {
    box-shadow: 0 0 12px var(--tint);
  }

  /* They come up where they are, one after the other. */
  .on::after,
  .ring::before {
    opacity: 1;
    transform: none;
    transition: transform 240ms var(--ease-out) calc(var(--n) * 24ms), opacity 100ms ease calc(var(--n) * 24ms);
  }

  .says {
    display: grid;
    gap: 8px;
    margin-top: 14px;
  }

  textarea {
    height: auto;
    padding: 8px 12px;
    color: inherit;
    font: inherit;
    line-height: 20px;
    resize: none;
  }

  @media (max-width: 500px) {
    .names {
      max-width: 116px;
    }

    .lines {
      gap: 12px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    i::before,
    i::after,
    .on::after,
    .ring::before {
      transition: opacity 120ms ease;
    }
  }
</style>
