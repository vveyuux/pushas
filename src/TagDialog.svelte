<script lang="ts">
  import { untrack } from 'svelte'
  import type { Account, Repo } from './api'
  import { place } from './hosts'
  import { repoCount, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Maker from './Maker.svelte'
  import { tagHues } from './color'
  import Paints from './Paints.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import { MOST, same } from './tags'

  /** A tag and the repos that have it. A new one gets its name and color here too. */
  let {
    name = '',
    color,
    repos,
    accounts,
    names,
    onset,
    onclose,
  }: { name?: string; color: string; repos: Repo[]; accounts: Account[]; /** All tags there are. */ names: string[]; onset: (name: string, color: string, paths: string[]) => void; onclose: () => void } = $props()

  const has = (repo: Repo) => repo.tags.some((tag) => same(tag, name))
  let words = $state(untrack(() => name))
  let paint = $state(untrack(() => color))
  let chosen = $state.raw(untrack(() => new Set(repos.filter(has).map((r) => r.path))))
  let filter = $state('')
  // Those that have it are on top, and nothing moves while you choose.
  const rows = untrack(() => [...repos.filter(has), ...repos.filter((r) => !has(r))])
  const listed = $derived(rows.filter((r) => `${r.name} ${r.path} ${r.remote ?? ''} ${r.tags.join(' ')}`.toLowerCase().includes(filter.toLowerCase())))
  const full = $derived(listed.length > 0 && listed.every((r) => chosen.has(r.path)))
  const typed = $derived(words.trim())
  /** Under another name that is there already, the two become one. */
  const twin = $derived(names.find((tag) => same(tag, typed) && !same(tag, name)))
  const LIGHTS = 24

  function toggle(all: Repo[], on: boolean) {
    play.file(on)
    const next = new Set(chosen)
    for (const { path } of all) on ? next.add(path) : next.delete(path)
    chosen = next
  }
</script>

<Sheet step="tag" error="" busy={false} onsubmit={() => typed && (onset(twin ?? typed, paint, [...chosen]), onclose())} {onclose}>
  {#snippet screen()}
    <Maker fresh={!name} name={typed || t('New tag')} color={paint} lit={!!typed} count={chosen.size} of={t('of {repos}', { repos: repoCount(repos.length) })}>
      <span class="lights">{#each { length: LIGHTS }, i (i)}<i class={{ on: i < Math.ceil((chosen.size / repos.length) * LIGHTS) }}></i>{/each}</span>
    </Maker>
  {/snippet}

  <h2 id="sheet-title">{name ? t('Choose repos') : t('New tag')}</h2>
  {#if !name}
  <!-- svelte-ignore a11y_autofocus -->
  <input class="field name" autofocus autocomplete="off" autocapitalize="off" spellcheck="false" maxlength={MOST} aria-label={t('Name')} placeholder={t('Name, as client or team')} bind:value={words} />
  <div class="paints"><Paints of={tagHues} bind:color={paint} /></div>
  {/if}
  <div class="find">
    <input class="field" type="search" placeholder={t('Filter repos')} aria-label={t('Filter repos')} bind:value={filter} onkeydown={(e) => e.key === 'Enter' && e.preventDefault()} />
    <button type="button" class="button" disabled={!listed.length} onclick={() => toggle(listed, !full)}>{full ? t('Choose none') : t('Choose all')}</button>
  </div>
  <ul class="picks">
    {#each listed as repo (repo.path)}
      <li class={{ off: !chosen.has(repo.path) }}>
        <label title={repo.path}>
          <input type="checkbox" checked={chosen.has(repo.path)} onchange={(e) => toggle([repo], e.currentTarget.checked)} />
          <Letter label={repo.name} color={accounts.find((a) => a.id === repo.account)?.color ?? 'var(--ring)'} size={20} />
          <strong>{repo.name}</strong>
          <small>{place(repo.remote).owner}</small>
        </label>
      </li>
    {:else}
      <li class="none">{t('No repos match “{filter}”', { filter })}</li>
    {/each}
  </ul>
  {#if twin}<p class="twin">{t('There is a tag {name} already. The two become one.', { name: twin })}</p>{/if}

  {#snippet footer()}
    <button type="button" class="button" onclick={() => (play.tap(), onclose())}>{t('Cancel')}</button>
    <button class="button main" disabled={!typed}>{name ? t('Save') : t('Add')}</button>
  {/snippet}
</Sheet>

<style>
  .lights {
    display: flex;
    grid-column: 1 / -1;
    gap: 4px;
    justify-content: flex-end;
  }

  .lights i {
    width: 5px;
    height: 9px;
    border-radius: 2px;
    background: var(--unlit);
    transition: background-color 160ms ease, box-shadow 160ms ease;
  }

  .lights .on {
    background: var(--lamp);
    box-shadow: 0 0 6px var(--glow);
  }

  .name {
    margin-top: 14px;
  }

  .paints {
    position: relative;
    z-index: 2; /* the knob opens over the repos */
    margin-top: 14px;
  }

  .find {
    display: flex;
    gap: 8px;
    margin-top: 16px;
  }

  .find .button {
    flex-shrink: 0;
  }

  .picks {
    --depth: 0;
    height: min(260px, calc(100vh - 530px)); /* the same while you filter */
    margin-top: 10px;
  }

  .picks label {
    padding-left: 10px;
  }

  .none {
    padding-left: 10px;
    color: var(--quiet);
  }

  .twin {
    margin-top: 12px;
  }
</style>
