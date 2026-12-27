<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { api } from './api'
  import { answer, t } from './i18n.svelte'
  import { leave } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'

  /** Which app repos and files open in. Asked once when there are several, and in the settings after that. */
  let { why = '', onchosen, onclose }: { why?: string; onchosen?: () => void; onclose: () => void } = $props()

  let error = $state('')
  const colors = ['light-dark(#2c67dd, #6ea1ff)', 'light-dark(#12804f, #4fd69c)', 'light-dark(#7a43cf, #c39bff)', 'light-dark(#b3264a, #ff8ba5)', 'var(--alert)']

  async function choose(app: string) {
    try {
      await api.setEditor(app)
      play.flip(true)
      onchosen?.()
      onclose()
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
  }

  async function other() {
    const { userAgent } = navigator
    const [extensions, defaultPath] = userAgent.includes('Mac') ? [['app'], '/Applications'] : userAgent.includes('Windows') ? [['exe', 'cmd', 'bat'], 'C:\\Program Files'] : [undefined, '/usr/bin']
    const app = await open({ title: t('Choose an app'), defaultPath, filters: extensions && [{ name: t('Apps'), extensions }] })
    if (app) choose(app)
  }
</script>

{#await api.editors() then { list, now }}
  <dialog {@attach (node) => node.showModal()} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), onclose())} aria-labelledby="editor-title">
    <h2 id="editor-title">{t('Which editor do you use?')}</h2>
    <p>{t('Repos and files open in it. You can choose another one in the settings.')}</p>
    <ul>
      {#each list as { name, app, icon }, i (app)}
        <li>
          <button aria-pressed={app === now} onclick={() => choose(app)}>
            <span class="logo">{#if icon}<img src={icon} alt="" />{:else}<Letter label={name} color={colors[i % colors.length]} size={28} />{/if}</span>
            <strong>{name}</strong>
            {#if app === now}<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M3.500 8.500l3 3 6-7" /></svg>{/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if error || why}<p class="error" role="alert">{error || why}</p>{/if}
    <footer>
      <button class="button other" onclick={other}>{t('Another app…')}</button>
      <button class="button" onclick={onclose}>{t('Cancel')}</button>
    </footer>
  </dialog>
{/await}

<style>
  dialog {
    width: min(430px, calc(100vw - 24px));
    max-height: calc(100vh - 48px);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  p {
    color: var(--quiet);
    text-wrap: pretty;
  }

  ul {
    display: grid;
    gap: 2px;
    min-height: 0;
    margin: 16px 0;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 16px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    list-style: none;
  }

  li button {
    display: flex;
    gap: 12px;
    align-items: center;
    width: 100%;
    height: 52px;
    padding: 0 14px 0 9px;
    border: 0;
    border-radius: 11px;
    outline-offset: -2px;
    background: none;
    text-align: left;
    transition: background-color 140ms ease, box-shadow 140ms ease;
  }

  li button:hover {
    background: var(--hover);
  }

  li [aria-pressed='true'],
  li [aria-pressed='true']:hover {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  .logo {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 36px;
    height: 36px;
  }

  img {
    width: 100%;
    height: 100%;
    transition: transform 220ms var(--ease-out);
  }

  strong {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  @media (prefers-reduced-motion: no-preference) {
    li button:hover img {
      transform: scale(1.08);
    }
  }

  .error {
    margin: -4px 0 14px;
    color: var(--alert-text);
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .other {
    margin-right: auto;
  }
</style>
