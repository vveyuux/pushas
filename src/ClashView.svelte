<script lang="ts">
  import { api, type Clash, type Deed, type Halfway, type Side } from './api'
  import { around } from './diff'
  import { answer, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { play } from './sound.svelte'

  /** A file both sides changed. You choose what stays for each place, or take one side for all of it. */
  let {
    path,
    file,
    halfway,
    stamp,
    busy,
    onact,
    onedit,
    onback,
  }: {
    path: string
    file: string
    halfway: Halfway
    /** Another one means that the file can have changed. */
    stamp: unknown
    busy: boolean
    onact: (deed: Deed, said: string) => void
    onedit: () => void
    /** Back to the list, in a small window. */
    onback?: () => void
  } = $props()

  let clash = $state.raw<Clash & { file: string }>()
  let error = $state('')
  let picks = $state<Record<number, string>>({})

  let turn = 0
  $effect(() => {
    void stamp
    const [mine, now] = [++turn, file]
    api.clash(path, now).then(
      (next) => {
        if (mine !== turn || (clash?.seen === next.seen && clash.file === now && !error)) return
        if (clash?.seen !== next.seen || clash.file !== now) picks = {}
        ;[clash, error] = [{ ...next, file: now }, '']
      },
      (e) => mine === turn && (error = answer(String(e))),
    )
  })

  const parts = $derived(around(clash?.parts ?? []))
  const places = $derived(parts.flatMap((part, i) => ('ours' in part ? [i] : [])))
  const chosen = $derived(places.filter((i) => picks[i]).length)
  const cut = $derived(file.lastIndexOf('/') + 1)
  const rows = (text: string) => text.replace(/\n$/, '').split('\n')
  const ways = $derived([
    { value: 'ours', label: t('Ours') },
    { value: 'theirs', label: t('Theirs') },
    { value: 'both', label: t('Both') },
    { value: 'none', label: t('Neither') },
  ])

  function pick(place: number, value: string) {
    play.flip(true)
    picks[place] = value
  }
  const take = (side: Side) => onact({ act: 'take', file, side }, t('Took {side} for {file}.', { side: side === 'ours' ? halfway.ours : halfway.theirs, file: file.slice(cut) }))
  const settle = () => onact({ act: 'settle', file, picks: places.map((i) => picks[i]), seen: clash!.seen }, '')
</script>

{#snippet some(lines: string[])}{#each lines as line, i (i)}<div>{line || ' '}</div>{/each}{/snippet}

<div class="clash">
  <header>
    {#if onback}<Key icon="back" label={t('Back to the files')} tone="plain" onclick={onback} />{/if}
    <div class="name" title={file}><strong>{file.slice(cut)}</strong><span>{file.slice(0, cut)}</span></div>
    <Key icon="edit" label={t('Open in your editor')} onclick={onedit} />
  </header>
  <div class="glass screen">
    {#if error}
      <p>{error}</p>
    {:else if clash && places.length}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="view" role="region" aria-label={file} tabindex="0">
        {#each parts as part, i (i)}
          {#if 'ours' in part}
            <section class={picks[i]} aria-label={t('Place {n} of {total}', { n: places.indexOf(i) + 1, total: places.length })}>
              <div class="side ours"><b>{t('Ours')}<span>{halfway.ours}</span></b><div class="code">{@render some(part.ours ? rows(part.ours) : [t('Nothing here')])}</div></div>
              {#if part.base !== null}<div class="side base"><b>{t('Before')}</b><div class="code">{@render some(part.base ? rows(part.base) : [t('Nothing here')])}</div></div>{/if}
              <div class="side theirs"><b>{t('Theirs')}<span>{halfway.theirs}</span></b><div class="code">{@render some(part.theirs ? rows(part.theirs) : [t('Nothing here')])}</div></div>
              <div class="ways">
                {#each ways as { value, label } (value)}
                  <button class="button" aria-pressed={picks[i] === value} onclick={() => pick(i, value)}>{label}</button>
                {/each}
              </div>
            </section>
          {:else if 'top' in part}
            <div class="code same">
              {@render some(part.top)}{#if part.left}<span class="left">{t('{n} lines are the same', { n: part.left })}</span>{/if}{@render some(part.end)}
            </div>
          {/if}
        {/each}
      </div>
    {:else if clash}
      <p>{!clash.ours || !clash.theirs
          ? t('{side} deleted this file, the other one changed it. Choose which one stays.', { side: clash.ours ? halfway.theirs : halfway.ours })
          : clash.kind === 'text'
            ? t('Nothing clashes in this file any more. Mark it as resolved.')
            : t("PushAs can't show the places in this file. Take one side, or open it in your editor.")}</p>
    {/if}
  </div>
  <footer>
    <button class="button" disabled={busy} onclick={() => take('ours')}>{t('Take all of ours')}</button>
    <button class="button" disabled={busy} onclick={() => take('theirs')}>{t('Take all of theirs')}</button>
    {#if places.length}
      <button class="button main" disabled={busy || chosen < places.length} onclick={settle}>{chosen < places.length ? t('{done} of {total} chosen', { done: chosen, total: places.length }) : t('Mark as resolved')}</button>
    {:else}
      <button class="button main" disabled={busy || !clash} onclick={() => onact({ act: 'resolve', files: [file] }, '')}>{t('Mark as resolved')}</button>
    {/if}
  </footer>
</div>

<style>
  .clash {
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

  .glass {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: 14px;
  }

  .view {
    height: 100%;
    padding: 12px;
    overflow: auto;
    border-radius: inherit;
    outline-offset: -3px;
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

  .code {
    padding: 2px 12px;
    overflow-x: auto;
    font: 12.5px/20px ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, 'Anuphan', monospace;
    tab-size: 4;
    white-space: pre;
    user-select: text;
    -webkit-user-select: text;
  }

  .same {
    color: var(--quiet);
  }

  .left {
    display: block;
    margin: 4px 0;
    font: 12.5px/20px 'Anuphan', system-ui, sans-serif;
    opacity: 0.75;
  }

  section {
    margin: 8px 0;
    overflow: hidden;
    border-radius: 12px;
    background: rgb(255 255 255 / 0.045);
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.08), 0 0 0 1px rgb(0 0 0 / 0.5);
  }

  .side {
    padding: 6px 0;
    border-left: 3px solid var(--side);
    background: linear-gradient(90deg, color-mix(in srgb, var(--side) 18%, transparent), transparent 320px);
    transition: opacity 200ms ease;
  }

  .ours {
    --side: #6ea1ff;
  }

  .theirs {
    --side: #d58cff;
  }

  .base {
    --side: #6d6d78;
  }

  .side b {
    display: flex;
    gap: 8px;
    padding: 0 12px;
    color: var(--side);
    font-size: 12.5px;
    font-weight: 600;
  }

  .side span {
    overflow: hidden;
    color: var(--quiet);
    font-weight: 400;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* What doesn't stay goes dim. */
  section:is(.ours, .none) .theirs,
  section:is(.theirs, .none) .ours,
  section:is(.ours, .theirs, .both, .none) .base {
    opacity: 0.3;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
    padding: 9px 12px 11px;
  }

  .ways .button {
    padding: 3px 12px;
    font-size: 13px;
  }

  .ways [aria-pressed='true'],
  .ways [aria-pressed='true']:hover {
    background: var(--well);
    box-shadow: var(--pressed);
    color: var(--lamp);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    flex-shrink: 0;
    gap: 8px;
  }

  footer .main {
    min-width: 150px;
    margin-left: auto;
    font-variant-numeric: tabular-nums;
  }
</style>
