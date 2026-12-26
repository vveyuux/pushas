<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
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
    email,
    onchange,
    onclose,
  }: {
    folders: Record<string, string>
    guard: boolean
    accounts: Account[]
    email: string
    onchange: () => Promise<void>
    onclose: () => void
  } = $props()

  let fresh = $state<string[]>([]) // chosen here, but without an account yet
  let error = $state('')
  const paths = $derived([...Object.keys(folders), ...fresh.filter((path) => !(path in folders))])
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
      if (path && !paths.includes(path)) fresh.push(path)
    })

  const pick = (path: string, id: string | null) =>
    run(async () => {
      play.assign(accounts.findIndex((a) => a.id === id))
      if (id || path in folders) await api.setFolder(path, id)
      if (!id) fresh = fresh.filter((p) => p !== path)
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
      <li style:--n={Math.min(n, 9)}>
        <div class="text">
          <strong>{name(path)}</strong>
          <span title={path}>{path}</span>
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
      class="switch"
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
    display: grid;
    gap: 14px;
    max-height: min(280px, 34vh);
    margin: 18px -16px 0 0;
    padding: 0 16px 0 0;
    overflow-y: auto;
    list-style: none;
  }

  ul:empty {
    display: none;
  }

  li,
  .guard {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  li {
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

  ul + .button {
    margin-top: 16px;
  }

  .guard {
    margin-top: 30px;
  }

  .switch {
    position: relative;
    flex-shrink: 0;
    width: 62px;
    height: 34px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 200ms ease;
  }

  .switch[aria-checked='true'] {
    background-color: var(--tint);
  }

  /* The cap, with a light in it. */
  .switch::before,
  .switch::after {
    content: '';
    position: absolute;
    border-radius: 50%;
    transition: transform 260ms var(--ease-out), width 160ms var(--ease-out), background-color 200ms ease, box-shadow 200ms ease;
  }

  .switch::before {
    top: 3px;
    left: 3px;
    width: 28px;
    height: 28px;
    border-radius: 14px;
    background: light-dark(#f4f4f7, #6a6a73) var(--sheen);
    box-shadow: var(--key);
  }

  .switch::after {
    top: 13px;
    left: 13px;
    width: 8px;
    height: 8px;
    background: var(--well);
    box-shadow: inset 0 1px 2px var(--dusk);
  }

  .switch[aria-checked='true']::before,
  .switch[aria-checked='true']::after {
    transform: translateX(28px);
  }

  .switch[aria-checked='true']::after {
    background: color-mix(in oklab, var(--tint) 88%, #fff);
    box-shadow: var(--led), 0 0 7px var(--tint);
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
      transform: translateY(8px);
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

    .switch::before,
    .switch::after {
      transition: none;
    }
  }
</style>
