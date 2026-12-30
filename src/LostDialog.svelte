<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { slide } from 'svelte/transition'
  import { api, type Account, type Gone } from './api'
  import { answer, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'

  /** Everything PushAs uses that isn't where it was, and what you can do about each. */
  let {
    gone,
    accounts,
    onchange,
    onstart,
    onedit,
    onclose,
  }: { gone: Gone[]; accounts: Account[]; onchange: () => Promise<void>; onstart: (path: string) => void; onedit: (account: Account) => void; onclose: () => void } = $props()

  let error = $state('')
  const base = (path: string) => path.split(/[\\/]/).pop() || path
  const owner = (one: Gone) => accounts.find((a) => a.id === one.account)
  const count = $derived(gone.filter((g) => g.why !== 'drive').length)
  const icons = {
    repo: 'M4.5 5.2v5.600M11.5 7.2c0 2.600-7 1.400-7 3.600M6.200 3.5a1.700 1.700 0 1 1-3.400 0a1.700 1.700 0 0 1 3.400 0M6.200 12.500a1.700 1.700 0 1 1-3.400 0a1.700 1.700 0 0 1 3.400 0M13.200 5.500a1.700 1.700 0 1 1-3.400 0a1.700 1.700 0 0 1 3.400 0',
    folder: 'M2 4.500a1 1 0 0 1 1-1h3.200l1.600 1.700H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z',
    key: 'M9.500 6.500a3 3 0 1 0-2.200 2.900l.700.700h1.500v1.500H11v1.500h2.500v-2L9.300 7.400',
    drive: 'M2.500 9.500l1.600-5a1 1 0 0 1 1-.700h5.800a1 1 0 0 1 1 .700l1.600 5v2a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1zM2.500 9.500h11M11 11h.01',
  }
  /** The dots turn over to the next word in their place. */
  const word = $derived((count ? `${Math.min(count, 99)} GONE` : gone.length ? 'UNPLUGGED' : 'ALL HERE').padStart(8).slice(0, 9).padEnd(9))

  const says = (one: Gone) =>
    one.why === 'drive'
      ? t("Its drive isn't connected. Nothing to do, it comes back by itself.")
      : one.why === 'git'
        ? t('Its files are there, but the .git in it is gone.')
        : one.kind === 'key'
          ? t('The key of {label}. Repos with this account can\'t push without it.', { label: owner(one)?.label ?? '' })
          : one.kind === 'folder'
            ? t('It gave its repos the account {label}.', { label: owner(one)?.label ?? '' })
            : t('This folder was moved, renamed or deleted.')

  async function run(task: () => Promise<boolean | void>) {
    error = ''
    try {
      if ((await task()) === false) return
      play.success()
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
    await onchange()
  }

  const find = (one: Gone) =>
    run(async () => {
      play.tap()
      const near = one.path.replace(/[\\/][^\\/]*$/, '')
      const to = await open({ directory: one.kind !== 'key', defaultPath: near, title: t('Where is {name} now?', { name: base(one.path) }) })
      if (!to) return false
      if (one.kind === 'repo') await api.relink(one.path, to)
      else if (one.kind === 'key') await api.saveAccount({ ...owner(one)!, key: to.replace(/\.pub$/, '') })
      else {
        await api.setFolder(to, one.account)
        await api.setFolder(one.path, null)
      }
    })

  const forget = (one: Gone) => run(() => (one.kind === 'repo' ? api.removeRepo(one.path) : api.setFolder(one.path, null)))
</script>

<Sheet step="list" {error} busy={false} onsubmit={onclose} {onclose}>
  {#snippet screen()}
    <div class={['stage', 'screen', { fine: !count }]} aria-hidden="true">
      {#each word as sign, i (i)}<span style:--n={i}><Letter label={sign} color="var(--light)" size={46} /></span>{/each}
    </div>
  {/snippet}

  <h2 id="sheet-title">{count ? t("Some things aren't where they were") : gone.length ? t('Waiting for a drive') : t('Everything is in its place')}</h2>
  <p>{count ? t('PushAs looked around their old place and in your other folders. Show it where they are now, or let them go.') : gone.length ? t('Connect it, and its repos work again.') : t('There is nothing left to look for.')}</p>
  <ul>
    {#each gone as one (one.kind + one.path + one.account)}
      <li transition:slide={{ duration: prefersReducedMotion.current ? 0 : 300, easing: cubicOut }}>
        <span class={['tile screen', { off: one.why === 'drive' }]}><svg viewBox="0 0 16 16" width="20" height="20" aria-hidden="true"><path d={icons[one.why === 'drive' ? 'drive' : one.kind]} /></svg></span>
        <div class="text">
          <strong>{base(one.path)}</strong>
          <span>{says(one)}</span>
          <span class="path" title={one.path}>{one.path}</span>
        </div>
        {#if one.why !== 'drive'}
          <div class="keys">
            {#if one.why === 'git'}<button type="button" class="button" onclick={() => onstart(one.path)}>{t('Initialize')}</button>
            {:else}<button type="button" class="button" onclick={() => find(one)}>{t('Find it')}</button>{/if}
            {#if one.kind === 'key'}<button type="button" class="button" onclick={() => onedit(owner(one)!)}>{t('Other key')}</button>
            {:else}<button type="button" class="button" onclick={() => forget(one)}>{t('Let go')}</button>{/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>

  {#snippet footer()}<button class="button main">{t('Done')}</button>{/snippet}
</Sheet>

<style>
  .stage {
    --light: #f0834c;
    display: flex;
    gap: 7px;
    align-items: center;
    justify-content: center;
    height: 118px;
    border-radius: 14px;
  }

  .fine {
    --light: #3fd488;
  }

  .stage span {
    display: flex;
    animation: come 360ms var(--ease-out) calc(var(--n) * 45ms) backwards;
  }

  .stage :global(.bulbs) {
    transition: stroke 420ms ease calc(var(--n) * 55ms);
  }

  ul {
    max-height: min(330px, 40vh);
    margin: 12px -12px 0 0;
    padding: 0 12px 0 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 9px 0;
  }

  .tile {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 12px;
    color: #f0834c;
  }

  .off {
    color: var(--quiet);
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.4;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .keys {
    display: flex;
    flex-shrink: 0;
    gap: 6px;
  }

  @keyframes come {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (max-width: 500px) {
    .stage {
      gap: 4px;
    }

    .stage :global(svg) {
      width: 25px;
      height: 35px;
    }

    li {
      flex-wrap: wrap;
    }

    .keys {
      flex-basis: calc(100% - 58px);
      margin-left: 58px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .stage span {
      animation: none;
    }
  }
</style>
