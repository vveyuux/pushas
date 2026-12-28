<script lang="ts" module>
  /** One side of it: an ID or the full name of a branch or tag, and what to call it. */
  export type End = { ref: string; name: string }
  /** `apart` are two branches, which each went their own way since a commit they both have. */
  export type Ends = { from: End; to: End; apart: boolean }
</script>

<script lang="ts">
  import { api, type Compared, type Of } from './api'
  import DiffView from './DiffView.svelte'
  import { answer, commitCount, fileCount, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { arrive } from './leave'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'

  /** Two branches or commits next to each other. */
  let { path, ends, stamp, onclose }: { path: string; ends: Ends; /** Another one means that a branch can have moved. */ stamp: unknown; onclose: () => void } = $props()

  const MOST = 600
  let swapped = $state(false)
  let since = $state(true)
  let shown = $state.raw<Compared>()
  let error = $state('')
  let chosen = $state('')

  const from = $derived(swapped ? ends.to : ends.from)
  const to = $derived(swapped ? ends.from : ends.to)
  const only = $derived(ends.apart && since)

  let turn = 0
  $effect(() => {
    void stamp
    const mine = ++turn
    api.compare(path, from.ref, to.ref, only).then(
      (next) => mine === turn && JSON.stringify(next) !== JSON.stringify(shown) && ([shown, error] = [next, '']),
      (e) => mine === turn && (error = answer(String(e))),
    )
  })

  const files = $derived(shown?.files ?? [])
  const at = $derived(Math.max(0, files.findIndex((f) => f.path === chosen)))
  const of = $derived<Of | undefined>(files[at] && { file: files[at].path, from: files[at].from, commit: shown!.to, base: shown!.from })
  const sum = (what: 'added' | 'removed') => files.reduce((n, f) => n + (f[what] ?? 0), 0)

  function choose(i: number) {
    play.tick(i % 11)
    chosen = files[i].path
  }
  function onkeydown(event: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (!by || !files[at + by]) return
    event.preventDefault()
    choose(at + by)
    document.getElementById(`other-${at}`)?.scrollIntoView({ block: 'nearest' })
  }
</script>

<div class="compare">
  <section class="left">
    <div class="ends">
      <div class="names">
        {#key swapped}
          <span title={from.name}><i></i><em>{from.name}</em></span>
          <span class="to" title={to.name}><i></i><em>{to.name}</em></span>
        {/key}
      </div>
      <Key icon="swap" label={t('The other way around')} onclick={() => (play.slide(), (swapped = !swapped))} />
    </div>
    {#if ends.apart}
      <Segments label={t('What to compare')} options={[{ name: t('What it adds'), value: 'since' }, { name: t('All that differs'), value: 'all' }]} value={since ? 'since' : 'all'} onpick={(next) => (since = next === 'since')} />
    {/if}
    <p {@attach shown && arrive}>
      {#if shown}
        <span>{fileCount(files.length)}</span><b class="more">+{sum('added')}</b><b class="less">−{sum('removed')}</b>
        {#if shown.ahead}<span>{t('{commits} ahead', { commits: commitCount(shown.ahead) })}</span>{/if}
        {#if shown.behind}<span>{t('{commits} behind', { commits: commitCount(shown.behind) })}</span>{/if}
      {:else}&nbsp;{/if}
    </p>
    <div class="list" role="listbox" tabindex="0" aria-label={t('Files')} aria-activedescendant="other-{at}" {onkeydown} {@attach shown && arrive}>
      {#each files.slice(0, MOST) as file, i (file.path)}
        {const cut = $derived(file.path.lastIndexOf('/') + 1)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
        <div id="other-{i}" class="file" role="option" aria-selected={i === at} title={file.from ? `${file.from} → ${file.path}` : file.path} onclick={() => choose(i)}>
          <strong>{file.path.slice(cut)}</strong><span>{file.path.slice(0, cut)}</span>
          {#if file.added !== null}<b class="more">+{file.added}</b><b class="less">−{file.removed}</b>{/if}
        </div>
      {/each}
      {#if files.length > MOST}<p class="rest">{t('{n} more', { n: files.length - MOST })}</p>{/if}
    </div>
  </section>
  <section class="right">
    <DiffView {path} {of} stamp={shown} empty={error || (shown ? t('Nothing is different.') : '')}>
      {#snippet keys()}<Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />{/snippet}
    </DiffView>
    {#if !of}<span class="close"><Key icon="close" label={t('Close')} tone="plain" onclick={onclose} /></span>{/if}
  </section>
</div>

<style>
  .compare {
    display: grid;
    grid-template-columns: minmax(230px, 320px) minmax(0, 1fr);
    gap: 14px;
    height: 100%;
    min-height: 0;
  }

  section {
    position: relative;
    min-width: 0;
    min-height: 0;
  }

  .left {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .left > :global(.group) {
    align-self: stretch;
  }

  .left > :global(.group > label) {
    flex: 1;
  }

  .ends {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  /* A line from the one to the other. */
  .names {
    position: relative;
    display: grid;
    flex: 1;
    gap: 6px;
    min-width: 0;
  }

  .names::before {
    content: '';
    position: absolute;
    top: 14px;
    bottom: 14px;
    left: 5px;
    width: 2px;
    background: linear-gradient(var(--ring), var(--lamp));
    transform-origin: 50% 0;
    animation: run 380ms var(--ease-out) 120ms backwards;
  }

  .names span {
    display: flex;
    gap: 11px;
    align-items: center;
    min-width: 0;
    font-weight: 500;
    animation: come 220ms var(--ease-out);
  }

  em {
    overflow: hidden;
    font-style: normal;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  i {
    position: relative;
    flex-shrink: 0;
    width: 12px;
    height: 12px;
    border: 2px solid var(--card);
    border-radius: 50%;
    background: var(--ring);
    box-shadow: var(--led);
    animation: pop 320ms cubic-bezier(0.34, 1.56, 0.64, 1) 80ms backwards;
  }

  .to i {
    background: var(--lamp);
    box-shadow: var(--led), 0 0 7px var(--lamp);
    animation-delay: 300ms;
  }

  /* The line runs from the one to the other, and lights it. */
  @keyframes run {
    from {
      transform: scaleY(0);
    }
  }

  @keyframes pop {
    from {
      transform: scale(0);
    }
  }

  @keyframes come {
    from {
      opacity: 0;
    }
  }

  p {
    display: flex;
    flex-wrap: wrap;
    gap: 0 10px;
    color: var(--quiet);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  b {
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  .more {
    color: light-dark(#12804f, #4fd69c);
  }

  .less {
    color: light-dark(#b3264a, #ff8ba5);
  }

  .list {
    flex: 1;
    min-height: 0;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 14px;
    outline-offset: -2px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .file {
    display: flex;
    gap: 7px;
    align-items: baseline;
    height: 34px;
    padding: 6px 10px;
    border-radius: 10px;
    white-space: nowrap;
    content-visibility: auto;
  }

  .file strong,
  .file span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .file strong {
    font-weight: 500;
  }

  .file span {
    flex: 1 9 0;
    color: var(--quiet);
    font-size: 12.5px;
  }

  .file b {
    font-size: 12.5px;
  }

  .file:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  .file[aria-selected='true'] {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 26%, transparent), color-mix(in oklab, var(--lamp) 9%, transparent) 80%);
  }

  .rest {
    padding: 8px 10px;
  }

  .close {
    position: absolute;
    top: 8px;
    right: 8px;
  }

  @media (max-width: 760px) {
    .compare {
      grid-template: minmax(220px, 45%) minmax(0, 1fr) / minmax(0, 1fr);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .names::before,
    .names span,
    i {
      animation: none;
    }
  }
</style>
