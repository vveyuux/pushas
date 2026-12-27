<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { untrack } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { slide } from 'svelte/transition'
  import { api, type Account } from './api'
  import { answer, t } from './i18n.svelte'
  import { leave } from './leave'
  import { play } from './sound.svelte'
  import Tag from './Tag.svelte'

  /** What git does without being told per repo: accounts for whole folders, and no commits without an account. */
  let {
    folders,
    guard,
    accounts,
    gone,
    email,
    onchange,
    onclose,
  }: {
    folders: Record<string, string>
    guard: boolean
    accounts: Account[]
    gone: string[] // folders that aren't there any more
    email: string
    onchange: () => Promise<void>
    onclose: () => void
  } = $props()

  let paths = $state(untrack(() => Object.keys(folders))) // new ones stay at the end until it opens again, so no row jumps
  let error = $state('')
  const name = (path: string) => path.split(/[\\/]/).pop() || path

  async function run(task: () => Promise<void>) {
    error = ''
    try {
      await task()
      await onchange()
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
  }

  const add = () =>
    run(async () => {
      play.tap()
      const path = await open({ directory: true, title: t('Choose a folder that holds repos') })
      if (path && !paths.includes(path)) paths.push(path)
    })

  const pick = (path: string, id: string | null) =>
    run(async () => {
      play.assign(accounts.findIndex((a) => a.id === id))
      if (id || path in folders) await api.setFolder(path, id)
      if (!id) paths = paths.filter((p) => p !== path)
    })
</script>

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="auto-title"
>
  <h2 id="auto-title">{t('Automatic accounts')}</h2>
  <p>{t('Every repo in these folders uses the account you choose, also the ones you clone later. A repo with its own account keeps it.')}</p>

  <ul>
    {#each paths as path, n (path)}
      <li style:--n={Math.min(n, 9)} transition:slide={{ duration: prefersReducedMotion.current ? 0 : 280, easing: cubicOut }}>
        <div class="text">
          <strong>{name(path)}</strong>
          <span class={{ lost: gone.includes(path) }} title={path}>{gone.includes(path) ? t('This folder was moved, renamed or deleted.') : path}</span>
        </div>
        <Tag repo={name(path)} {accounts} account={accounts.find((a) => a.id === folders[path])} none={t('Remove this folder')} onpick={(id) => pick(path, id)} />
      </li>
    {/each}
  </ul>
  <button class="button" onclick={add}>{t('Add folder')}</button>

  <div class="guard">
    <div class="text">
      <strong>{t('Stop commits without an account')}</strong>
      <span>
        {email
          ? t('Git refuses to commit in a repo that has no account yet, instead of using {email}.', { email })
          : t('Git refuses to commit in a repo that has no account yet.')}
      </span>
    </div>
    <button
      class="toggle"
      role="switch"
      aria-checked={guard}
      aria-label={t('Stop commits without an account')}
      onclick={() => (play.flip(!guard), run(() => api.setGuard(!guard)))}
    ></button>
  </div>

  <footer>
    <p class="error" role="alert">{error}</p>
    <button class="button main" onclick={onclose}>{t('Done')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 24px));
  }

  p,
  .text span {
    color: var(--quiet);
  }

  h2 + p {
    margin-top: 6px;
  }

  ul {
    max-height: min(280px, 34vh);
    margin: 11px -16px 0 0;
    padding: 0 16px 0 0;
    overflow-y: auto;
    list-style: none;
  }

  li,
  .guard {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  li {
    padding: 7px 0; /* no gap, it would jump when a row slides open */
    animation: arrive 280ms var(--ease-out) calc(var(--n) * 35ms) backwards;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .text strong {
    font-weight: 500;
  }

  li .text > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  li .text span {
    font-size: 13px;
  }

  li .text .lost {
    color: var(--alert-text);
  }

  ul + .button {
    margin-top: 9px;
  }

  .guard {
    margin-top: 30px;
  }

  footer {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: flex-end;
    margin-top: 26px;
  }

  .error {
    flex: 1;
    color: var(--alert-text);
    user-select: text;
    -webkit-user-select: text;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateX(-8px); /* from below, the list would show a scroll bar */
    }
  }

  @media (max-width: 440px) {
    .guard {
      flex-wrap: wrap;
    }

    li {
      --tag-width: 132px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    li {
      animation: none;
    }
  }
</style>
