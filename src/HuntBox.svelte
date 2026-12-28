<script lang="ts">
  import type { Deed, Work } from './api'
  import { commitCount, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { play } from './sound.svelte'

  /** Asks of one commit after another whether it works, until only the one that broke it is left. */
  let { work, busy, onact, onshow }: { work: Work; busy: boolean; onact: (deed: Deed, said: string) => void; onshow: (id: string) => void } = $props()

  const hunt = $derived(work.halfway?.hunt ?? { said: '', among: 0, left: 0, found: null })
  const stuck = $derived(!hunt.found && hunt.among > 1 && !hunt.left)
  const over = $derived(!!hunt.found || stuck)
  const lamps = $derived([...hunt.said, ...Array.from({ length: hunt.left }, (_, i) => (i ? '' : 'now'))])
  const says: Record<string, string> = $derived({ g: t('It works'), b: t('It is broken'), s: t('Skipped') })

  let was = ''
  $effect(() => {
    const id = hunt.found?.id ?? ''
    if (id && id !== was) play.success()
    was = id
  })

  const say = (how: 'good' | 'bad' | 'skip') => (play.tap(), onact({ act: 'verdict', how }, ''))
  const end = () => onact({ act: 'abort' }, t('You are back on {name}.', { name: work.halfway?.ours || 'HEAD' }))
</script>

<div class="screen tries" role="img" aria-label={t('{n} tried, about {left} to go', { n: hunt.said.length, left: hunt.left })}>
  {#each lamps as lamp, i (i)}<i class={lamp} title={says[lamp]}></i>{/each}
  <span>{#if hunt.found}{t('Found')}{:else if hunt.among}{t('{commits} left', { commits: commitCount(hunt.among) })}{/if}</span>
</div>

{#if hunt.found}
  {const { id, subject, name } = $derived(hunt.found)}
  <strong>{t('This commit broke it')}</strong>
  <button class="commit" title={subject} onclick={() => onshow(id)}><b>{subject}</b><span>{name} · {id.slice(0, 7)}</span></button>
{:else if stuck}
  <strong>{t('It is one of these {n}', { n: hunt.among })}</strong>
  <p>{t('You skipped the rest, so git can not tell which one.')}</p>
{:else}
  <strong>{t('Does it work here?')}</strong>
  <button class="commit" title={work.last?.subject} onclick={() => onshow(work.head)}><b>{work.last?.subject}</b><span>{t('Your folder is at {id} now. Try it, then say.', { id: work.head.slice(0, 7) })}</span></button>
{/if}

<div class="row">
  <button class="button" disabled={busy} onclick={end}>{over ? t('Go back') : t('Stop')}</button>
  {#if hunt.found}
    <button class="button main" onclick={() => onshow(hunt.found!.id)}>{t('Show it')}</button>
  {:else if !stuck}
    <span class="gap"></span>
    <Key icon="skip" label={t('Skip: I can not tell')} disabled={busy} onclick={() => say('skip')} />
    <button class="button bad" disabled={busy} onclick={() => say('bad')}><i></i>{t('Broken')}</button>
    <button class="button good" disabled={busy} onclick={() => say('good')}><i></i>{t('Works')}</button>
  {/if}
</div>

<style>
  .tries {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    min-height: 36px;
    padding: 6px 13px;
    border-radius: 12px;
  }

  .tries span {
    margin-left: auto;
    color: var(--quiet);
    font-size: 12.5px;
  }

  i {
    --light: var(--unlit);
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--light);
    transition: background-color 240ms ease, box-shadow 240ms ease;
  }

  .g,
  .good i {
    --light: #27b07c;
  }

  .b,
  .bad i {
    --light: var(--alert);
  }

  .s {
    --light: #8a8a92;
  }

  .g,
  .b,
  .s,
  .button i {
    background: var(--bead), var(--light);
    box-shadow: 0 0 7px color-mix(in srgb, var(--light) 65%, transparent);
  }

  /* The one you are at. */
  .now {
    box-shadow: 0 0 0 2px var(--screen), 0 0 0 3.5px var(--lamp);
  }

  strong {
    font-weight: 600;
  }

  p {
    color: var(--quiet);
  }

  .commit {
    display: grid;
    gap: 1px;
    min-width: 0;
    padding: 9px 13px 10px;
    border: 0;
    border-radius: 12px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    line-height: 19px;
    text-align: left;
  }

  .commit > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .commit b {
    font-weight: 500;
  }

  .commit span {
    color: var(--quiet);
    font-size: 12.5px;
  }

  .row {
    display: flex;
    gap: 7px;
    align-items: center;
  }

  .row .main {
    margin-left: auto;
  }

  .gap {
    flex: 1;
  }

  .good,
  .bad {
    display: inline-flex;
    gap: 8px;
    align-items: center;
  }
</style>
