<script lang="ts">
  import { api, type Of, type Stash } from './api'
  import DiffView from './DiffView.svelte'
  import { answer, fileCount, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { arrive } from './leave'
  import { play } from './sound.svelte'

  /** What is in a stash, before you put it back. */
  let { path, stash, busy, onapply, ondrop, onclose }: { path: string; stash: Stash; busy: boolean; onapply: (pop: boolean) => void; ondrop: () => void; onclose: () => void } = $props()

  let files = $state.raw<Of[]>()
  let error = $state('')
  let at = $state(0)

  $effect(() => {
    const { id, new: other } = stash
    const some = async (commit: string) => (await api.detail(path, commit)).files.map((f): Of => ({ file: f.path, from: f.from, commit }))
    Promise.all([some(id), other ? some(other) : []]).then(
      (all) => id === stash.id && ([files, at, error] = [all.flat(), 0, '']),
      (e) => (error = answer(String(e))),
    )
  })

  function onkeydown(event: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key]
    if (!by || !files?.[at + by]) return
    event.preventDefault()
    at += by
    play.tick(at % 11)
    document.getElementById(`kept-${at}`)?.scrollIntoView({ block: 'nearest' })
  }
</script>

<div class="stash">
  <section class="left">
    <h3>{stash.message.replace(/^(WIP on|On) [^:]+: /, '')}</h3>
    <p>{stash.message.match(/^(?:WIP on|On) ([^:]+): /)?.[1] ?? ''}{files ? ` · ${fileCount(files.length)}` : ''}</p>
    <div class="list" role="listbox" tabindex="0" aria-label={t('Files')} aria-activedescendant="kept-{at}" {onkeydown} {@attach files && arrive}>
      {#each files ?? [] as { file }, i (file)}
        {const cut = $derived(file.lastIndexOf('/') + 1)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
        <div id="kept-{i}" class="file" role="option" aria-selected={i === at} title={file} onclick={() => (play.tick(i % 11), (at = i))}><strong>{file.slice(cut)}</strong><span>{file.slice(0, cut)}</span></div>
      {/each}
    </div>
    <div class="row">
      <button class="button" disabled={busy} onclick={ondrop}>{t('Drop')}</button>
      <button class="button" disabled={busy} onclick={() => onapply(false)}>{t('Apply')}</button>
      <button class="button main" disabled={busy} onclick={() => onapply(true)}>{t('Pop')}</button>
    </div>
  </section>
  <section class="right">
    <DiffView {path} of={files?.[at]} stamp={stash.id} empty={error}>
      {#snippet keys()}<Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />{/snippet}
    </DiffView>
  </section>
</div>

<style>
  .stash {
    display: grid;
    grid-template-columns: minmax(200px, 300px) minmax(0, 1fr);
    gap: 14px;
    height: 100%;
    min-height: 0;
  }

  section {
    min-width: 0;
    min-height: 0;
  }

  .left {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  p {
    margin-top: -8px;
    color: var(--quiet);
    font-size: 13px;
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
    padding: 6px 10px;
    overflow: hidden;
    border-radius: 10px;
    white-space: nowrap;
  }

  .file strong {
    font-weight: 500;
  }

  .file span {
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--quiet);
    font-size: 12.5px;
  }

  .file:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  .file[aria-selected='true'] {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 26%, transparent), color-mix(in oklab, var(--lamp) 9%, transparent) 80%);
  }

  .row {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }

  @media (max-width: 760px) {
    .stash {
      grid-template: minmax(190px, 40%) minmax(0, 1fr) / minmax(0, 1fr);
    }
  }
</style>
